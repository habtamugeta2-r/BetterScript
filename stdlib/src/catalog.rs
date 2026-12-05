//! Single authoritative static signature, module, and capability catalog for BetterScript.
//!
//! Consumed directly by `bs-check` so static signatures and runtime `bs-stdlib`
//! implementations never drift.

use std::collections::BTreeMap;

use bs_ir::tir::{EffectRow, Ty};
use bs_units::Unit;

pub const STDLIB_VERSION: &str = "0.1.0";

/// Closed capability vocabulary (20 canonical capabilities).
pub const KNOWN_CAPABILITIES: &[&str] = &[
    "Clock",
    "Random",
    "Net",
    "Storage",
    "Clipboard",
    "Camera",
    "Microphone",
    "SpatialSensor",
    "Haptics",
    "Gpu",
    "Npu",
    "Identity",
    "Audit",
    "Files",
    "Process",
    "Deploy",
    "Pedersen",
    "Console",
    "Fs",
    "Env",
];

/// The 13 primary standard library modules (`reference/LANGUAGE-REFERENCE.md` §14.1).
pub const STD_MODULES: [&str; 13] = [
    "std/collections",
    "std/math",
    "std/time",
    "std/net",
    "std/web",
    "std/storage",
    "std/security",
    "std/media",
    "std/spatial",
    "std/ai",
    "std/test",
    "std/product",
    "std/deploy",
];

/// Full list of importable `std/...` module paths (primary + aliases).
pub const ALIAS_STD_MODULES: &[&str] = &[
    "std/collections",
    "std/math",
    "std/time",
    "std/clock",
    "std/random",
    "std/net",
    "std/http",
    "std/web",
    "std/ui",
    "std/storage",
    "std/security",
    "std/media",
    "std/spatial",
    "std/ai",
    "std/test",
    "std/product",
    "std/deploy",
    "std/io",
    "std/console",
    "std/fs",
    "std/files",
    "std/env",
    "std/process",
    "std/json",
    "std/path",
    "std/str",
    "std/list",
];

pub const KNOWN_MODULES: &[&str] = &[
    "Math",
    "Random",
    "Clock",
    "Time",
    "Net",
    "Storage",
    "Security",
    "Crypto",
    "Audit",
    "Auth",
    "Policy",
    "Identity",
    "Fs",
    "Files",
    "Env",
    "Path",
    "Process",
    "Json",
    "Collections",
    "List",
    "Str",
    "Set",
    "Map",
    "Spatial",
    "Vec2",
    "Vec3",
    "Vec4",
    "Mat4",
    "Quat",
    "Ray",
    "BBox",
    "Camera",
    "Microphone",
    "SpatialSensor",
    "Haptics",
    "Gpu",
    "Npu",
    "Clipboard",
    "Pedersen",
    "Sdf",
    "Physics",
    "Mesh",
    "Web",
    "Html",
    "Dom",
    "Router",
    "Style",
    "Media",
    "Audio",
    "Image",
    "Video",
    "Canvas",
    "AI",
    "Ai",
    "Tensor",
    "Test",
    "Prop",
    "Mock",
    "Product",
    "Deploy",
    "Console",
    "Io",
    "Option",
    "Result",
    "Decimal",
    "uid",
    "UI",
    "Color",
    "Sanitize",
    "Forms",
    "Url",
    "Layout",
    "Theme",
    "Collation",
    "fmt",
    "OrbitRig",
    "StudioLights",
    "PlaneDrag",
    "Selectable",
];

pub const DERIVED_TRAITS: &[&str] = &[
    "Eq",
    "PartialEq",
    "Hash",
    "Debug",
    "Display",
    "Serialize",
    "Deserialize",
    "Default",
    "Ord",
    "PartialOrd",
    "Clone",
];

#[derive(Debug, Clone)]
pub struct StdFnSig {
    pub generics: Vec<String>,
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub uses: EffectRow,
    pub min_args: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct StdCatalog {
    pub globals: BTreeMap<String, StdFnSig>,
    pub module_fns: BTreeMap<(String, String), StdFnSig>,
    pub module_consts: BTreeMap<(String, String), Ty>,
    pub struct_names: Vec<&'static str>,
}

pub fn std_catalog() -> StdCatalog {
    let mut globals = BTreeMap::new();
    let module_fns = std::cell::RefCell::new(BTreeMap::new());
    let mut module_consts = BTreeMap::new();

    let struct_names = vec![
        "Color",
        "Shadow",
        "Border",
        "TypeStyle",
        "MotionCurve",
        "Material",
        "LayoutSpec",
        "VNode",
        "UiInstance",
        "RandomGen",
        "TestProbe",
        "Queue",
        "PriorityQueue",
        "Index",
        "GCounter",
        "GpuAdapter",
        "GpuBuffer",
        "Vec3",
        "Transform",
        "BoxBounds",
    ];

    let pure = EffectRow::new();
    let cap_row = |c: &str| {
        let mut r = EffectRow::new();
        r.insert(c.to_string());
        r
    };

    let mut reg_var = |name: &str, generics: &[&str], params: Vec<Ty>, ret: Ty, uses: EffectRow| {
        globals.insert(
            name.to_string(),
            StdFnSig {
                generics: generics.iter().map(|s| (*s).to_string()).collect(),
                params,
                ret,
                uses,
                min_args: None,
            },
        );
    };
    let reg_mod = |m: &str, f: &str, params: Vec<Ty>, ret: Ty, uses: EffectRow| {
        module_fns.borrow_mut().insert(
            (m.to_string(), f.to_string()),
            StdFnSig {
                generics: vec!["T".into(), "U".into(), "K".into(), "V".into()],
                params,
                ret,
                uses,
                min_args: None,
            },
        );
    };
    let reg_mod_min =
        |m: &str, f: &str, params: Vec<Ty>, ret: Ty, uses: EffectRow, min_args: usize| {
            module_fns.borrow_mut().insert(
                (m.to_string(), f.to_string()),
                StdFnSig {
                    generics: vec!["T".into(), "U".into(), "K".into(), "V".into()],
                    params,
                    ret,
                    uses,
                    min_args: Some(min_args),
                },
            );
        };

    let t = || Ty::TypeParam("T".into());
    let u = || Ty::TypeParam("U".into());
    let k = || Ty::TypeParam("K".into());
    let v = || Ty::TypeParam("V".into());
    let color_ty = || Ty::Struct("Color".into(), vec![]);
    let layout_ty = || Ty::Struct("LayoutSpec".into(), vec![]);
    let mat_ty = || Ty::Struct("Material".into(), vec![]);
    let vnode_ty = || Ty::Struct("VNode".into(), vec![]);
    let ui_inst_ty = || Ty::Struct("UiInstance".into(), vec![]);
    let any_map = || Ty::Map(Box::new(Ty::Str), Box::new(t()));

    // Global prelude functions & constructors
    reg_var(
        "Some",
        &["T"],
        vec![t()],
        Ty::Option(Box::new(t())),
        pure.clone(),
    );
    reg_var(
        "Ok",
        &["T", "E"],
        vec![t()],
        Ty::Result(Box::new(t()), Box::new(Ty::TypeParam("E".into()))),
        pure.clone(),
    );
    reg_var(
        "Err",
        &["T", "E"],
        vec![Ty::TypeParam("E".into())],
        Ty::Result(Box::new(t()), Box::new(Ty::TypeParam("E".into()))),
        pure.clone(),
    );
    reg_var("println", &["T"], vec![t()], Ty::Unit, pure.clone());
    reg_var("print", &["T"], vec![t()], Ty::Unit, pure.clone());
    reg_var("eprintln", &["T"], vec![t()], Ty::Unit, pure.clone());
    reg_var("len", &["T"], vec![t()], Ty::Int, pure.clone());
    reg_var("str", &["T"], vec![t()], Ty::Str, pure.clone());
    reg_var("int", &["T"], vec![t()], Ty::Int, pure.clone());
    reg_var("float", &["T"], vec![t()], Ty::Float, pure.clone());
    reg_var("type_of", &["T"], vec![t()], Ty::Str, pure.clone());
    reg_var(
        "range",
        &[],
        vec![Ty::Int, Ty::Int],
        Ty::List(Box::new(Ty::Int)),
        pure.clone(),
    );
    reg_var("sqrt", &["T"], vec![t()], t(), pure.clone());
    reg_var("abs", &["T"], vec![t()], t(), pure.clone());
    reg_var("min", &["T"], vec![t(), t()], t(), pure.clone());
    reg_var("max", &["T"], vec![t(), t()], t(), pure.clone());
    reg_var("assert", &[], vec![Ty::Bool], Ty::Unit, pure.clone());
    reg_var("expect", &[], vec![Ty::Bool], Ty::Unit, pure.clone());
    for eq_name in ["expect_eq", "assert_eq", "assert_ne"] {
        reg_var(eq_name, &["T"], vec![t(), t()], Ty::Unit, pure.clone());
    }
    for bool_assert in ["assert_true", "assert_false"] {
        reg_var(bool_assert, &[], vec![Ty::Bool], Ty::Unit, pure.clone());
    }
    for any_assert in [
        "assert_ok",
        "assert_err",
        "expect_ok",
        "expect_err",
        "expect_validation_error",
    ] {
        reg_var(any_assert, &["T"], vec![t()], Ty::Unit, pure.clone());
    }
    reg_var("Set", &["T"], vec![], Ty::Set(Box::new(t())), pure.clone());
    reg_var(
        "Linear",
        &["T"],
        vec![t()],
        Ty::Linear(Box::new(t())),
        pure.clone(),
    );
    reg_var(
        "Stream",
        &["T"],
        vec![t()],
        Ty::Streamed(Box::new(t())),
        pure.clone(),
    );
    reg_var(
        "Table",
        &["T"],
        vec![],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_var("Saw", &["T"], vec![t()], Ty::Unit, cap_row("Audit"));
    reg_var(
        "cancel",
        &["T"],
        vec![Ty::Task(Box::new(t()))],
        Ty::Bool,
        pure.clone(),
    );
    reg_var(
        "await_or_cancelled",
        &["T"],
        vec![t()],
        Ty::Option(Box::new(t())),
        pure.clone(),
    );
    reg_var("grad", &["T", "U"], vec![t(), u()], u(), pure.clone());
    reg_var("pbr", &["T"], vec![t()], mat_ty(), pure.clone());
    for cfn in ["oklch", "oklab", "srgb", "p3", "rgb", "rgba", "hsl"] {
        reg_var(cfn, &["T"], vec![t()], color_ty(), pure.clone());
    }
    for lfn in ["stack", "grid", "flow", "pin", "overlay", "free", "orbit"] {
        reg_var(lfn, &["T"], vec![t()], layout_ty(), pure.clone());
    }

    // Capability handler combinators across the closed vocabulary
    for &cap in KNOWN_CAPABILITIES {
        reg_mod(cap, "deny", vec![], any_map(), pure.clone());
        reg_mod(
            cap,
            "scoped",
            vec![Ty::List(Box::new(Ty::Str))],
            any_map(),
            pure.clone(),
        );
        reg_mod(cap, "ephemeral", vec![t()], any_map(), pure.clone());
        reg_mod(cap, "rate", vec![Ty::Int], any_map(), pure.clone());
        reg_mod(cap, "trace", vec![], any_map(), pure.clone());
        reg_mod(cap, "record", vec![], any_map(), pure.clone());
        reg_mod(cap, "replay", vec![], any_map(), pure.clone());
        reg_mod(cap, "mock", vec![any_map()], any_map(), pure.clone());
    }

    // System & Authority modules
    reg_mod("Console", "log", vec![t()], Ty::Unit, cap_row("Console"));
    reg_mod(
        "Console",
        "read_line",
        vec![],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Console"),
    );

    reg_mod("Clock", "now_ms", vec![], Ty::Int, cap_row("Clock"));
    reg_mod(
        "Clock",
        "now_s",
        vec![],
        Ty::Quantity(Box::new(Ty::Float), Unit::base(2, 1.0, "s")),
        cap_row("Clock"),
    );
    reg_mod("Clock", "now_ns", vec![], Ty::Int, cap_row("Clock"));
    reg_mod(
        "Clock",
        "now",
        vec![],
        Ty::Quantity(Box::new(Ty::Float), Unit::base(2, 1.0, "s")),
        cap_row("Clock"),
    );
    reg_mod(
        "Clock",
        "wall",
        vec![],
        Ty::Quantity(Box::new(Ty::Float), Unit::base(2, 1.0, "s")),
        cap_row("Clock"),
    );
    reg_mod(
        "Clock",
        "monotonic",
        vec![],
        Ty::Quantity(Box::new(Ty::Float), Unit::base(2, 1.0, "s")),
        cap_row("Clock"),
    );
    reg_mod(
        "Clock",
        "trusted",
        vec![],
        Ty::Quantity(Box::new(Ty::Float), Unit::base(2, 1.0, "s")),
        cap_row("Clock"),
    );
    reg_mod("Clock", "sleep", vec![t()], Ty::Unit, cap_row("Clock"));
    reg_mod(
        "Clock",
        "after",
        vec![t()],
        Ty::Streamed(Box::new(Ty::Unit)),
        cap_row("Clock"),
    );
    reg_mod(
        "Clock",
        "timer",
        vec![t()],
        Ty::Streamed(Box::new(t())),
        cap_row("Clock"),
    );
    reg_mod("Clock", "add", vec![t(), u()], t(), cap_row("Clock"));

    reg_mod("Random", "float", vec![], Ty::Float, cap_row("Random"));
    reg_mod(
        "Random",
        "int",
        vec![Ty::Int, Ty::Int],
        Ty::Int,
        cap_row("Random"),
    );
    reg_mod(
        "Random",
        "range",
        vec![Ty::Int, Ty::Int],
        Ty::Int,
        cap_row("Random"),
    );
    reg_mod(
        "Random",
        "bytes",
        vec![Ty::Int],
        Ty::Bytes,
        cap_row("Random"),
    );
    reg_mod("Random", "seed", vec![Ty::Int], Ty::Unit, cap_row("Random"));
    reg_mod("Random", "seeded", vec![Ty::Int], Ty::Unit, pure.clone());
    reg_mod(
        "Random",
        "choice",
        vec![Ty::List(Box::new(t()))],
        t(),
        cap_row("Random"),
    );
    reg_mod(
        "Random",
        "pick",
        vec![Ty::List(Box::new(t()))],
        t(),
        cap_row("Random"),
    );
    reg_mod(
        "Random",
        "shuffle",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        cap_row("Random"),
    );

    reg_mod(
        "Net",
        "get",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Net"),
    );
    reg_mod(
        "Net",
        "post",
        vec![Ty::Str, Ty::Str],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Net"),
    );
    for verb in ["put", "delete", "head", "patch"] {
        reg_mod(
            "Net",
            verb,
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
            cap_row("Net"),
        );
    }
    reg_mod(
        "Net",
        "subscribe",
        vec![Ty::Str],
        Ty::Streamed(Box::new(Ty::Str)),
        cap_row("Net"),
    );
    reg_mod(
        "Net",
        "send",
        vec![Ty::Str, t()],
        Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
        cap_row("Net"),
    );
    reg_mod(
        "Net",
        "open",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Net"),
    );

    for fs_cap in ["Fs", "Files"] {
        reg_mod(
            fs_cap,
            "read_text",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "read",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::Bytes), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "write_text",
            vec![Ty::Str, Ty::Str],
            Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "write",
            vec![Ty::Str, Ty::Str],
            Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(fs_cap, "exists", vec![Ty::Str], Ty::Bool, cap_row(fs_cap));
        reg_mod_min(
            fs_cap,
            "list_dir",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::List(Box::new(Ty::Str))), Box::new(Ty::Str)),
            cap_row(fs_cap),
            0,
        );
        reg_mod_min(
            fs_cap,
            "list",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::List(Box::new(Ty::Str))), Box::new(Ty::Str)),
            cap_row(fs_cap),
            0,
        );
        reg_mod(
            fs_cap,
            "mkdir",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "remove",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "read_lines",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::List(Box::new(Ty::Str))), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "copy",
            vec![Ty::Str, Ty::Str],
            Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "rename",
            vec![Ty::Str, Ty::Str],
            Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
        reg_mod(
            fs_cap,
            "watch",
            vec![Ty::Str],
            Ty::Streamed(Box::new(Ty::Str)),
            cap_row(fs_cap),
        );
    }

    reg_mod(
        "Env",
        "get",
        vec![Ty::Str],
        Ty::Option(Box::new(Ty::Str)),
        cap_row("Env"),
    );
    reg_mod(
        "Env",
        "args",
        vec![],
        Ty::List(Box::new(Ty::Str)),
        cap_row("Env"),
    );
    reg_mod("Env", "cwd", vec![], Ty::Str, cap_row("Env"));
    reg_mod("Env", "has", vec![Ty::Str], Ty::Bool, cap_row("Env"));

    for pfn in ["run", "exec", "spawn"] {
        reg_mod_min(
            "Process",
            pfn,
            vec![Ty::Str, Ty::List(Box::new(Ty::Str))],
            Ty::Result(Box::new(any_map()), Box::new(Ty::Str)),
            cap_row("Process"),
            1,
        );
    }
    reg_mod(
        "Process",
        "env",
        vec![Ty::Str],
        Ty::Option(Box::new(Ty::Str)),
        cap_row("Process"),
    );
    reg_mod(
        "Process",
        "exit",
        vec![Ty::Int],
        Ty::Never,
        cap_row("Process"),
    );

    reg_mod_min(
        "Path",
        "join",
        vec![Ty::Str, Ty::Str],
        Ty::Str,
        pure.clone(),
        1,
    );
    reg_mod("Path", "basename", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Path", "dirname", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Path", "ext", vec![Ty::Str], Ty::Str, pure.clone());

    reg_mod("Storage", "durability", vec![], Ty::Str, cap_row("Storage"));
    reg_mod(
        "Storage",
        "read",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Storage"),
    );
    reg_mod(
        "Storage",
        "write",
        vec![Ty::Str, Ty::Str],
        Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
        cap_row("Storage"),
    );
    reg_mod(
        "Storage",
        "delete",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
        cap_row("Storage"),
    );
    reg_mod(
        "Storage",
        "list",
        vec![],
        Ty::List(Box::new(Ty::Str)),
        cap_row("Storage"),
    );

    reg_mod("Audit", "append", vec![Ty::Str], Ty::Unit, cap_row("Audit"));
    reg_mod(
        "Audit",
        "records",
        vec![],
        Ty::List(Box::new(Ty::Str)),
        cap_row("Audit"),
    );
    reg_mod(
        "Audit",
        "query",
        vec![],
        Ty::List(Box::new(Ty::Str)),
        cap_row("Audit"),
    );
    reg_mod("Audit", "verify_chain", vec![], Ty::Bool, cap_row("Audit"));

    reg_mod(
        "Security",
        "profile",
        vec![Ty::Str],
        any_map(),
        pure.clone(),
    );
    reg_mod("Security", "hash_of", vec![t()], Ty::Str, pure.clone());
    reg_mod("Security", "hash", vec![t()], Ty::Str, pure.clone());
    reg_mod(
        "Security",
        "constant_time_eq",
        vec![Ty::Str, Ty::Str],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod_min(
        "Security",
        "kdf",
        vec![Ty::Str, Ty::Str, Ty::Int],
        Ty::Str,
        pure.clone(),
        2,
    );

    reg_mod("Pedersen", "seal", vec![t()], Ty::Str, pure.clone());
    reg_mod(
        "Pedersen",
        "verify",
        vec![Ty::Str, t()],
        Ty::Bool,
        pure.clone(),
    );

    reg_mod_min(
        "Identity",
        "new_did",
        vec![Ty::Str],
        Ty::Str,
        cap_row("Identity"),
        0,
    );
    reg_mod("Identity", "new_key", vec![], Ty::Str, cap_row("Identity"));
    reg_mod("Identity", "sign", vec![t()], Ty::Str, cap_row("Identity"));
    reg_mod(
        "Identity",
        "verify",
        vec![t(), Ty::Str],
        Ty::Bool,
        cap_row("Identity"),
    );
    reg_mod_min(
        "uid",
        "new",
        vec![Ty::Str],
        Ty::Uid("Entity".into()),
        cap_row("Identity"),
        0,
    );

    reg_mod(
        "Clipboard",
        "read",
        vec![],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Clipboard"),
    );
    reg_mod(
        "Clipboard",
        "write",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
        cap_row("Clipboard"),
    );
    reg_mod(
        "Clipboard",
        "write_html",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Unit), Box::new(Ty::Str)),
        cap_row("Clipboard"),
    );

    reg_mod(
        "Camera",
        "stream",
        vec![],
        Ty::Streamed(Box::new(Ty::Bytes)),
        cap_row("Camera"),
    );
    reg_mod(
        "Camera",
        "photo",
        vec![],
        Ty::Result(Box::new(Ty::Bytes), Box::new(Ty::Str)),
        cap_row("Camera"),
    );
    reg_mod(
        "Camera",
        "capture",
        vec![],
        Ty::Result(Box::new(Ty::Bytes), Box::new(Ty::Str)),
        cap_row("Camera"),
    );

    reg_mod(
        "Microphone",
        "stream",
        vec![],
        Ty::Streamed(Box::new(Ty::Bytes)),
        cap_row("Microphone"),
    );
    reg_mod(
        "Microphone",
        "level",
        vec![],
        Ty::Float,
        cap_row("Microphone"),
    );
    reg_mod(
        "Microphone",
        "capture",
        vec![],
        Ty::Result(Box::new(Ty::Bytes), Box::new(Ty::Str)),
        cap_row("Microphone"),
    );

    for s_op in ["pose", "depth", "planes", "mesh"] {
        reg_mod(
            "SpatialSensor",
            s_op,
            vec![],
            any_map(),
            cap_row("SpatialSensor"),
        );
    }
    reg_mod("Haptics", "pulse", vec![t()], Ty::Unit, cap_row("Haptics"));
    reg_mod(
        "Gpu",
        "adapter",
        vec![],
        Ty::Struct("GpuAdapter".into(), vec![]),
        cap_row("Gpu"),
    );
    reg_mod(
        "Gpu",
        "buffer",
        vec![Ty::Int],
        Ty::Struct("GpuBuffer".into(), vec![]),
        cap_row("Gpu"),
    );
    reg_mod("Gpu", "dispatch", vec![t()], Ty::Unit, cap_row("Gpu"));
    reg_mod("Gpu", "required", vec![], Ty::Unit, cap_row("Gpu"));

    reg_mod("Npu", "stub", vec![t()], Ty::Str, cap_row("Npu"));
    reg_mod_min(
        "Npu",
        "local",
        vec![Ty::Str, Ty::Str],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Npu"),
        1,
    );
    reg_mod_min(
        "Npu",
        "remote",
        vec![Ty::Str, Ty::Str],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Npu"),
        1,
    );
    for ai_ns in ["AI", "Ai"] {
        reg_mod(ai_ns, "stub", vec![t()], Ty::Str, cap_row("Npu"));
        reg_mod(
            ai_ns,
            "complete",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
            cap_row("Npu"),
        );
        reg_mod(
            ai_ns,
            "embed",
            vec![Ty::Str],
            Ty::Result(Box::new(Ty::List(Box::new(Ty::Float))), Box::new(Ty::Str)),
            cap_row("Npu"),
        );
    }

    reg_mod(
        "Deploy",
        "publish",
        vec![t()],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Deploy"),
    );
    reg_mod(
        "Deploy",
        "rollout",
        vec![t()],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Deploy"),
    );
    reg_mod(
        "Deploy",
        "rollback",
        vec![t()],
        Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str)),
        cap_row("Deploy"),
    );
    reg_mod("Deploy", "gate", vec![t()], Ty::Bool, cap_row("Deploy"));

    // Math module & constants
    for k in ["pi", "e", "tau", "phi", "sqrt2"] {
        module_consts.insert(("Math".to_string(), k.to_string()), Ty::Float);
    }
    for unary_trig in ["sin", "cos", "tan"] {
        reg_mod("Math", unary_trig, vec![t()], Ty::Float, pure.clone());
    }
    for unary_float in [
        "asin", "acos", "atan", "sinh", "cosh", "tanh", "floor", "ceil", "round", "trunc", "fract",
        "ln", "log2", "log10", "exp",
    ] {
        reg_mod(
            "Math",
            unary_float,
            vec![Ty::Float],
            Ty::Float,
            pure.clone(),
        );
    }
    for dim_preserve in ["sqrt", "cbrt", "abs"] {
        reg_mod("Math", dim_preserve, vec![t()], t(), pure.clone());
    }
    for bin_float in ["min", "max", "pow", "atan2", "hypot"] {
        reg_mod(
            "Math",
            bin_float,
            vec![Ty::Float, Ty::Float],
            Ty::Float,
            pure.clone(),
        );
    }
    reg_mod_min("Math", "clamp", vec![t(), t(), t()], t(), pure.clone(), 3);
    reg_mod(
        "Math",
        "sum",
        vec![Ty::List(Box::new(t()))],
        t(),
        pure.clone(),
    );
    reg_mod(
        "Math",
        "mean",
        vec![Ty::List(Box::new(t()))],
        Ty::Float,
        pure.clone(),
    );
    reg_mod(
        "Math",
        "median",
        vec![Ty::List(Box::new(t()))],
        Ty::Float,
        pure.clone(),
    );
    reg_mod(
        "Math",
        "variance",
        vec![Ty::List(Box::new(t()))],
        Ty::Float,
        pure.clone(),
    );
    reg_mod("Math", "stddev", vec![t()], Ty::Float, pure.clone());
    reg_mod(
        "Math",
        "dot",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(t()))],
        Ty::Float,
        pure.clone(),
    );
    reg_mod(
        "Math",
        "cross",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Math",
        "norm",
        vec![Ty::List(Box::new(t()))],
        t(),
        pure.clone(),
    );
    reg_mod(
        "Math",
        "distance",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(t()))],
        t(),
        pure.clone(),
    );
    reg_mod(
        "Math",
        "transpose",
        vec![Ty::List(Box::new(Ty::List(Box::new(t()))))],
        Ty::List(Box::new(Ty::List(Box::new(t())))),
        pure.clone(),
    );
    reg_mod(
        "Math",
        "mat_mul",
        vec![
            Ty::List(Box::new(Ty::List(Box::new(t())))),
            Ty::List(Box::new(Ty::List(Box::new(t())))),
        ],
        Ty::List(Box::new(Ty::List(Box::new(t())))),
        pure.clone(),
    );
    reg_mod_min(
        "Math",
        "fixed",
        vec![Ty::Float, Ty::Int],
        Ty::Int,
        pure.clone(),
        1,
    );
    reg_mod_min(
        "Math",
        "unfixed",
        vec![Ty::Int, Ty::Int],
        Ty::Float,
        pure.clone(),
        1,
    );
    reg_mod_min(
        "Math",
        "decimal",
        vec![t(), Ty::Int],
        any_map(),
        pure.clone(),
        1,
    );
    reg_mod("Math", "lerp", vec![t(), t(), Ty::Float], t(), pure.clone());
    reg_mod("Math", "gcd", vec![Ty::Int, Ty::Int], Ty::Int, pure.clone());
    reg_mod("Math", "lcm", vec![Ty::Int, Ty::Int], Ty::Int, pure.clone());
    reg_mod("Math", "radians", vec![Ty::Float], Ty::Float, pure.clone());
    reg_mod("Math", "degrees", vec![Ty::Float], Ty::Float, pure.clone());
    reg_mod("Math", "is_nan", vec![Ty::Float], Ty::Bool, pure.clone());
    reg_mod(
        "Math",
        "is_infinite",
        vec![Ty::Float],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod("Math", "sign", vec![t()], Ty::Int, pure.clone());
    reg_mod_min(
        "Math",
        "log",
        vec![Ty::Float, Ty::Float],
        Ty::Float,
        pure.clone(),
        1,
    );
    reg_mod_min(
        "Math",
        "range",
        vec![Ty::Float, Ty::Float, Ty::Float],
        Ty::List(Box::new(Ty::Float)),
        pure.clone(),
        2,
    );

    // Str module
    reg_mod(
        "Str",
        "split",
        vec![Ty::Str, Ty::Str],
        Ty::List(Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod("Str", "trim", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Str", "trim_start", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Str", "trim_end", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Str", "upper", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Str", "lower", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod(
        "Str",
        "contains",
        vec![Ty::Str, Ty::Str],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "starts_with",
        vec![Ty::Str, Ty::Str],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "ends_with",
        vec![Ty::Str, Ty::Str],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "replace",
        vec![Ty::Str, Ty::Str, Ty::Str],
        Ty::Str,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "repeat",
        vec![Ty::Str, Ty::Int],
        Ty::Str,
        pure.clone(),
    );
    reg_mod("Str", "len", vec![Ty::Str], Ty::Int, pure.clone());
    reg_mod("Str", "is_empty", vec![Ty::Str], Ty::Bool, pure.clone());
    reg_mod_min(
        "Str",
        "slice",
        vec![Ty::Str, Ty::Int, Ty::Int],
        Ty::Str,
        pure.clone(),
        2,
    );
    reg_mod(
        "Str",
        "chars",
        vec![Ty::Str],
        Ty::List(Box::new(Ty::Char)),
        pure.clone(),
    );
    reg_mod(
        "Str",
        "lines",
        vec![Ty::Str],
        Ty::List(Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Str",
        "split_lines",
        vec![Ty::Str],
        Ty::List(Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Str",
        "pad_start",
        vec![Ty::Str, Ty::Int, Ty::Str],
        Ty::Str,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "pad_end",
        vec![Ty::Str, Ty::Int, Ty::Str],
        Ty::Str,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "to_int",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Str",
        "to_float",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Float), Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Str",
        "starts_with_any",
        vec![Ty::Str, Ty::List(Box::new(Ty::Str))],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "Str",
        "count",
        vec![Ty::Str, Ty::Str],
        Ty::Int,
        pure.clone(),
    );

    // List module
    reg_mod(
        "List",
        "sort",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "sort_by",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(u()),
                uses: pure.clone(),
            },
        ],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "sort_by_descending",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(u()),
                uses: pure.clone(),
            },
        ],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "reverse",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "unique",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "flatten",
        vec![Ty::List(Box::new(Ty::List(Box::new(t()))))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "concat",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "append",
        vec![Ty::List(Box::new(t())), t()],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "len",
        vec![Ty::List(Box::new(t()))],
        Ty::Int,
        pure.clone(),
    );
    reg_mod(
        "List",
        "is_empty",
        vec![Ty::List(Box::new(t()))],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "List",
        "contains",
        vec![Ty::List(Box::new(t())), t()],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "List",
        "index_of",
        vec![Ty::List(Box::new(t())), t()],
        Ty::Option(Box::new(Ty::Int)),
        pure.clone(),
    );
    reg_mod(
        "List",
        "take",
        vec![Ty::List(Box::new(t())), Ty::Int],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "drop",
        vec![Ty::List(Box::new(t())), Ty::Int],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod_min(
        "List",
        "slice",
        vec![Ty::List(Box::new(t())), Ty::Int, Ty::Int],
        Ty::List(Box::new(t())),
        pure.clone(),
        2,
    );
    reg_mod(
        "List",
        "first",
        vec![Ty::List(Box::new(t()))],
        Ty::Option(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "last",
        vec![Ty::List(Box::new(t()))],
        Ty::Option(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "zip",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(u()))],
        Ty::List(Box::new(Ty::Tuple(vec![t(), u()]))),
        pure.clone(),
    );
    reg_mod(
        "List",
        "enumerate",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(Ty::Tuple(vec![Ty::Int, t()]))),
        pure.clone(),
    );
    reg_mod(
        "List",
        "sum",
        vec![Ty::List(Box::new(t()))],
        t(),
        pure.clone(),
    );
    reg_mod(
        "List",
        "min",
        vec![Ty::List(Box::new(t()))],
        t(),
        pure.clone(),
    );
    reg_mod(
        "List",
        "max",
        vec![Ty::List(Box::new(t()))],
        t(),
        pure.clone(),
    );
    reg_mod(
        "List",
        "map",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(u()),
                uses: pure.clone(),
            },
        ],
        Ty::List(Box::new(u())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "filter",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(Ty::Bool),
                uses: pure.clone(),
            },
        ],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "reduce",
        vec![
            Ty::List(Box::new(t())),
            u(),
            Ty::Fn {
                params: vec![u(), t()],
                ret: Box::new(u()),
                uses: pure.clone(),
            },
        ],
        u(),
        pure.clone(),
    );
    reg_mod(
        "List",
        "any",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(Ty::Bool),
                uses: pure.clone(),
            },
        ],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "List",
        "all",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(Ty::Bool),
                uses: pure.clone(),
            },
        ],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "List",
        "find",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(Ty::Bool),
                uses: pure.clone(),
            },
        ],
        Ty::Option(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "List",
        "flat_map",
        vec![
            Ty::List(Box::new(t())),
            Ty::Fn {
                params: vec![t()],
                ret: Box::new(Ty::List(Box::new(u()))),
                uses: pure.clone(),
            },
        ],
        Ty::List(Box::new(u())),
        pure.clone(),
    );

    // Collections module
    reg_mod(
        "Collections",
        "Set",
        vec![],
        Ty::Set(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "Table",
        vec![],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "Queue",
        vec![],
        Ty::Struct("Queue".into(), vec![]),
        pure.clone(),
    );
    reg_mod("Collections", "push", vec![t(), u()], t(), pure.clone());
    reg_mod(
        "Collections",
        "pop",
        vec![t()],
        Ty::Option(Box::new(u())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "peek",
        vec![t()],
        Ty::Option(Box::new(u())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "PriorityQueue",
        vec![],
        Ty::Struct("PriorityQueue".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "push_priority",
        vec![t(), u(), Ty::Float],
        t(),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "pop_priority",
        vec![t()],
        Ty::Option(Box::new(u())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "Index",
        vec![],
        Ty::Struct("Index".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "lookup",
        vec![t(), Ty::Str],
        Ty::List(Box::new(u())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "GCounter",
        vec![],
        Ty::Struct("GCounter".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "increment",
        vec![t(), Ty::Str],
        t(),
        pure.clone(),
    );
    reg_mod("Collections", "value", vec![t()], Ty::Int, pure.clone());
    reg_mod("Collections", "merge", vec![t(), t()], t(), pure.clone());
    reg_mod(
        "Collections",
        "reverse",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "unique",
        vec![Ty::List(Box::new(t()))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "chunk",
        vec![Ty::List(Box::new(t())), Ty::Int],
        Ty::List(Box::new(Ty::List(Box::new(t())))),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "zip",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(u()))],
        Ty::List(Box::new(Ty::Tuple(vec![t(), u()]))),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "map_get",
        vec![Ty::Map(Box::new(k()), Box::new(v())), k()],
        Ty::Option(Box::new(v())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "map_insert",
        vec![Ty::Map(Box::new(k()), Box::new(v())), k(), v()],
        Ty::Map(Box::new(k()), Box::new(v())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "map_remove",
        vec![Ty::Map(Box::new(k()), Box::new(v())), k()],
        Ty::Option(Box::new(v())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "map_keys",
        vec![Ty::Map(Box::new(k()), Box::new(v()))],
        Ty::List(Box::new(k())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "map_values",
        vec![Ty::Map(Box::new(k()), Box::new(v()))],
        Ty::List(Box::new(v())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "map_merge",
        vec![
            Ty::Map(Box::new(k()), Box::new(v())),
            Ty::Map(Box::new(k()), Box::new(v())),
        ],
        Ty::Map(Box::new(k()), Box::new(v())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "set_add",
        vec![Ty::Set(Box::new(t())), t()],
        Ty::Set(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "set_has",
        vec![Ty::Set(Box::new(t())), t()],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "set_size",
        vec![Ty::Set(Box::new(t()))],
        Ty::Int,
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "set_union",
        vec![Ty::Set(Box::new(t())), Ty::Set(Box::new(t()))],
        Ty::Set(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "list_flatten",
        vec![Ty::List(Box::new(Ty::List(Box::new(t()))))],
        Ty::List(Box::new(t())),
        pure.clone(),
    );
    reg_mod(
        "Collections",
        "list_index_of",
        vec![Ty::List(Box::new(t())), t()],
        Ty::Option(Box::new(Ty::Int)),
        pure.clone(),
    );

    // Data, Collation, Format, Testing
    reg_mod(
        "Json",
        "parse",
        vec![Ty::Str],
        Ty::Result(Box::new(any_map()), Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod("Json", "stringify", vec![t()], Ty::Str, pure.clone());
    reg_mod(
        "Decimal",
        "parse",
        vec![Ty::Str],
        Ty::Result(Box::new(Ty::Decimal), Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Decimal",
        "from_int",
        vec![Ty::Int],
        Ty::Decimal,
        pure.clone(),
    );
    reg_mod("Decimal", "zero", vec![], Ty::Decimal, pure.clone());
    reg_mod(
        "Collation",
        "codepoint",
        vec![Ty::Str, Ty::Str],
        Ty::Int,
        pure.clone(),
    );
    reg_mod(
        "Collation",
        "for",
        vec![Ty::Str],
        Ty::Fn {
            params: vec![Ty::Str, Ty::Str],
            ret: Box::new(Ty::Int),
            uses: pure.clone(),
        },
        pure.clone(),
    );
    reg_mod("fmt", "num", vec![t()], Ty::Str, pure.clone());

    reg_mod("Test", "expect", vec![Ty::Bool], Ty::Unit, pure.clone());
    reg_mod("Test", "assert_eq", vec![t(), t()], Ty::Unit, pure.clone());
    reg_mod("Test", "assert_ne", vec![t(), t()], Ty::Unit, pure.clone());
    reg_mod(
        "Test",
        "assert_true",
        vec![Ty::Bool],
        Ty::Unit,
        pure.clone(),
    );
    reg_mod(
        "Test",
        "assert_false",
        vec![Ty::Bool],
        Ty::Unit,
        pure.clone(),
    );
    reg_mod("Test", "assert_ok", vec![t()], Ty::Unit, pure.clone());
    reg_mod("Test", "assert_err", vec![t()], Ty::Unit, pure.clone());
    reg_mod(
        "Test",
        "probe",
        vec![],
        Ty::Struct("TestProbe".into(), vec![]),
        pure.clone(),
    );
    reg_mod("Test", "render", vec![t()], vnode_ty(), pure.clone());
    reg_mod("Test", "mount", vec![t()], ui_inst_ty(), pure.clone());

    // Spatial & rigs
    reg_mod(
        "Spatial",
        "dot",
        vec![Ty::List(Box::new(t())), Ty::List(Box::new(t()))],
        Ty::Float,
        pure.clone(),
    );
    reg_mod("Spatial", "pbr", vec![t()], mat_ty(), pure.clone());
    reg_mod(
        "Spatial",
        "vec3",
        vec![Ty::Float, Ty::Float, Ty::Float],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "add",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
        ],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "sub",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
        ],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "scale",
        vec![Ty::Struct("Vec3".into(), vec![]), Ty::Float],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "cross",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
        ],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "length",
        vec![Ty::Struct("Vec3".into(), vec![])],
        Ty::Float,
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "normalize",
        vec![Ty::Struct("Vec3".into(), vec![])],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "lerp",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Float,
        ],
        Ty::Struct("Vec3".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "distance",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
        ],
        Ty::Float,
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "transform",
        vec![t(), t(), t()],
        Ty::Struct("Transform".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "box_bounds",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
        ],
        Ty::Struct("BoxBounds".into(), vec![]),
        pure.clone(),
    );
    reg_mod(
        "Spatial",
        "ray_intersects_box",
        vec![
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("Vec3".into(), vec![]),
            Ty::Struct("BoxBounds".into(), vec![]),
        ],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod_min("OrbitRig", "create", vec![t()], any_map(), pure.clone(), 0);
    reg_mod_min("PlaneDrag", "create", vec![t()], any_map(), pure.clone(), 0);
    reg_mod_min(
        "Selectable",
        "create",
        vec![t()],
        any_map(),
        pure.clone(),
        0,
    );
    reg_mod(
        "StudioLights",
        "three_point",
        vec![],
        any_map(),
        pure.clone(),
    );

    // UI, Web, Color, Sanitize, Forms, Router, Url, Layout, Theme, Media, Product
    reg_mod("UI", "mount", vec![t()], ui_inst_ty(), pure.clone());
    reg_mod("UI", "render", vec![t()], vnode_ty(), pure.clone());
    reg_mod("UI", "to_html", vec![t()], Ty::Str, pure.clone());
    reg_mod(
        "UI",
        "a11y_audit",
        vec![t()],
        Ty::List(Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod_min(
        "UI",
        "el",
        vec![Ty::Str, any_map(), Ty::List(Box::new(vnode_ty()))],
        vnode_ty(),
        pure.clone(),
        1,
    );
    reg_mod("UI", "text", vec![Ty::Str], vnode_ty(), pure.clone());
    reg_mod(
        "UI",
        "fragment",
        vec![Ty::List(Box::new(vnode_ty()))],
        vnode_ty(),
        pure.clone(),
    );
    for tag_fn in [
        "box", "row", "col", "grid", "stack", "button", "input", "link", "heading", "list",
        "badge", "toast", "dialog",
    ] {
        reg_mod_min("UI", tag_fn, vec![t(), u()], vnode_ty(), pure.clone(), 0);
    }
    reg_mod(
        "UI",
        "click",
        vec![ui_inst_ty(), Ty::Str],
        ui_inst_ty(),
        pure.clone(),
    );
    reg_mod(
        "UI",
        "input",
        vec![ui_inst_ty(), Ty::Str, Ty::Str],
        ui_inst_ty(),
        pure.clone(),
    );
    reg_mod(
        "UI",
        "submit",
        vec![ui_inst_ty()],
        ui_inst_ty(),
        pure.clone(),
    );

    reg_mod_min(
        "Color",
        "oklch",
        vec![Ty::Float, Ty::Float, Ty::Float, Ty::Float],
        color_ty(),
        pure.clone(),
        3,
    );
    reg_mod_min(
        "Color",
        "rgb",
        vec![Ty::Int, Ty::Int, Ty::Int, Ty::Float],
        color_ty(),
        pure.clone(),
        3,
    );
    reg_mod("Color", "hex", vec![Ty::Str], color_ty(), pure.clone());
    reg_mod("Color", "luminance", vec![t()], Ty::Float, pure.clone());
    reg_mod("Color", "contrast", vec![t(), t()], Ty::Float, pure.clone());
    reg_mod_min(
        "Color",
        "meets_aa",
        vec![t(), t(), Ty::Bool],
        Ty::Bool,
        pure.clone(),
        2,
    );
    reg_mod(
        "Color",
        "mix",
        vec![t(), t(), Ty::Float],
        color_ty(),
        pure.clone(),
    );
    reg_mod(
        "Color",
        "lighten",
        vec![t(), Ty::Float],
        color_ty(),
        pure.clone(),
    );
    reg_mod(
        "Color",
        "darken",
        vec![t(), Ty::Float],
        color_ty(),
        pure.clone(),
    );

    reg_mod("Sanitize", "html", vec![t()], Ty::Str, pure.clone());
    reg_mod("Sanitize", "url", vec![t()], Ty::Str, pure.clone());
    reg_mod("Sanitize", "escape_html", vec![t()], Ty::Str, pure.clone());
    reg_mod("Sanitize", "text", vec![t()], Ty::Str, pure.clone());

    reg_mod("Web", "escape_html", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod("Web", "sanitize_html", vec![t()], Ty::Str, pure.clone());
    reg_mod("Web", "slugify", vec![Ty::Str], Ty::Str, pure.clone());
    reg_mod(
        "Web",
        "class_names",
        vec![Ty::List(Box::new(t()))],
        Ty::Str,
        pure.clone(),
    );
    reg_mod(
        "Web",
        "match_route",
        vec![Ty::Str, Ty::Str],
        Ty::Option(Box::new(Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str)))),
        pure.clone(),
    );
    reg_mod(
        "Web",
        "query_parse",
        vec![Ty::Str],
        Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Web",
        "query_encode",
        vec![Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str))],
        Ty::Str,
        pure.clone(),
    );

    reg_mod(
        "Router",
        "match_path",
        vec![Ty::Str, Ty::Str],
        Ty::Option(Box::new(Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str)))),
        pure.clone(),
    );
    reg_mod(
        "Router",
        "build",
        vec![Ty::Str, Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str))],
        Ty::Str,
        pure.clone(),
    );

    reg_mod("Url", "parse", vec![Ty::Str], any_map(), pure.clone());
    reg_mod(
        "Url",
        "query_parse",
        vec![Ty::Str],
        Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str)),
        pure.clone(),
    );
    reg_mod(
        "Url",
        "query_encode",
        vec![Ty::Map(Box::new(Ty::Str), Box::new(Ty::Str))],
        Ty::Str,
        pure.clone(),
    );

    reg_mod("Forms", "email", vec![Ty::Str], Ty::Bool, pure.clone());
    reg_mod(
        "Forms",
        "min_len",
        vec![Ty::Str, Ty::Int],
        Ty::Bool,
        pure.clone(),
    );
    reg_mod("Forms", "required", vec![Ty::Str], Ty::Bool, pure.clone());
    reg_mod(
        "Forms",
        "validate",
        vec![any_map(), any_map()],
        Ty::Result(Box::new(any_map()), Box::new(Ty::List(Box::new(Ty::Str)))),
        pure.clone(),
    );

    reg_mod_min(
        "Layout",
        "stack",
        vec![Ty::Str, t(), Ty::Str],
        layout_ty(),
        pure.clone(),
        1,
    );
    reg_mod_min(
        "Layout",
        "grid",
        vec![Ty::Str, t()],
        layout_ty(),
        pure.clone(),
        1,
    );
    reg_mod_min("Layout", "flow", vec![t()], layout_ty(), pure.clone(), 0);
    reg_mod("Layout", "pin", vec![any_map()], layout_ty(), pure.clone());
    reg_mod(
        "Theme",
        "to_css_vars",
        vec![any_map()],
        Ty::Str,
        pure.clone(),
    );

    reg_mod(
        "Media",
        "image_info",
        vec![Ty::Int, Ty::Int, Ty::Str],
        any_map(),
        pure.clone(),
    );
    reg_mod(
        "Media",
        "resize_dims",
        vec![Ty::Int, Ty::Int, Ty::Int],
        Ty::Tuple(vec![Ty::Int, Ty::Int]),
        pure.clone(),
    );
    reg_mod(
        "Media",
        "clamp_volume",
        vec![Ty::Float],
        Ty::Float,
        pure.clone(),
    );
    reg_mod(
        "Media",
        "formats",
        vec![],
        Ty::List(Box::new(Ty::Str)),
        pure.clone(),
    );

    module_consts.insert(
        ("Product".to_string(), "canon_version".to_string()),
        Ty::Int,
    );
    reg_mod("Product", "info", vec![Ty::Str], any_map(), pure.clone());

    StdCatalog {
        globals,
        module_fns: module_fns.into_inner(),
        module_consts,
        struct_names,
    }
}
