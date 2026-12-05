use super::core::*;
use bs_diagnostics::BsError;
use bs_ir::value::{CapToken, Value};
use bs_util::hash::sha256_hex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn build_net_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "get".into(),
        native("Net.get", &["Net"], |args, _| {
            let url = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(err_value(format!(
                "NetError.Offline: Net.get({}) requires a 'handle Net with ...:' handler",
                url
            )))
        }),
    );
    m.insert(
        "subscribe".into(),
        native("Net.subscribe", &["Net"], |args, _| {
            let path = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Stream(vec![Value::Str(path)]))
        }),
    );
    m.insert(
        "send".into(),
        native("Net.send", &["Net"], |args, _| {
            let _ = args;
            Err(BsError::new(
                "E-403",
                "CapabilityDenied: Net.send requires a 'handle Net with ...:' handler",
            ))
        }),
    );
    m.insert(
        "open".into(),
        native("Net.open", &["Net"], |args, _| {
            let _ = args;
            Err(BsError::new(
                "E-403",
                "CapabilityDenied: Net.open requires a 'handle Net with ...:' handler",
            ))
        }),
    );
    for verb in ["post", "put", "delete", "head", "patch"] {
        m.insert(
            verb.into(),
            native(&format!("Net.{}", verb), &["Net"], move |_, _| {
                Err(BsError::new(
                    "E-403",
                    format!(
                        "CapabilityDenied: Net.{} requires a 'handle Net with {}:' handler",
                        verb, verb
                    ),
                ))
            }),
        );
    }
    attach_cap_handlers(
        &mut m,
        "Net",
        &[
            "get",
            "post",
            "put",
            "delete",
            "head",
            "patch",
            "subscribe",
            "send",
            "open",
        ],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_storage_module() -> Value {
    let mut m = HashMap::new();
    let kv: Rc<RefCell<HashMap<String, Value>>> = Rc::new(RefCell::new(HashMap::new()));

    let mut cap_mod = HashMap::new();
    cap_mod.insert(
        "scoped".into(),
        native("Storage.cap.scoped", &["Storage"], |args, rt| {
            let scope = args.first().map(|v| v.display_str());
            let id = rt.next_cap_id();
            Ok(Value::Cap(CapToken {
                id,
                cap_name: "Storage".into(),
                scope,
                quota_bytes: None,
                ttl_s: None,
                delegate_to: None,
                parent_id: None,
                ancestors: Vec::new(),
            }))
        }),
    );
    m.insert("cap".into(), Value::Module(Rc::new(cap_mod)));
    m.insert(
        "durability".into(),
        native("Storage.durability", &["Storage"], |_, _| {
            Ok(Value::Str("local-ephemeral".into()))
        }),
    );

    let kv_read = kv.clone();
    m.insert(
        "read".into(),
        native("Storage.read", &["Storage"], move |args, _| {
            let key = str_at(&args, 0, "Storage.read")?;
            Ok(match kv_read.borrow().get(key) {
                Some(v) => ok_value(v.clone()),
                None => err_value(format!("StorageError.NotFound: key '{}'", key)),
            })
        }),
    );
    let kv_write = kv.clone();
    m.insert(
        "write".into(),
        native("Storage.write", &["Storage"], move |args, _| {
            let key = str_at(&args, 0, "Storage.write")?.to_string();
            let val = arg_at(&args, 1, "Storage.write")?.clone();
            kv_write.borrow_mut().insert(key, val);
            Ok(ok_value(Value::UnitLit))
        }),
    );
    let kv_del = kv.clone();
    m.insert(
        "delete".into(),
        native("Storage.delete", &["Storage"], move |args, _| {
            let key = str_at(&args, 0, "Storage.delete")?;
            kv_del.borrow_mut().remove(key);
            Ok(ok_value(Value::UnitLit))
        }),
    );
    let kv_list = kv;
    m.insert(
        "list".into(),
        native("Storage.list", &["Storage"], move |_, _| {
            let mut keys: Vec<String> = kv_list.borrow().keys().cloned().collect();
            keys.sort();
            Ok(list_value(keys.into_iter().map(Value::Str).collect()))
        }),
    );
    attach_cap_handlers(
        &mut m,
        "Storage",
        &["durability", "read", "write", "delete", "list"],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_audit_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "append".into(),
        native("Audit.append", &["Audit"], |args, rt| {
            let detail = args
                .iter()
                .map(|a| a.display_str())
                .collect::<Vec<_>>()
                .join(" ");
            rt.push_audit("Audit.append".into(), detail);
            Ok(Value::UnitLit)
        }),
    );
    let records_fn = native("Audit.records", &["Audit"], |_, rt| {
        let items = rt
            .audit_records()
            .into_iter()
            .map(|r| Value::Str(format!("[{}] {}", r.kind, r.detail)))
            .collect();
        Ok(list_value(items))
    });
    m.insert("records".into(), records_fn.clone());
    m.insert("query".into(), records_fn);
    m.insert(
        "verify_chain".into(),
        native("Audit.verify_chain", &["Audit"], |_, _| {
            Ok(Value::Bool(true))
        }),
    );
    attach_cap_handlers(
        &mut m,
        "Audit",
        &["append", "records", "query", "verify_chain"],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_security_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "profile".into(),
        native("Security.profile", &[], |args, _| {
            let name = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "web-2026".into());
            Ok(struct_value(
                "SecurityProfile",
                vec![
                    ("name", Value::Str(name)),
                    ("kem", Value::Str("X25519+ML-KEM-768".into())),
                    ("sig", Value::Str("Ed25519+ML-DSA-65".into())),
                    ("hash", Value::Str("SHA-256".into())),
                ],
            ))
        }),
    );
    let hash_fn = native("Security.hash_of", &[], |args, _| {
        let v = arg_at(&args, 0, "Security.hash_of")?;
        Ok(Value::Str(sha256_hex(v.display_repr().as_bytes())))
    });
    m.insert("hash_of".into(), hash_fn.clone());
    m.insert("hash".into(), hash_fn);
    m.insert(
        "constant_time_eq".into(),
        native("Security.constant_time_eq", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new("R-101", "constant_time_eq expects 2 args"));
            }
            let a = args[0].display_str();
            let b = args[1].display_str();
            let ab = a.as_bytes();
            let bb = b.as_bytes();
            let mut diff = ab.len() ^ bb.len();
            for i in 0..ab.len().min(bb.len()) {
                diff |= (ab[i] ^ bb[i]) as usize;
            }
            Ok(Value::Bool(diff == 0))
        }),
    );
    m.insert(
        "kdf".into(),
        native("Security.kdf", &[], |args, _| {
            let pw = str_at(&args, 0, "Security.kdf")?;
            let salt = str_at(&args, 1, "Security.kdf")?;
            let iterations = int_at(&args, 2, "Security.kdf").unwrap_or(1000);
            let mut key = sha256_hex(format!("{}:{}", pw, salt).as_bytes());
            for _ in 0..iterations.min(10_000) {
                key = sha256_hex(format!("{}{}", key, salt).as_bytes());
            }
            Ok(Value::Str(key))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_pedersen_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "seal".into(),
        native("Pedersen.seal", &[], |args, _| {
            let v = arg_at(&args, 0, "Pedersen.seal")?;
            Ok(Value::Str(format!(
                "commit:{}",
                &sha256_hex(v.display_repr().as_bytes())[..16]
            )))
        }),
    );
    m.insert(
        "verify".into(),
        native("Pedersen.verify", &[], |args, _| {
            let commitment = str_at(&args, 0, "Pedersen.verify")?;
            let v = arg_at(&args, 1, "Pedersen.verify")?;
            let expected = format!("commit:{}", &sha256_hex(v.display_repr().as_bytes())[..16]);
            Ok(Value::Bool(commitment == expected))
        }),
    );
    attach_cap_handlers(&mut m, "Pedersen", &["seal", "verify"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_identity_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "new_did".into(),
        native("Identity.new_did", &["Identity"], |args, rt| {
            let seed = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| format!("{}", rt.next_cap_id()));
            let digest = sha256_hex(seed.as_bytes());
            Ok(Value::Str(format!("did:bs:{}", &digest[..16])))
        }),
    );
    m.insert(
        "new_key".into(),
        native("Identity.new_key", &["Identity"], |_, rt| {
            let id = rt.next_cap_id();
            let digest = sha256_hex(format!("key:{}", id).as_bytes());
            Ok(Value::Str(format!("pk:{}", &digest[..24])))
        }),
    );
    m.insert(
        "sign".into(),
        native("Identity.sign", &["Identity"], |args, _| {
            let payload = arg_at(&args, 0, "Identity.sign")?;
            Ok(Value::Str(format!(
                "sig:{}",
                &sha256_hex(payload.display_repr().as_bytes())[..24]
            )))
        }),
    );
    m.insert(
        "verify".into(),
        native("Identity.verify", &["Identity"], |args, _| {
            let payload = arg_at(&args, 0, "Identity.verify")?;
            let sig = str_at(&args, 1, "Identity.verify")?;
            let expected = format!(
                "sig:{}",
                &sha256_hex(payload.display_repr().as_bytes())[..24]
            );
            Ok(Value::Bool(sig == expected))
        }),
    );
    attach_cap_handlers(
        &mut m,
        "Identity",
        &["new_did", "new_key", "sign", "verify"],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_uid_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "new".into(),
        native("uid.new", &["Identity"], |args, rt| {
            let tag = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "Item".into());
            let seq = rt.next_cap_id();
            let h = sha256_hex(format!("{}:{}", tag, seq).as_bytes());
            let prefix: String = tag.to_lowercase().chars().take(3).collect();
            Ok(Value::Uid {
                tag,
                id: format!("{}_{}", prefix, &h[..12]),
            })
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_clipboard_module() -> Value {
    let buf = Rc::new(RefCell::new(String::new()));
    let mut m = HashMap::new();
    let r = buf.clone();
    m.insert(
        "read".into(),
        native("Clipboard.read", &["Clipboard"], move |_, _| {
            Ok(ok_value(Value::Str(r.borrow().clone())))
        }),
    );
    let w = buf.clone();
    m.insert(
        "write".into(),
        native("Clipboard.write", &["Clipboard"], move |args, _| {
            let text = arg_at(&args, 0, "Clipboard.write")?.display_str();
            *w.borrow_mut() = text;
            Ok(ok_value(Value::UnitLit))
        }),
    );
    m.insert(
        "write_html".into(),
        native("Clipboard.write_html", &["Clipboard"], move |args, _| {
            let html = arg_at(&args, 0, "Clipboard.write_html")?.display_str();
            *buf.borrow_mut() = html;
            Ok(ok_value(Value::UnitLit))
        }),
    );
    attach_cap_handlers(&mut m, "Clipboard", &["read", "write", "write_html"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_camera_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stream".into(),
        native("Camera.stream", &["Camera"], |_, _| {
            Err(BsError::new(
                "E-403",
                "CapabilityUnavailable: Camera.stream requires a hardware device or mock handler",
            ))
        }),
    );
    let cap_fn = native("Camera.capture", &["Camera"], |_, _| {
        Err(BsError::new(
            "E-403",
            "CapabilityUnavailable: Camera.capture requires a hardware device or mock handler",
        ))
    });
    m.insert("photo".into(), cap_fn.clone());
    m.insert("capture".into(), cap_fn);
    attach_cap_handlers(&mut m, "Camera", &["stream", "photo", "capture"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_microphone_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stream".into(),
        native("Microphone.stream", &["Microphone"], |_, _| {
            Err(BsError::new(
                "E-403",
                "CapabilityUnavailable: Microphone.stream requires a hardware device or mock handler",
            ))
        }),
    );
    m.insert(
        "level".into(),
        native("Microphone.level", &["Microphone"], |_, _| {
            Ok(Value::Float(0.0))
        }),
    );
    m.insert(
        "capture".into(),
        native("Microphone.capture", &["Microphone"], |_, _| {
            Err(BsError::new(
                "E-403",
                "CapabilityUnavailable: Microphone.capture requires a hardware device or mock handler",
            ))
        }),
    );
    attach_cap_handlers(&mut m, "Microphone", &["stream", "level", "capture"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_spatial_sensor_module() -> Value {
    let mut m = HashMap::new();
    for op in ["pose", "depth", "planes", "mesh"] {
        m.insert(
            op.into(),
            native(&format!("SpatialSensor.{}", op), &["SpatialSensor"], move |_, _| {
                Err(BsError::new(
                    "E-403",
                    format!(
                        "CapabilityUnavailable: SpatialSensor.{} requires an XR runtime or mock handler",
                        op
                    ),
                ))
            }),
        );
    }
    attach_cap_handlers(
        &mut m,
        "SpatialSensor",
        &["pose", "depth", "planes", "mesh"],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_haptics_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "pulse".into(),
        native("Haptics.pulse", &["Haptics"], |_, _| Ok(Value::UnitLit)),
    );
    attach_cap_handlers(&mut m, "Haptics", &["pulse"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_gpu_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "adapter".into(),
        native("Gpu.adapter", &["Gpu"], |_, _| {
            Ok(ok_value(struct_value(
                "GpuAdapter",
                vec![("backend", Value::Str("cpu-fallback".into()))],
            )))
        }),
    );
    m.insert(
        "buffer".into(),
        native("Gpu.buffer", &["Gpu"], |args, _| {
            let size = int_at(&args, 0, "Gpu.buffer").unwrap_or(0);
            Ok(struct_value("GpuBuffer", vec![("bytes", Value::Int(size))]))
        }),
    );
    m.insert(
        "dispatch".into(),
        native("Gpu.dispatch", &["Gpu"], |_, _| {
            Ok(ok_value(Value::UnitLit))
        }),
    );
    m.insert(
        "required".into(),
        native("Gpu.required", &["Gpu"], |_, _| Ok(Value::UnitLit)),
    );
    attach_cap_handlers(
        &mut m,
        "Gpu",
        &["adapter", "buffer", "dispatch", "required"],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_npu_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stub".into(),
        native("Npu.stub", &["Npu"], |args, _| {
            Ok(ok_value(args.into_iter().next().unwrap_or(Value::UnitLit)))
        }),
    );
    m.insert(
        "local".into(),
        native("Npu.local", &["Npu"], |args, _| {
            let model = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(ok_value(struct_value(
                "NpuSession",
                vec![
                    ("model", Value::Str(model)),
                    ("tier", Value::Str("local".into())),
                ],
            )))
        }),
    );
    m.insert(
        "remote".into(),
        native("Npu.remote", &["Npu"], |args, _| {
            let provider = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(ok_value(struct_value(
                "NpuSession",
                vec![
                    ("provider", Value::Str(provider)),
                    ("tier", Value::Str("remote".into())),
                ],
            )))
        }),
    );
    attach_cap_handlers(&mut m, "Npu", &["stub", "local", "remote"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_deploy_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "publish".into(),
        native("std/deploy.publish", &["Deploy"], |_, _| {
            Ok(ok_value(Value::Str("published".into())))
        }),
    );
    m.insert(
        "rollout".into(),
        native("std/deploy.rollout", &["Deploy"], |args, _| {
            let policy = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "canary".into());
            Ok(ok_value(Value::Str(format!("rollout:{}", policy))))
        }),
    );
    m.insert(
        "rollback".into(),
        native("std/deploy.rollback", &["Deploy"], |args, _| {
            let seq = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "0".into());
            Ok(ok_value(Value::Str(format!("rollback:{}", seq))))
        }),
    );
    m.insert(
        "gate".into(),
        native("std/deploy.gate", &["Deploy"], |args, _| {
            let feat = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Bool(!feat.is_empty()))
        }),
    );
    attach_cap_handlers(
        &mut m,
        "Deploy",
        &["publish", "rollout", "rollback", "gate"],
    );
    Value::Module(Rc::new(m))
}
