//! BetterScript standard library (`std/...`).
//!
//! Recreated as a separate tree outside the compiler. The compiler includes
//! this module as `crate::stdlib`; nothing here depends on compiler internals
//! beyond `Value`, diagnostics, units, canonicalization, and `Runtime`.
//!
//! See `LANGUAGE-REFERENCE.md` §14 and BOOK Chapter 48 for the specification.
//! The specification is outline-level; this file enumerates the small, stable
//! native surface the runtime actually provides.

mod core;
mod json;
mod modules;

pub use modules::{install_prelude, load_std_module};

/// Standard library version.
pub const STDLIB_VERSION: &str = "0.1.0";

/// The 13 modules named by LANGUAGE-REFERENCE §14.1.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirteen_std_modules_are_named_and_loadable() {
        assert_eq!(
            STD_MODULES.len(),
            13,
            "LANGUAGE-REFERENCE §14.1 names 13 std modules"
        );
        assert!(STD_MODULES.contains(&"std/media"));
        for spec in STD_MODULES {
            assert!(
                load_std_module(spec).is_some(),
                "std module {spec} must be loadable"
            );
        }
    }

    #[test]
    fn unknown_std_module_is_not_invented() {
        assert!(load_std_module("std/definitely-not-real").is_none());
    }
}
