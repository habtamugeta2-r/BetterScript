#![allow(clippy::result_large_err)]

//! Lexical, syntactic, grammar-law, and formatting infrastructure for BetterScript.

pub mod ast;
pub mod fmt;
pub mod grammar;
pub mod lexer;
pub mod parser;
pub mod token;
