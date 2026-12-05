# bs-syntax

Standalone, dependency-light BetterScript syntax frontend crate (`bs-syntax`).
Depends only on [`bs-diagnostics`](../bs-diagnostics) and [`bs-units`](../bs-units) — zero external crates.

## Public Modules

| Module | Contents |
| :--- | :--- |
| `token` | `TokenKind`, `Token`, `keyword_from_str`, `class_tag` (85 reserved keywords + `true`/`false`). |
| `lexer` | Layout-sensitive UTF-8 lexer emitting `NEWLINE`, `INDENT`, `DEDENT`, `EOF`, string interpolation (`L-101`–`L-103`, `P-101`–`P-102`). |
| `ast` | Full AST (`Program`, `Item`, `ItemKind`, `Stmt`, `Expr`, `ExprKind`, `Pattern`, `TypeExpr`, `ViewNode`, `StyleItem`, DSL declarations). |
| `parser` | Modular recursive-descent + Pratt parser (`Parser::parse_source`, `Parser::parse_expr_str`, `parse_item`, `parse_stmt`, `parse_pattern`, `parse_type_expr`, `P-103`–`P-105`). |
| `grammar` | Leading-token injectivity verifier (`verify_leading_token_injectivity`, 65 rules across 4 `ContextClass`es, 16-level `EXPRESSION_PRECEDENCE_CHAIN`, `L-104`). |
| `fmt` | Canonical, idempotent, round-trip formatter (`format_source`, 4-space layout, 3-tier import sort, `L-105`, `P-102`). |

## Usage

```rust
use bs_syntax::fmt::format_source;
use bs_syntax::grammar::verify_leading_token_injectivity;
use bs_syntax::lexer::Lexer;
use bs_syntax::parser::Parser;

let src = "fn speed(distance: m, duration: s) -> m/s =\n    distance / duration\n";
let program = Parser::parse_source(src)?;
let tokens = Lexer::tokenize_source(src)?;
let pretty = format_source(src)?;
assert_eq!(format_source(&pretty)?, pretty);
assert!(verify_leading_token_injectivity()?.collisions.is_empty());
```

Runnable example:

```bash
cargo run -p bs-syntax --example syntax
```

See [`../../SYNTAX.md`](../../SYNTAX.md) for the complete surface grammar and [`../../CHECKER-STATUS.md`](../../CHECKER-STATUS.md) for semantic checking coverage in `bs-check` and `bs-runtime`.
