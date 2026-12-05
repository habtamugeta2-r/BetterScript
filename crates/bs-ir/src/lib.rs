//! Intermediate Representations, Bytecode Compiler, Runtime Value Model, and Formal Kernel for BetterScript.

#![allow(clippy::result_large_err)]
#![allow(clippy::type_complexity)]
pub mod bytecode;
pub mod cfg;
pub mod codec;
pub mod core_kernel;
pub mod desugar;
pub mod domain_ir;
pub mod executable;
pub mod lower;
pub mod optimize;
pub mod tir;
pub mod value;
