//! BetterScript standard library (`bs-stdlib` / `std/...`).
//!
//! Real workspace crate providing BOTH:
//! - Runtime native modules (`install_prelude`, `load_std_module`)
//! - The single authoritative static signature & capability catalog (`catalog`)
//!   consumed directly by `bs-check`.

#![allow(clippy::result_large_err)]
#![allow(clippy::type_complexity)]

pub mod authority;
pub mod catalog;
pub mod collections;
pub mod core;
pub mod math;
pub mod platform;
pub mod prelude;
pub mod system;

pub use catalog::{
    std_catalog, StdCatalog, StdFnSig, ALIAS_STD_MODULES, DERIVED_TRAITS, KNOWN_CAPABILITIES,
    KNOWN_MODULES, STDLIB_VERSION, STD_MODULES,
};
pub use prelude::{install_prelude, load_std_module};

#[cfg(test)]
mod tests {
    use super::*;
    use bs_ir::value::{Env, Value};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn thirteen_std_modules_are_named_and_loadable() {
        assert_eq!(STD_MODULES.len(), 13);
        assert!(STD_MODULES.contains(&"std/media"));
        for spec in STD_MODULES {
            assert!(
                load_std_module(spec).is_some(),
                "std module {spec} must be loadable"
            );
        }
        for spec in ALIAS_STD_MODULES {
            assert!(
                load_std_module(spec).is_some(),
                "alias std module {spec} must be loadable"
            );
        }
    }

    #[test]
    fn unknown_std_module_is_not_invented() {
        assert!(load_std_module("std/definitely-not-real").is_none());
    }

    #[test]
    fn catalog_matches_runtime_prelude_bindings() {
        let env = Rc::new(RefCell::new(Env::new(None)));
        install_prelude(&env);
        let cat = std_catalog();
        let mut missing = Vec::new();

        for name in cat.globals.keys() {
            if env.borrow().get_val(name).is_none() {
                missing.push(format!("global '{name}'"));
            }
        }

        for (mod_name, fn_name) in cat.module_fns.keys() {
            let Some(mval) = env.borrow().get_val(mod_name) else {
                missing.push(format!("module '{mod_name}' (for '{fn_name}')"));
                continue;
            };
            let Value::Module(map) = mval else {
                missing.push(format!("'{mod_name}' is not a Module"));
                continue;
            };
            if !map.contains_key(fn_name) {
                missing.push(format!("{mod_name}.{fn_name}"));
            }
        }
        assert!(
            missing.is_empty(),
            "catalog entries missing from runtime prelude:\n  {}",
            missing.join("\n  ")
        );
    }
}
