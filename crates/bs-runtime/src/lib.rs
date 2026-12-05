#![allow(
    clippy::result_large_err,
    clippy::type_complexity,
    clippy::too_many_arguments
)]

//! BetterScript bytecode virtual machine and modular runtime subsystems:
//! glitch-free reactivity, fuel-metered boundary validators, stratified Datalog,
//! forward/reverse autodiff, cooperative async tasks, ACID transactions, and stdlib host.

pub mod autodiff;
pub mod bsc_vm;
pub mod canon {
    pub use bs_util::hash::{sha256_bytes, sha256_hex};
}
pub mod datalog;
pub mod json {
    pub use bs_ir::value::{parse_json_value, to_json_string};
    pub use bs_util::json::*;
}
pub use bs_pkg as module;
pub mod reactive;
pub mod runtime;
pub mod scene;
pub use bs_stdlib as stdlib;
pub mod unit_vm;
pub mod validator;
pub use bs_ir::value;
pub use bs_ir::value::Value;
pub mod vm;

pub use bsc_vm::{eval_unit, run_unit_tests, LiveComponent, RefreshStats};
pub use runtime::{Runtime, ServiceProxyFn, TestReport};
