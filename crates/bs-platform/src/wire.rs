//! BSWP v1 (BetterScript Wire Protocol): zero-JSON, dependency-free binary framing
//! for client-server negotiation, zero-hydration snapshots, incremental `RenderPatch`
//! delta streams, `.bsc` content transfer, and transparent `Service.method` RPC.
//!
//! Enforces `F-501` information-flow discipline by rejecting `Value::Secret` anywhere
//! inside serialized payloads or snapshots before bytes touch a socket.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::rc::Rc;

use bs_diagnostics::{BsError, BsResult};
use bs_ir::codec::{BinReader, BinWriter};
use bs_ir::value::Value;
use bs_runtime::scene::{EventBinding, EventHandler, NodePath, RenderPatch, Scene, SceneNode};
use bs_units::{Decimal, Rational, Unit, FULL_DIM_COUNT};

use crate::capsule::CapsuleStateSnapshot;
use crate::planner::{DeviceProfile, RenderStrategy};

pub const BSWP_MAGIC: &[u8; 4] = b"BSWP";
pub const BSWP_VERSION: u8 = 1;
pub const BSWP_HEADER_LEN: usize = 18; // 4 magic + 1 ver + 1 tag + 8 seq + 4 payload_len
pub const BSWP_MAX_FRAME_BYTES: usize = 32 * 1024 * 1024;

/// Binary protocol messages exchanged over [`std::net::TcpStream`] or any `Read + Write`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum WireMessage {
    ClientHello {
        app_name: String,
        component: Option<String>,
        device: DeviceProfile,
        viewport_w: f32,
        viewport_h: f32,
    },
    ServerNegotiate {
        strategy: RenderStrategy,
        unit_hash: String,
        bsc_size: usize,
        needs_unit_fetch: bool,
        remote_services: Vec<String>,
        component_name: Option<String>,
        initial_scene: Scene,
        initial_snapshot: Option<CapsuleStateSnapshot>,
    },
    InputEventReq {
        path: NodePath,
        hook: String,
        payload: Option<Value>,
    },
    RenderDeltaResp {
        ok: bool,
        handled: bool,
        revision: u64,
        patches: Vec<RenderPatch>,
        error: Option<String>,
    },
    FetchUnitReq {
        unit_hash: String,
    },
    UnitBytesResp {
        unit_hash: String,
        bsc_bytes: Option<Vec<u8>>,
        error: Option<String>,
    },
    ServiceCallReq {
        service: String,
        method: String,
        args: Vec<Value>,
    },
    ServiceCallResp {
        ok: bool,
        value: Option<Value>,
        error: Option<String>,
    },
    Ping(u64),
    Pong(u64),
}

impl WireMessage {
    pub fn tag(&self) -> u8 {
        match self {
            WireMessage::ClientHello { .. } => 1,
            WireMessage::ServerNegotiate { .. } => 2,
            WireMessage::InputEventReq { .. } => 3,
            WireMessage::RenderDeltaResp { .. } => 4,
            WireMessage::FetchUnitReq { .. } => 5,
            WireMessage::UnitBytesResp { .. } => 6,
            WireMessage::ServiceCallReq { .. } => 7,
            WireMessage::ServiceCallResp { .. } => 8,
            WireMessage::Ping(_) => 9,
            WireMessage::Pong(_) => 10,
        }
    }
}

/// Write raw BSWP frame bytes without decoding/re-encoding payload.
pub(crate) fn write_raw_frame<W: Write>(
    writer: &mut W,
    seq: u64,
    tag: u8,
    payload: &[u8],
) -> BsResult<usize> {
    if payload.len() > BSWP_MAX_FRAME_BYTES {
        return Err(BsError::new(
            "BSWP-SIZE-001",
            format!(
                "frame payload {} exceeds max {}",
                payload.len(),
                BSWP_MAX_FRAME_BYTES
            ),
        ));
    }
    let mut header = [0u8; BSWP_HEADER_LEN];
    header[0..4].copy_from_slice(BSWP_MAGIC);
    header[4] = BSWP_VERSION;
    header[5] = tag;
    header[6..14].copy_from_slice(&seq.to_le_bytes());
    header[14..18].copy_from_slice(&(payload.len() as u32).to_le_bytes());

    writer
        .write_all(&header)
        .map_err(|e| BsError::new("BSWP-IO-001", format!("write frame header failed: {e}")))?;
    if !payload.is_empty() {
        writer
            .write_all(payload)
            .map_err(|e| BsError::new("BSWP-IO-001", format!("write frame payload failed: {e}")))?;
    }
    writer
        .flush()
        .map_err(|e| BsError::new("BSWP-IO-001", format!("flush failed: {e}")))?;
    Ok(BSWP_HEADER_LEN + payload.len())
}

/// Read one raw BSWP frame header + payload without decoding `WireMessage`.
pub(crate) fn read_raw_frame<R: Read>(reader: &mut R) -> BsResult<(u64, u8, Vec<u8>, usize)> {
    let mut header = [0u8; BSWP_HEADER_LEN];
    reader
        .read_exact(&mut header)
        .map_err(|e| BsError::new("BSWP-IO-002", format!("read frame header failed: {e}")))?;
    if &header[0..4] != BSWP_MAGIC {
        return Err(BsError::new("BSWP-PROTO-001", "invalid BSWP frame magic"));
    }
    if header[4] != BSWP_VERSION {
        return Err(BsError::new(
            "BSWP-PROTO-002",
            format!("unsupported BSWP version {}", header[4]),
        ));
    }
    let tag = header[5];
    let seq = u64::from_le_bytes(header[6..14].try_into().unwrap());
    let len = u32::from_le_bytes(header[14..18].try_into().unwrap()) as usize;
    if len > BSWP_MAX_FRAME_BYTES {
        return Err(BsError::new(
            "BSWP-SIZE-001",
            format!("incoming frame length {len} exceeds max {BSWP_MAX_FRAME_BYTES}"),
        ));
    }
    let mut payload = vec![0u8; len];
    if len > 0 {
        reader
            .read_exact(&mut payload)
            .map_err(|e| BsError::new("BSWP-IO-002", format!("read frame payload failed: {e}")))?;
    }
    Ok((seq, tag, payload, BSWP_HEADER_LEN + len))
}

/// Write one BSWP v1 frame and return total bytes written (header + payload).
pub fn write_frame<W: Write>(writer: &mut W, seq: u64, msg: &WireMessage) -> BsResult<usize> {
    let payload = encode_message_payload(msg)?;
    write_raw_frame(writer, seq, msg.tag(), &payload)
}

/// Read one BSWP v1 frame and return `(seq, message, total_wire_bytes_read)`.
pub fn read_frame<R: Read>(reader: &mut R) -> BsResult<(u64, WireMessage, usize)> {
    let (seq, tag, payload, wire_bytes) = read_raw_frame(reader)?;
    let msg = decode_message_payload(tag, &payload)?;
    Ok((seq, msg, wire_bytes))
}

/// Encode just the payload of a [`WireMessage`] cleanly (useful for size telemetry/benchmarks).
pub fn encode_message_payload(msg: &WireMessage) -> BsResult<Vec<u8>> {
    let mut w = BinWriter::new();
    match msg {
        WireMessage::ClientHello {
            app_name,
            component,
            device,
            viewport_w,
            viewport_h,
        } => {
            w.push_str(app_name);
            w.push_opt(component, |w, c| w.push_str(c));
            encode_device_profile(&mut w, device);
            w.push_f64(*viewport_w as f64);
            w.push_f64(*viewport_h as f64);
        }
        WireMessage::ServerNegotiate {
            strategy,
            unit_hash,
            bsc_size,
            needs_unit_fetch,
            remote_services,
            component_name,
            initial_scene,
            initial_snapshot,
        } => {
            w.push_u8(*strategy as u8);
            w.push_str(unit_hash);
            w.push_uleb(*bsc_size as u64);
            w.push_bool(*needs_unit_fetch);
            w.push_vec(remote_services, |w, s| w.push_str(s));
            w.push_opt(component_name, |w, s| w.push_str(s));
            encode_scene(&mut w, initial_scene);
            match initial_snapshot {
                Some(snap) => {
                    w.push_u8(1);
                    encode_snapshot(&mut w, snap)?;
                }
                None => w.push_u8(0),
            }
        }
        WireMessage::InputEventReq {
            path,
            hook,
            payload,
        } => {
            encode_path(&mut w, path);
            w.push_str(hook);
            match payload {
                Some(val) => {
                    w.push_u8(1);
                    encode_value(&mut w, val)?;
                }
                None => w.push_u8(0),
            }
        }
        WireMessage::RenderDeltaResp {
            ok,
            handled,
            revision,
            patches,
            error,
        } => {
            w.push_bool(*ok);
            w.push_bool(*handled);
            w.push_uleb(*revision);
            w.push_vec(patches, encode_patch);
            w.push_opt(error, |w, e| w.push_str(e));
        }
        WireMessage::FetchUnitReq { unit_hash } => {
            w.push_str(unit_hash);
        }
        WireMessage::UnitBytesResp {
            unit_hash,
            bsc_bytes,
            error,
        } => {
            w.push_str(unit_hash);
            w.push_opt(bsc_bytes, |w, bytes| w.push_bytes(bytes));
            w.push_opt(error, |w, e| w.push_str(e));
        }
        WireMessage::ServiceCallReq {
            service,
            method,
            args,
        } => {
            w.push_str(service);
            w.push_str(method);
            w.push_uleb(args.len() as u64);
            for a in args {
                encode_value(&mut w, a)?;
            }
        }
        WireMessage::ServiceCallResp { ok, value, error } => {
            w.push_bool(*ok);
            match value {
                Some(v) => {
                    w.push_u8(1);
                    encode_value(&mut w, v)?;
                }
                None => w.push_u8(0),
            }
            w.push_opt(error, |w, e| w.push_str(e));
        }
        WireMessage::Ping(nonce) | WireMessage::Pong(nonce) => {
            w.push_uleb(*nonce);
        }
    }
    Ok(w.buf)
}

pub fn decode_message_payload(tag: u8, bytes: &[u8]) -> BsResult<WireMessage> {
    let mut r = BinReader::new(bytes);
    match tag {
        1 => Ok(WireMessage::ClientHello {
            app_name: r.read_str()?,
            component: r.read_opt(|r| r.read_str())?,
            device: decode_device_profile(&mut r)?,
            viewport_w: r.read_f64()? as f32,
            viewport_h: r.read_f64()? as f32,
        }),
        2 => {
            let strat_byte = r.read_u8()?;
            let strategy = RenderStrategy::from_u8(strat_byte).ok_or_else(|| {
                BsError::new(
                    "BSWP-PROTO-003",
                    format!("unknown strategy tag {strat_byte}"),
                )
            })?;
            let unit_hash = r.read_str()?;
            let bsc_size = r.read_uleb()? as usize;
            let needs_unit_fetch = r.read_bool()?;
            let remote_services = r.read_vec(|r| r.read_str())?;
            let component_name = r.read_opt(|r| r.read_str())?;
            let initial_scene = decode_scene(&mut r)?;
            let initial_snapshot = if r.read_u8()? != 0 {
                Some(decode_snapshot(&mut r)?)
            } else {
                None
            };
            Ok(WireMessage::ServerNegotiate {
                strategy,
                unit_hash,
                bsc_size,
                needs_unit_fetch,
                remote_services,
                component_name,
                initial_scene,
                initial_snapshot,
            })
        }
        3 => {
            let path = decode_path(&mut r)?;
            let hook = r.read_str()?;
            let payload = if r.read_u8()? != 0 {
                Some(decode_value(&mut r)?)
            } else {
                None
            };
            Ok(WireMessage::InputEventReq {
                path,
                hook,
                payload,
            })
        }
        4 => Ok(WireMessage::RenderDeltaResp {
            ok: r.read_bool()?,
            handled: r.read_bool()?,
            revision: r.read_uleb()?,
            patches: r.read_vec(decode_patch)?,
            error: r.read_opt(|r| r.read_str())?,
        }),
        5 => Ok(WireMessage::FetchUnitReq {
            unit_hash: r.read_str()?,
        }),
        6 => Ok(WireMessage::UnitBytesResp {
            unit_hash: r.read_str()?,
            bsc_bytes: r.read_opt(|r| r.read_bytes())?,
            error: r.read_opt(|r| r.read_str())?,
        }),
        7 => {
            let service = r.read_str()?;
            let method = r.read_str()?;
            let n = r.read_uleb()? as usize;
            let mut args = Vec::with_capacity(n.min(256));
            for _ in 0..n {
                args.push(decode_value(&mut r)?);
            }
            Ok(WireMessage::ServiceCallReq {
                service,
                method,
                args,
            })
        }
        8 => {
            let ok = r.read_bool()?;
            let value = if r.read_u8()? != 0 {
                Some(decode_value(&mut r)?)
            } else {
                None
            };
            let error = r.read_opt(|r| r.read_str())?;
            Ok(WireMessage::ServiceCallResp { ok, value, error })
        }
        9 => Ok(WireMessage::Ping(r.read_uleb()?)),
        10 => Ok(WireMessage::Pong(r.read_uleb()?)),
        _ => Err(BsError::new(
            "BSWP-PROTO-004",
            format!("unknown BSWP message tag {tag}"),
        )),
    }
}

/// Apply incremental [`RenderPatch`] deltas directly onto a retained [`Scene`].
pub fn apply_patches_to_scene(scene: &mut Scene, patches: &[RenderPatch]) {
    for patch in patches {
        match patch {
            RenderPatch::Insert {
                parent,
                index,
                node,
            } => {
                if parent.is_empty() {
                    let idx = (*index).min(scene.roots.len());
                    scene.roots.insert(idx, node.clone());
                } else if let Some(
                    SceneNode::Element { children, .. } | SceneNode::Group { children },
                ) = scene_node_at_mut(scene, parent)
                {
                    let idx = (*index).min(children.len());
                    children.insert(idx, node.clone());
                }
            }
            RenderPatch::Remove { path } => {
                if let Some((&last, parent)) = path.split_last() {
                    if parent.is_empty() {
                        if last < scene.roots.len() {
                            scene.roots.remove(last);
                        }
                    } else if let Some(
                        SceneNode::Element { children, .. } | SceneNode::Group { children },
                    ) = scene_node_at_mut(scene, parent)
                    {
                        if last < children.len() {
                            children.remove(last);
                        }
                    }
                }
            }
            RenderPatch::Replace { path, node } => {
                if let Some(target) = scene_node_at_mut(scene, path) {
                    *target = node.clone();
                }
            }
            RenderPatch::SetText { path, text } => {
                if let Some(SceneNode::Text(existing)) = scene_node_at_mut(scene, path) {
                    *existing = text.clone();
                }
            }
            RenderPatch::SetStyle { path, style } => {
                if let Some(SceneNode::Element { style: s, .. }) = scene_node_at_mut(scene, path) {
                    *s = style.clone();
                }
            }
            RenderPatch::SetProps { path, props } => {
                if let Some(SceneNode::Element { props: p, .. }) = scene_node_at_mut(scene, path) {
                    *p = props.clone();
                }
            }
        }
    }
}

fn scene_node_at_mut<'a>(scene: &'a mut Scene, path: &[usize]) -> Option<&'a mut SceneNode> {
    let (&first, rest) = path.split_first()?;
    let mut cur = scene.roots.get_mut(first)?;
    for &idx in rest {
        cur = match cur {
            SceneNode::Element { children, .. } | SceneNode::Group { children } => {
                children.get_mut(idx)?
            }
            SceneNode::Text(_) => return None,
        };
    }
    Some(cur)
}

fn encode_device_profile(w: &mut BinWriter, d: &DeviceProfile) {
    w.push_uleb(d.memory_budget_kb as u64);
    w.push_uleb(d.cpu_score as u64);
    w.push_uleb(d.rtt_ms as u64);
    w.push_uleb(d.bandwidth_kbps as u64);
    w.push_bool(d.prefer_power_save);
    w.push_bool(d.supports_local_vm);
    w.push_bool(d.offline_capable);
    w.push_uleb(d.cached_unit_hashes.len() as u64);
    for h in &d.cached_unit_hashes {
        w.push_str(h);
    }
}

fn decode_device_profile(r: &mut BinReader<'_>) -> BsResult<DeviceProfile> {
    let memory_budget_kb = r.read_uleb()? as u32;
    let cpu_score = r.read_uleb()? as u16;
    let rtt_ms = r.read_uleb()? as u16;
    let bandwidth_kbps = r.read_uleb()? as u32;
    let prefer_power_save = r.read_bool()?;
    let supports_local_vm = r.read_bool()?;
    let offline_capable = r.read_bool()?;
    let n = r.read_uleb()? as usize;
    let mut cached_unit_hashes = BTreeSet::new();
    for _ in 0..n {
        cached_unit_hashes.insert(r.read_str()?);
    }
    Ok(DeviceProfile {
        memory_budget_kb,
        cpu_score,
        rtt_ms,
        bandwidth_kbps,
        prefer_power_save,
        supports_local_vm,
        offline_capable,
        cached_unit_hashes,
    })
}

fn encode_path(w: &mut BinWriter, path: &[usize]) {
    w.push_uleb(path.len() as u64);
    for &idx in path {
        w.push_uleb(idx as u64);
    }
}

fn decode_path(r: &mut BinReader<'_>) -> BsResult<NodePath> {
    let n = r.read_uleb()? as usize;
    let mut out = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        out.push(r.read_uleb()? as usize);
    }
    Ok(out)
}

fn encode_kv_map(w: &mut BinWriter, map: &BTreeMap<String, String>) {
    w.push_uleb(map.len() as u64);
    for (k, v) in map {
        w.push_str(k);
        w.push_str(v);
    }
}

fn decode_kv_map(r: &mut BinReader<'_>) -> BsResult<BTreeMap<String, String>> {
    let n = r.read_uleb()? as usize;
    let mut map = BTreeMap::new();
    for _ in 0..n {
        let k = r.read_str()?;
        let v = r.read_str()?;
        map.insert(k, v);
    }
    Ok(map)
}

fn encode_event_binding(w: &mut BinWriter, e: &EventBinding) {
    w.push_str(&e.event);
    encode_path(w, &e.path);
    match &e.handler {
        EventHandler::Function(idx) => {
            w.push_u8(0);
            w.push_uleb(*idx as u64);
        }
        EventHandler::Native(name) => {
            w.push_u8(1);
            w.push_str(name);
        }
    }
    w.push_vec(&e.modifiers, |w, m| w.push_str(m));
}

fn decode_event_binding(r: &mut BinReader<'_>) -> BsResult<EventBinding> {
    let event = r.read_str()?;
    let path = decode_path(r)?;
    let handler = match r.read_u8()? {
        0 => EventHandler::Function(r.read_uleb()? as u32),
        1 => EventHandler::Native(r.read_str()?),
        other => {
            return Err(BsError::new(
                "BSWP-PROTO-005",
                format!("unknown event handler tag {other}"),
            ))
        }
    };
    let modifiers = r.read_vec(|r| r.read_str())?;
    Ok(EventBinding {
        event,
        path,
        handler,
        modifiers,
    })
}

pub fn encode_scene(w: &mut BinWriter, scene: &Scene) {
    w.push_uleb(scene.revision);
    w.push_vec(&scene.roots, encode_scene_node);
}

pub fn decode_scene(r: &mut BinReader<'_>) -> BsResult<Scene> {
    let revision = r.read_uleb()?;
    let roots = r.read_vec(decode_scene_node)?;
    Ok(Scene { roots, revision })
}

fn encode_scene_node(w: &mut BinWriter, node: &SceneNode) {
    match node {
        SceneNode::Element {
            tag,
            id,
            classes,
            props,
            style,
            events,
            children,
        } => {
            w.push_u8(0);
            w.push_str(tag);
            w.push_opt(id, |w, s| w.push_str(s));
            w.push_vec(classes, |w, c| w.push_str(c));
            encode_kv_map(w, props);
            encode_kv_map(w, style);
            w.push_vec(events, encode_event_binding);
            w.push_vec(children, encode_scene_node);
        }
        SceneNode::Text(txt) => {
            w.push_u8(1);
            w.push_str(txt);
        }
        SceneNode::Group { children } => {
            w.push_u8(2);
            w.push_vec(children, encode_scene_node);
        }
    }
}

fn decode_scene_node(r: &mut BinReader<'_>) -> BsResult<SceneNode> {
    match r.read_u8()? {
        0 => Ok(SceneNode::Element {
            tag: r.read_str()?,
            id: r.read_opt(|r| r.read_str())?,
            classes: r.read_vec(|r| r.read_str())?,
            props: decode_kv_map(r)?,
            style: decode_kv_map(r)?,
            events: r.read_vec(decode_event_binding)?,
            children: r.read_vec(decode_scene_node)?,
        }),
        1 => Ok(SceneNode::Text(r.read_str()?)),
        2 => Ok(SceneNode::Group {
            children: r.read_vec(decode_scene_node)?,
        }),
        other => Err(BsError::new(
            "BSWP-PROTO-006",
            format!("unknown scene node tag {other}"),
        )),
    }
}

pub fn encode_patch(w: &mut BinWriter, patch: &RenderPatch) {
    match patch {
        RenderPatch::Insert {
            parent,
            index,
            node,
        } => {
            w.push_u8(0);
            encode_path(w, parent);
            w.push_uleb(*index as u64);
            encode_scene_node(w, node);
        }
        RenderPatch::Remove { path } => {
            w.push_u8(1);
            encode_path(w, path);
        }
        RenderPatch::Replace { path, node } => {
            w.push_u8(2);
            encode_path(w, path);
            encode_scene_node(w, node);
        }
        RenderPatch::SetText { path, text } => {
            w.push_u8(3);
            encode_path(w, path);
            w.push_str(text);
        }
        RenderPatch::SetStyle { path, style } => {
            w.push_u8(4);
            encode_path(w, path);
            encode_kv_map(w, style);
        }
        RenderPatch::SetProps { path, props } => {
            w.push_u8(5);
            encode_path(w, path);
            encode_kv_map(w, props);
        }
    }
}

pub fn decode_patch(r: &mut BinReader<'_>) -> BsResult<RenderPatch> {
    match r.read_u8()? {
        0 => Ok(RenderPatch::Insert {
            parent: decode_path(r)?,
            index: r.read_uleb()? as usize,
            node: decode_scene_node(r)?,
        }),
        1 => Ok(RenderPatch::Remove {
            path: decode_path(r)?,
        }),
        2 => Ok(RenderPatch::Replace {
            path: decode_path(r)?,
            node: decode_scene_node(r)?,
        }),
        3 => Ok(RenderPatch::SetText {
            path: decode_path(r)?,
            text: r.read_str()?,
        }),
        4 => Ok(RenderPatch::SetStyle {
            path: decode_path(r)?,
            style: decode_kv_map(r)?,
        }),
        5 => Ok(RenderPatch::SetProps {
            path: decode_path(r)?,
            props: decode_kv_map(r)?,
        }),
        other => Err(BsError::new(
            "BSWP-PROTO-007",
            format!("unknown render patch tag {other}"),
        )),
    }
}

/// Encode a `CapsuleStateSnapshot`, refusing any `Secret` bindings with `F-501`.
pub fn encode_snapshot(w: &mut BinWriter, snap: &CapsuleStateSnapshot) -> BsResult<()> {
    w.push_uleb(snap.component_state.len() as u64);
    for (k, v) in &snap.component_state {
        w.push_str(k);
        encode_value(w, v)?;
    }
    w.push_uleb(snap.global_state.len() as u64);
    for (k, v) in &snap.global_state {
        w.push_str(k);
        encode_value(w, v)?;
    }
    w.push_vec(&snap.env_flags, |w, f| w.push_str(f));
    w.push_uleb(snap.active_pseudo.len() as u64);
    for (path, pseudo) in &snap.active_pseudo {
        encode_path(w, path);
        w.push_str(pseudo);
    }
    w.push_uleb(snap.revoked_cap_ids.len() as u64);
    for id in &snap.revoked_cap_ids {
        w.push_uleb(*id);
    }
    w.push_uleb(snap.revoked_targets.len() as u64);
    for t in &snap.revoked_targets {
        w.push_str(t);
    }
    match &snap.last_value {
        Some(v) => {
            w.push_u8(1);
            encode_value(w, v)?;
        }
        None => w.push_u8(0),
    }
    Ok(())
}

pub fn decode_snapshot(r: &mut BinReader<'_>) -> BsResult<CapsuleStateSnapshot> {
    let comp_n = r.read_uleb()? as usize;
    let mut component_state = BTreeMap::new();
    for _ in 0..comp_n {
        let k = r.read_str()?;
        let v = decode_value(r)?;
        component_state.insert(k, v);
    }
    let glob_n = r.read_uleb()? as usize;
    let mut global_state = BTreeMap::new();
    for _ in 0..glob_n {
        let k = r.read_str()?;
        let v = decode_value(r)?;
        global_state.insert(k, v);
    }
    let env_flags = r.read_vec(|r| r.read_str())?;
    let pseudo_n = r.read_uleb()? as usize;
    let mut active_pseudo = BTreeMap::new();
    for _ in 0..pseudo_n {
        let path = decode_path(r)?;
        let pseudo = r.read_str()?;
        active_pseudo.insert(path, pseudo);
    }
    let rev_ids_n = r.read_uleb()? as usize;
    let mut revoked_cap_ids = BTreeSet::new();
    for _ in 0..rev_ids_n {
        revoked_cap_ids.insert(r.read_uleb()?);
    }
    let rev_t_n = r.read_uleb()? as usize;
    let mut revoked_targets = BTreeSet::new();
    for _ in 0..rev_t_n {
        revoked_targets.insert(r.read_str()?);
    }
    let last_value = if r.read_u8()? != 0 {
        Some(decode_value(r)?)
    } else {
        None
    };
    Ok(CapsuleStateSnapshot {
        component_state,
        global_state,
        env_flags,
        active_pseudo,
        revoked_cap_ids,
        revoked_targets,
        last_value,
    })
}

/// Encode a `Value` into binary BSWP format. Rejects `Value::Secret` anywhere in the graph (`F-501`).
pub fn encode_value(w: &mut BinWriter, v: &Value) -> BsResult<()> {
    if v.contains_secret() {
        return Err(BsError::new(
            "F-501",
            "cannot serialize Secret<T> across BSWP boundary without declassify",
        ));
    }
    encode_value_inner(w, v)
}

fn encode_value_inner(w: &mut BinWriter, v: &Value) -> BsResult<()> {
    match v {
        Value::UnitLit => w.push_u8(0),
        Value::Bool(b) => {
            w.push_u8(1);
            w.push_bool(*b);
        }
        Value::Int(i) => {
            w.push_u8(2);
            w.push_sleb(*i);
        }
        Value::Float(f) => {
            w.push_u8(3);
            w.push_f64(*f);
        }
        Value::Decimal(d) => {
            w.push_u8(4);
            w.push_sleb128(d.mantissa);
            w.push_uleb(d.scale as u64);
        }
        Value::Char(c) => {
            w.push_u8(5);
            w.push_uleb(*c as u64);
        }
        Value::Str(s) => {
            w.push_u8(6);
            w.push_str(s);
        }
        Value::Bytes(b) => {
            w.push_u8(7);
            w.push_bytes(b);
        }
        Value::Quantity { val, unit } => {
            w.push_u8(8);
            w.push_f64(*val);
            for r in &unit.dims {
                w.push_sleb(r.num as i64);
                w.push_sleb(r.den as i64);
            }
            w.push_f64(unit.scale);
            w.push_opt(&unit.display, |w, s| w.push_str(s));
            w.push_opt(&unit.currency, |w, s| w.push_str(s));
            w.push_opt(&unit.layout_unit, |w, s| w.push_str(s));
        }
        Value::Vec(xs) => encode_value_seq(w, 9, xs)?,
        Value::Color(c) => {
            w.push_u8(10);
            w.push_str(c);
        }
        Value::List(xs) => encode_value_seq(w, 11, &xs.borrow())?,
        Value::Tuple(xs) => encode_value_seq(w, 12, xs)?,
        Value::Map(m) => {
            w.push_u8(13);
            let borrowed = m.borrow();
            w.push_uleb(borrowed.len() as u64);
            for (k, val) in borrowed.iter() {
                encode_value_inner(w, k)?;
                encode_value_inner(w, val)?;
            }
        }
        Value::Set(s) => encode_value_seq(w, 14, &s.borrow())?,
        Value::Stream(xs) => encode_value_seq(w, 15, xs)?,
        Value::Struct {
            name,
            fields,
            state,
        } => {
            w.push_u8(16);
            w.push_str(name);
            w.push_opt(&state.borrow(), |w, s| w.push_str(s));
            let borrowed = fields.borrow();
            w.push_uleb(borrowed.len() as u64);
            for (k, val) in borrowed.iter() {
                w.push_str(k);
                encode_value_inner(w, val)?;
            }
        }
        Value::Enum {
            name,
            variant,
            fields,
        } => {
            w.push_u8(17);
            w.push_str(name);
            w.push_str(variant);
            w.push_uleb(fields.len() as u64);
            for f in fields {
                encode_value_inner(w, f)?;
            }
        }
        Value::Option(opt) => {
            w.push_u8(18);
            match opt {
                Some(inner) => {
                    w.push_u8(1);
                    encode_value_inner(w, inner)?;
                }
                None => w.push_u8(0),
            }
        }
        Value::Result(res) => {
            w.push_u8(19);
            match res {
                Ok(v) => {
                    w.push_u8(1);
                    encode_value_inner(w, v)?;
                }
                Err(v) => {
                    w.push_u8(0);
                    encode_value_inner(w, v)?;
                }
            }
        }
        Value::Uid { tag, id } => {
            w.push_u8(20);
            w.push_str(tag);
            w.push_str(id);
        }
        Value::Tainted(inner) => {
            w.push_u8(21);
            encode_value_inner(w, inner)?;
        }
        Value::Task(inner) => {
            w.push_u8(22);
            encode_value_inner(w, inner)?;
        }
        Value::Linear(inner, consumed) => {
            w.push_u8(23);
            w.push_bool(*consumed.borrow());
            encode_value_inner(w, inner)?;
        }
        Value::Secret(_) => {
            return Err(BsError::new(
                "F-501",
                "cannot serialize Secret<T> across BSWP boundary without declassify",
            ))
        }
        other => {
            return Err(BsError::new(
                "BSWP-SER-001",
                format!(
                    "value kind '{}' cannot be serialized over BSWP",
                    other.type_name()
                ),
            ))
        }
    }
    Ok(())
}

fn encode_value_seq(w: &mut BinWriter, tag: u8, xs: &[Value]) -> BsResult<()> {
    w.push_u8(tag);
    w.push_uleb(xs.len() as u64);
    for x in xs {
        encode_value_inner(w, x)?;
    }
    Ok(())
}

fn decode_value_seq(r: &mut BinReader<'_>) -> BsResult<Vec<Value>> {
    let n = r.read_uleb()? as usize;
    let mut out = Vec::with_capacity(n.min(4096));
    for _ in 0..n {
        out.push(decode_value(r)?);
    }
    Ok(out)
}

pub fn decode_value(r: &mut BinReader<'_>) -> BsResult<Value> {
    match r.read_u8()? {
        0 => Ok(Value::UnitLit),
        1 => Ok(Value::Bool(r.read_bool()?)),
        2 => Ok(Value::Int(r.read_sleb()?)),
        3 => Ok(Value::Float(r.read_f64()?)),
        4 => Ok(Value::Decimal(Decimal {
            mantissa: r.read_sleb128()?,
            scale: r.read_uleb()? as u32,
        })),
        5 => {
            let code = r.read_uleb()? as u32;
            let ch = char::from_u32(code).ok_or_else(|| {
                BsError::new("BSWP-SER-002", format!("invalid char scalar 0x{code:x}"))
            })?;
            Ok(Value::Char(ch))
        }
        6 => Ok(Value::Str(r.read_str()?)),
        7 => Ok(Value::Bytes(r.read_bytes()?)),
        8 => {
            let val = r.read_f64()?;
            let mut dims = [Rational::ZERO; FULL_DIM_COUNT];
            for slot in &mut dims {
                let num = r.read_sleb()? as i32;
                let den = r.read_sleb()? as i32;
                if den == 0 {
                    return Err(BsError::new(
                        "BSWP-SER-003",
                        "zero unit rational denominator",
                    ));
                }
                *slot = Rational::new(num, den);
            }
            let scale = r.read_f64()?;
            let display = r.read_opt(|r| r.read_str())?;
            let currency = r.read_opt(|r| r.read_str())?;
            let layout_unit = r.read_opt(|r| r.read_str())?;
            Ok(Value::Quantity {
                val,
                unit: Unit {
                    dims,
                    scale,
                    display,
                    currency,
                    layout_unit,
                },
            })
        }
        9 => Ok(Value::Vec(decode_value_seq(r)?)),
        10 => Ok(Value::Color(r.read_str()?)),
        11 => Ok(Value::List(Rc::new(RefCell::new(decode_value_seq(r)?)))),
        12 => Ok(Value::Tuple(decode_value_seq(r)?)),
        13 => {
            let n = r.read_uleb()? as usize;
            let mut entries = Vec::with_capacity(n.min(4096));
            for _ in 0..n {
                let k = decode_value(r)?;
                let v = decode_value(r)?;
                entries.push((k, v));
            }
            Ok(Value::Map(Rc::new(RefCell::new(entries))))
        }
        14 => Ok(Value::Set(Rc::new(RefCell::new(decode_value_seq(r)?)))),
        15 => Ok(Value::Stream(decode_value_seq(r)?)),
        16 => {
            let name = r.read_str()?;
            let state = r.read_opt(|r| r.read_str())?;
            let n = r.read_uleb()? as usize;
            let mut fields = BTreeMap::new();
            for _ in 0..n {
                let k = r.read_str()?;
                let v = decode_value(r)?;
                fields.insert(k, v);
            }
            Ok(Value::Struct {
                name,
                fields: Rc::new(RefCell::new(fields)),
                state: Rc::new(RefCell::new(state)),
            })
        }
        17 => {
            let name = r.read_str()?;
            let variant = r.read_str()?;
            let fields = decode_value_seq(r)?;
            Ok(Value::Enum {
                name,
                variant,
                fields,
            })
        }
        18 => {
            let some = r.read_u8()? != 0;
            if some {
                Ok(Value::Option(Some(Box::new(decode_value(r)?))))
            } else {
                Ok(Value::Option(None))
            }
        }
        19 => {
            let is_ok = r.read_u8()? != 0;
            let inner = Box::new(decode_value(r)?);
            if is_ok {
                Ok(Value::Result(Ok(inner)))
            } else {
                Ok(Value::Result(Err(inner)))
            }
        }
        20 => Ok(Value::Uid {
            tag: r.read_str()?,
            id: r.read_str()?,
        }),
        21 => Ok(Value::Tainted(Box::new(decode_value(r)?))),
        22 => Ok(Value::Task(Box::new(decode_value(r)?))),
        23 => {
            let consumed = r.read_bool()?;
            let inner = Box::new(decode_value(r)?);
            Ok(Value::Linear(inner, Rc::new(RefCell::new(consumed))))
        }
        other => Err(BsError::new(
            "BSWP-SER-004",
            format!("unknown encoded value tag {other}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn bswp_roundtrips_frames_and_rejects_secrets_with_f501() {
        let mut w = BinWriter::new();
        let nested_secret = Value::List(Rc::new(RefCell::new(vec![Value::Secret(Box::new(
            Value::Int(42),
        ))])));
        let err = encode_value(&mut w, &nested_secret).unwrap_err();
        assert_eq!(err.code, "F-501");

        let rich_val = Value::Struct {
            name: "Order".to_string(),
            fields: Rc::new(RefCell::new(BTreeMap::from([
                (
                    "total".to_string(),
                    Value::Decimal(Decimal {
                        mantissa: 1999,
                        scale: 2,
                    }),
                ),
                (
                    "weight".to_string(),
                    Value::Quantity {
                        val: 2.5,
                        unit: bs_units::parse_unit("kg").expect("kg unit"),
                    },
                ),
                (
                    "tags".to_string(),
                    Value::List(Rc::new(RefCell::new(vec![Value::Str("fast".into())]))),
                ),
            ]))),
            state: Rc::new(RefCell::new(Some("Paid".to_string()))),
        };
        let mut msg_buf = Vec::new();
        let bytes_written = write_frame(
            &mut msg_buf,
            7,
            &WireMessage::ServiceCallResp {
                ok: true,
                value: Some(rich_val.clone()),
                error: None,
            },
        )
        .unwrap();
        let mut cursor = Cursor::new(msg_buf);
        let (seq, decoded, bytes_read) = read_frame(&mut cursor).unwrap();
        assert_eq!(seq, 7);
        assert_eq!(bytes_read, bytes_written);
        match decoded {
            WireMessage::ServiceCallResp { ok, value, error } => {
                assert!(ok);
                assert!(error.is_none());
                assert_eq!(value.unwrap(), rich_val);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn bswp_delta_patches_apply_cleanly_to_retained_scene() {
        let mut scene = Scene::new(vec![SceneNode::Element {
            tag: "column".to_string(),
            id: None,
            classes: Vec::new(),
            props: BTreeMap::new(),
            style: BTreeMap::new(),
            events: Vec::new(),
            children: vec![SceneNode::Element {
                tag: "text".to_string(),
                id: None,
                classes: Vec::new(),
                props: BTreeMap::new(),
                style: BTreeMap::new(),
                events: Vec::new(),
                children: vec![SceneNode::Text("Count: 0".to_string())],
            }],
        }]);
        let patches = vec![RenderPatch::SetText {
            path: vec![0, 0, 0],
            text: "Count: 1".to_string(),
        }];
        let mut wire = Vec::new();
        let size = write_frame(
            &mut wire,
            3,
            &WireMessage::RenderDeltaResp {
                ok: true,
                handled: true,
                revision: 2,
                patches: patches.clone(),
                error: None,
            },
        )
        .unwrap();
        assert!(
            size < 80,
            "expected tiny binary patch frame, got {size} bytes"
        );
        let (_, msg, _) = read_frame(&mut Cursor::new(wire)).unwrap();
        if let WireMessage::RenderDeltaResp { patches: dp, .. } = msg {
            apply_patches_to_scene(&mut scene, &dp);
        }
        assert_eq!(
            scene.node_at(&[0, 0, 0]),
            Some(&SceneNode::Text("Count: 1".to_string()))
        );
    }
}
