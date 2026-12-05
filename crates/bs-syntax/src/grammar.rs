//! Appendix A.8.1 & A.11: Lexical-Orthogonality Law (Edition 4, amended v22.0).
//!
//! Every construct is identified by its leading token pair `(tok0, tok1)` inside its
//! enclosing context class (`Declaration`, `Statement`, `Expression`, `Annotation`),
//! where members of a declared precedence chain count as one construct.
//! Conformance class T1 verifies injectivity and rejects collisions with `L-104`.

use std::collections::BTreeMap;

use bs_diagnostics::{BsError, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContextClass {
    Declaration,
    Statement,
    Expression,
    Annotation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadingRule {
    pub production: &'static str,
    pub class: ContextClass,
    pub first: &'static str,
    pub second: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrammarReport {
    pub rules_checked: usize,
    pub precedence_chain_len: usize,
    pub collisions: Vec<(ContextClass, String, &'static str, &'static str)>,
}

/// Normative expression precedence chain (Ch. 8.2 / Appendix A.8.1):
/// treated as a single construct for leading-token injectivity.
pub const EXPRESSION_PRECEDENCE_CHAIN: &[&str] = &[
    "assignment",
    "ternary",
    "coalesce",
    "logical_or",
    "logical_and",
    "bit_or",
    "bit_xor",
    "bit_and",
    "comparison",
    "range",
    "additive",
    "multiplicative",
    "unary",
    "power",
    "postfix",
    "primary",
];

/// Complete leading-token table across the four context classes (Edition 52.0 / v4.0+A.11).
pub fn leading_token_table() -> Vec<LeadingRule> {
    use ContextClass::*;
    vec![
        // Declarations
        LeadingRule {
            production: "module_decl",
            class: Declaration,
            first: "module",
            second: None,
        },
        LeadingRule {
            production: "import_decl",
            class: Declaration,
            first: "import",
            second: None,
        },
        LeadingRule {
            production: "const_decl",
            class: Declaration,
            first: "const",
            second: None,
        },
        LeadingRule {
            production: "let_decl",
            class: Declaration,
            first: "let",
            second: None,
        },
        LeadingRule {
            production: "let_mut_decl",
            class: Declaration,
            first: "let",
            second: Some("mut"),
        },
        LeadingRule {
            production: "state_decl",
            class: Declaration,
            first: "state",
            second: None,
        },
        LeadingRule {
            production: "store_decl",
            class: Declaration,
            first: "store",
            second: None,
        },
        LeadingRule {
            production: "derived_decl",
            class: Declaration,
            first: "derived",
            second: None,
        },
        LeadingRule {
            production: "lens_decl",
            class: Declaration,
            first: "lens",
            second: None,
        },
        LeadingRule {
            production: "effect_decl",
            class: Declaration,
            first: "effect",
            second: None,
        },
        LeadingRule {
            production: "unit_decl",
            class: Declaration,
            first: "unit",
            second: None,
        },
        LeadingRule {
            production: "type_decl",
            class: Declaration,
            first: "type",
            second: None,
        },
        LeadingRule {
            production: "validator_decl",
            class: Declaration,
            first: "validator",
            second: None,
        },
        LeadingRule {
            production: "struct_decl",
            class: Declaration,
            first: "struct",
            second: None,
        },
        LeadingRule {
            production: "enum_decl",
            class: Declaration,
            first: "enum",
            second: None,
        },
        LeadingRule {
            production: "trait_decl",
            class: Declaration,
            first: "trait",
            second: None,
        },
        LeadingRule {
            production: "impl_decl",
            class: Declaration,
            first: "impl",
            second: None,
        },
        LeadingRule {
            production: "fn_decl",
            class: Declaration,
            first: "fn",
            second: None,
        },
        LeadingRule {
            production: "async_fn_decl",
            class: Declaration,
            first: "async",
            second: Some("fn"),
        },
        LeadingRule {
            production: "component_decl",
            class: Declaration,
            first: "component",
            second: None,
        },
        LeadingRule {
            production: "behavior_decl",
            class: Declaration,
            first: "behavior",
            second: None,
        },
        LeadingRule {
            production: "mixin_decl",
            class: Declaration,
            first: "mixin",
            second: None,
        },
        LeadingRule {
            production: "view_decl",
            class: Declaration,
            first: "view",
            second: None,
        },
        LeadingRule {
            production: "tokens_decl",
            class: Declaration,
            first: "tokens",
            second: None,
        },
        LeadingRule {
            production: "rel_decl",
            class: Declaration,
            first: "rel",
            second: None,
        },
        LeadingRule {
            production: "session_decl",
            class: Declaration,
            first: "session",
            second: None,
        },
        LeadingRule {
            production: "service_decl",
            class: Declaration,
            first: "service",
            second: None,
        },
        LeadingRule {
            production: "product_decl",
            class: Declaration,
            first: "product",
            second: None,
        },
        LeadingRule {
            production: "catalogue_decl",
            class: Declaration,
            first: "catalogue",
            second: None,
        },
        LeadingRule {
            production: "migrate_decl",
            class: Declaration,
            first: "migrate",
            second: None,
        },
        LeadingRule {
            production: "test_decl",
            class: Declaration,
            first: "test",
            second: None,
        },
        LeadingRule {
            production: "property_decl",
            class: Declaration,
            first: "property",
            second: None,
        },
        LeadingRule {
            production: "capability_decl",
            class: Declaration,
            first: "@",
            second: Some("capability"),
        },
        // Statements
        LeadingRule {
            production: "stmt_let",
            class: Statement,
            first: "let",
            second: None,
        },
        LeadingRule {
            production: "stmt_let_mut",
            class: Statement,
            first: "let",
            second: Some("mut"),
        },
        LeadingRule {
            production: "stmt_state",
            class: Statement,
            first: "state",
            second: None,
        },
        LeadingRule {
            production: "stmt_derived",
            class: Statement,
            first: "derived",
            second: None,
        },
        LeadingRule {
            production: "stmt_effect",
            class: Statement,
            first: "effect",
            second: None,
        },
        LeadingRule {
            production: "stmt_on",
            class: Statement,
            first: "on",
            second: None,
        },
        LeadingRule {
            production: "stmt_attest",
            class: Statement,
            first: "attest",
            second: None,
        },
        LeadingRule {
            production: "stmt_return",
            class: Statement,
            first: "return",
            second: None,
        },
        LeadingRule {
            production: "stmt_break",
            class: Statement,
            first: "break",
            second: None,
        },
        LeadingRule {
            production: "stmt_continue",
            class: Statement,
            first: "continue",
            second: None,
        },
        LeadingRule {
            production: "stmt_for",
            class: Statement,
            first: "for",
            second: None,
        },
        LeadingRule {
            production: "stmt_while",
            class: Statement,
            first: "while",
            second: None,
        },
        LeadingRule {
            production: "stmt_while_let",
            class: Statement,
            first: "while",
            second: Some("let"),
        },
        LeadingRule {
            production: "stmt_loop",
            class: Statement,
            first: "loop",
            second: None,
        },
        LeadingRule {
            production: "stmt_transaction",
            class: Statement,
            first: "transaction",
            second: None,
        },
        LeadingRule {
            production: "stmt_handle",
            class: Statement,
            first: "handle",
            second: None,
        },
        LeadingRule {
            production: "stmt_rel",
            class: Statement,
            first: "rel",
            second: None,
        },
        // Expressions (special forms + single expression chain construct)
        LeadingRule {
            production: "expr_chain",
            class: Expression,
            first: "<expr_prefix>",
            second: None,
        },
        LeadingRule {
            production: "expr_if",
            class: Expression,
            first: "if",
            second: None,
        },
        LeadingRule {
            production: "expr_match",
            class: Expression,
            first: "match",
            second: None,
        },
        LeadingRule {
            production: "expr_lambda",
            class: Expression,
            first: "|",
            second: None,
        },
        LeadingRule {
            production: "expr_async_lambda",
            class: Expression,
            first: "async",
            second: Some("|"),
        },
        LeadingRule {
            production: "expr_transaction",
            class: Expression,
            first: "transaction",
            second: None,
        },
        LeadingRule {
            production: "expr_handle",
            class: Expression,
            first: "handle",
            second: None,
        },
        LeadingRule {
            production: "expr_declassify",
            class: Expression,
            first: "declassify",
            second: None,
        },
        LeadingRule {
            production: "expr_declassify_tier",
            class: Expression,
            first: "declassify",
            second: Some("at"),
        },
        LeadingRule {
            production: "expr_query",
            class: Expression,
            first: "query",
            second: None,
        },
        LeadingRule {
            production: "expr_grad",
            class: Expression,
            first: "grad",
            second: None,
        },
        LeadingRule {
            production: "expr_start",
            class: Expression,
            first: "start",
            second: Some("("),
        },
        LeadingRule {
            production: "expr_await",
            class: Expression,
            first: "await",
            second: None,
        },
        LeadingRule {
            production: "expr_panic",
            class: Expression,
            first: "panic",
            second: Some("("),
        },
        // Annotations
        LeadingRule {
            production: "attr_general",
            class: Annotation,
            first: "@",
            second: Some("ident"),
        },
        LeadingRule {
            production: "attr_capability",
            class: Annotation,
            first: "@",
            second: Some("capability"),
        },
    ]
}

/// Verify T1 / L-104 injectivity over the BetterScript leading-token table.
pub fn verify_leading_token_injectivity() -> Result<GrammarReport, BsError> {
    let rules = leading_token_table();
    let mut seen: BTreeMap<(ContextClass, String), &'static str> = BTreeMap::new();
    let mut collisions = Vec::new();
    for r in &rules {
        let key_str = match r.second {
            Some(s) => format!("{} {}", r.first, s),
            None => r.first.to_string(),
        };
        if let Some(prev) = seen.insert((r.class, key_str.clone()), r.production) {
            collisions.push((r.class, key_str, prev, r.production));
        }
    }
    if let Some((cls, key, a, b)) = collisions.first() {
        return Err(BsError::new(
            "L-104",
            format!("leading token pair '{key}' in {cls:?} collides between '{a}' and '{b}'"),
        )
        .with_span(Span::unknown()));
    }
    Ok(GrammarReport {
        rules_checked: rules.len(),
        precedence_chain_len: EXPRESSION_PRECEDENCE_CHAIN.len(),
        collisions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t1_leading_token_table_is_injective() {
        let rep = verify_leading_token_injectivity().expect("grammar must satisfy A.8.1");
        assert!(rep.rules_checked > 50);
        assert!(rep.collisions.is_empty());
    }
}
