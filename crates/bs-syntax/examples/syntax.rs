//! Minimal real-world usage of the already-built `bs-syntax` library.
//!
//! `cargo run -p bs-syntax --example syntax`
//!
//! `bs-syntax` (lexer + layout + parser + grammar-law checker + canonical
//! formatter + AST) is a standalone crate. Everything a tool needs to read,
//! validate, format, and inspect BetterScript is one `use` away — no compiler
//! internals, no extra dependencies beyond `bs-diagnostics` + `bs-units`.

use bs_syntax::fmt::format_source;
use bs_syntax::grammar::verify_leading_token_injectivity;
use bs_syntax::lexer::Lexer;
use bs_syntax::parser::Parser;
use bs_syntax::token::keyword_from_str;
use bs_units::parse_unit;

const SRC: &str = r#"
# a tiny BetterScript module
module demo

fn speed(distance: m, duration: s) -> m/s =
    distance / duration

let v = speed(120m, 12s)
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Lex into layout-resolved tokens (INDENT/DEDENT/NEWLINE synthesized).
    let tokens = Lexer::tokenize_source(SRC)?;
    println!("tokens: {}", tokens.len());

    // 2. Parse into an AST. `Parser::parse_source` = lex + parse in one call.
    let program = Parser::parse_source(SRC)?;
    println!(
        "module: {:?}, imports: {}, items: {}",
        program.module,
        program.imports.len(),
        program.items.len()
    );

    // 3. Parse a single expression / type / pattern on its own.
    let expr = Parser::parse_expr_str("120m / 12s + 5m/s")?;
    println!("expr ok: {expr:?}");

    // standalone type + pattern parsing (`Parser::new(Lexer::lex(..)?)`)
    let ty = {
        let mut p = Parser::new(Lexer::lex("m/s^2")?);
        p.parse_type_expr()?
    };
    println!("type ok: {ty:?}");
    let pat = {
        let mut p = Parser::new(Lexer::lex("Some(x) | None")?);
        p.parse_pattern()?
    };
    println!("pattern ok: {pat:?}");

    // 4. Canonical, idempotent formatting.
    let formatted = format_source(SRC)?;
    println!("--- formatted ---\n{formatted}");

    // 5. Grammar law: the leading-token table is injective (L-104).
    let report = verify_leading_token_injectivity()?;
    println!(
        "grammar: {} rules, {} precedence levels, {} collisions",
        report.rules_checked,
        report.precedence_chain_len,
        report.collisions.len()
    );

    // 6. Keyword check + dimensional unit algebra (re-exported `bs-units`).
    println!("'fn' keyword? {}", keyword_from_str("fn").is_some());
    let unit = parse_unit("kg*m/s^2")?;
    println!("unit 'kg*m/s^2' => {unit}");

    Ok(())
}
