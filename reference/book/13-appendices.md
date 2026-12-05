# Appendices

---

# Appendix A. Grammar (EBNF)

This grammar is a *reference* grammar: it defines the accepted language in a form an implementer can start from. It is written in ISO/IEC 14977-style EBNF with `{}` for repetition, `[]` for optionality, and `|` for alternatives. Layout rules are handled by the `INDENT`/`DEDENT` tokens produced by the layout algorithm (A.9); they are shown explicitly here so that the grammar's shape matches the parser's.

## A.1 Lexical grammar

```ebnf
file            = [ module_decl ] , { import_decl } , { declaration } ;
module_decl     = "module" , path ;
path            = ident , { "/" , ident } ;

ident           = lower_ident | upper_ident | "_" ;
lower_ident     = lower , { lower | digit | "_" } ;
upper_ident     = upper , { upper | digit | "_" } ;
lower           = "a" | … | "z" | unicode_ll ;
upper           = "A" | … | "Z" | unicode_lu ;

comment         = "#" , { any_char - newline } , newline ;
doc_comment     = "###" , { any_char - newline } , newline ;

number          = int_lit | float_lit ;
int_lit         = dec_int | hex_int | bin_int , [ unit_suffix ] ;
hex_int         = "0x" , hex_digit , { hex_digit } ;
bin_int         = "0b" , ( "0" | "1" ) , { "0" | "1" } ;
float_lit       = dec_int , "." , dec_digit , { dec_digit } , [ exponent ] , [ unit_suffix ]
                | dec_int , exponent , [ unit_suffix ] ;
unit_suffix     = unit_atom , { ( "*" | "/" ) , unit_atom } ;     (* no whitespace *)
unit_atom       = ident , [ "^" , ( int_lit | "(" , rational , ")" ) ] ;

string          = '"' , { string_char | interpolation | escape } , '"' ;
raw_string      = 'r"' , { any_char - '"' } , '"' ;
bytes_lit       = 'b"' , { hex_byte | escape } , '"' ;
interpolation   = "{" , expr , "}" ;
escape          = "\\" , ( '"' | "\\" | "n" | "t" | "r" | "{" | "}" ) ;
char_lit        = "'" , ( any_char - "'" | escape ) , "'" ;
```

## A.2 Declarations

```ebnf
declaration     = attr_list ,
                  ( const_decl | let_decl | type_decl | struct_decl | enum_decl
                  | trait_decl | impl_decl | fn_decl | component_decl
                  | behavior_decl | mixin_decl | view_decl | session_decl
                  | rel_decl | service_decl | product_decl | tokens_decl
                  | handle_decl | test_decl | migrate_decl ) ;

attr_list       = { "@" , attr_name , [ "(" , attr_args , ")" ] , newline } ;
attr_name       = ident ;
attr_args       = attr_arg , { "," , attr_arg } ;
attr_arg        = ident , [ ":" , expr ] | expr ;

const_decl      = "const" , ident , [ ":" , type ] , "=" , expr , newline ;
let_decl        = "let" , [ "mut" ] , ident , [ ":" , type ] , "=" , expr , newline ;
type_decl       = "type" , upper_ident , [ generic_params ] , "=" , type ,
                  [ "where" , predicate ] , newline ;

struct_decl     = "struct" , upper_ident , [ generic_params ] , ":" , INDENT ,
                  { field_decl } , DEDENT ;
field_decl      = attr_list , ident , ":" , type , [ "=" , expr ] , newline ;

enum_decl       = "enum" , upper_ident , [ generic_params ] , [ "open" ] , ":" , INDENT ,
                  { variant_decl } , DEDENT ;
variant_decl    = upper_ident , [ "(" , field_list , ")" ] , newline ;

trait_decl      = "trait" , upper_ident , ":" , INDENT , { fn_sig } , DEDENT ;
impl_decl       = "impl" , upper_ident , "for" , type , ":" , INDENT , { fn_decl } , DEDENT ;

fn_decl         = [ "async" ] , "fn" , ident , [ generic_params ] ,
                  "(" , [ param_list ] , ")" , [ "->" , type ] ,
                  [ "uses" , "{" , [ cap_list ] , "}" ] ,
                  ( ":" , block | "=" , expr , newline ) ;
fn_sig          = [ "async" ] , "fn" , ident , "(" , [ param_list ] , ")" ,
                  [ "->" , type ] , [ "uses" , "{" , [ cap_list ] , "}" ] ;
param_list      = param , { "," , param } ;
param           = ident , ":" , type , [ "=" , expr ] ;

generic_params  = "<" , generic_param , { "," , generic_param } , ">" ;
generic_param   = upper_ident , [ ":" , bound_list ] ;
bound_list      = bound , { "+" , bound } ;
```

## A.3 Components, behaviors, mixins, views

```ebnf
component_decl  = "component" , upper_ident , [ "(" , param_list , ")" ] ,
                  [ "uses" , "{" , [ cap_list ] , "}" ] , ":" , INDENT ,
                  { logic_facet | view_facet | style_facet } , DEDENT ;
logic_facet     = "logic" , ":" , INDENT , { logic_item } , DEDENT ;
logic_item      = state_decl | store_decl | derived_decl | lens_decl
                | fn_decl | effect_block | on_handler | transaction_block
                | handle_decl | view_decl ;

state_decl      = attr_list , "state" , ident , ":" , type , "=" , expr , newline ;
store_decl      = attr_list , "store" , ident , ":" , type , "=" , expr , newline ,
                  [ INDENT , { store_clause } , DEDENT ] ;
store_clause    = "invariant" , ":" , expr , newline
                | "on" , "remove" , ":" , cascade_clause , newline ;
cascade_clause  = "cascade" , "(" , ident , "via" , ident , ")" ;
derived_decl    = "derived" , ident , ":" , type , "=" , ( expr , newline | block ) ;
lens_decl       = "lens" , ident , ":" , type , "=" , expr , newline ;

effect_block    = "effect" , [ "on" , ident_list ] , [ "when" , expr ] , ":" , block ;
transaction_block = "transaction" , ":" , block ;
on_handler      = "on" , hook , [ "(" , hook_args , ")" ] , [ "when" , expr ] ,
                  ( ":" , block | "=" , expr , newline ) ;
hook            = "click" | "key" | "frame" | "drag" | "init" | "mount"
                | "update" | "unmount" | "error" | "recv" | ident ;

view_facet      = "view" , ":" , INDENT , { node } , DEDENT ;
node            = element , { "." , class } , [ "[" , prop_list , "]" ] ,
                  ( string_lit [ on_binding ]
                  | "on" , ":" , hook , "=" , expr
                  | ":" , INDENT , { node_property | node | use_clause } , DEDENT ) ;
node_property   = ident , ":" , expr , newline
                | "on" , hook , [ "(" , hook_args , ")" ] , ":" , block
                | "bind" , ":" , "&mut" , expr , newline
                | "label" , "=" , string_lit
                | "kind" , "=" , ident ;
use_clause      = "use" , upper_ident , [ "(" , arg_list , ")" ] , newline ;
on_binding      = "on" , ":" , hook , "=" , expr ;

view_decl       = "view" , upper_ident , "(" , param_list , ")" , ":" , INDENT ,
                  { node } , DEDENT ;

behavior_decl   = "behavior" , upper_ident , [ generic_params ] ,
                  "(" , param_list , ")" , [ "uses" , cap_block ] , ":" , INDENT ,
                  { logic_facet } , DEDENT ;
mixin_decl      = "mixin" , upper_ident , [ "(" , param_list , ")" ] ,
                  [ "(" , upper_ident , ")" ] , ":" , INDENT ,
                  { style_rule } , DEDENT ;
```

## A.4 Style

```ebnf
style_facet     = "style" , [ "using" , upper_ident ] , ":" , INDENT ,
                  { style_rule | env_block } , DEDENT ;
env_block       = "@env" , "(" , env_cond , { "," , env_cond } , ")" , ":" , INDENT ,
                  { style_rule } , DEDENT ;
env_cond        = ident , [ ":" , value ] | ident , cmp_op , value ;
style_rule      = selector , ":" , INDENT , { property | when_rule } , DEDENT ;
selector        = "." , class , { "." , class } | ident , { "." , class } ;
when_rule       = "when" , state_cond , ":" , INDENT , { property } , DEDENT ;
state_cond      = "." , class | ":" , pseudo_class ;
property        = ident , ":" , expr , newline ;
```

## A.5 Types

```ebnf
type            = type_atom , { type_suffix } ;
type_suffix     = "?" | "[" , expr , "]" | "[" , type , "]" | "^" , expr ;
type_atom       = ident , [ generic_args ]
                | "(" , type , { "," , type } , ")"
                | "[" , type , "]"                                  (* list *)
                | "[" , type , ":" , type , "]"                      (* map *)
                | "{" , type , "}"                                   (* singleton *)
                | "&" , [ "mut" ] , type
                | "fn" , "(" , [ type_list ] , ")" , [ "->" , type ] , [ "uses" , cap_block ]
                | unit_type ;
unit_type       = unit_atom , { ( "*" | "/" ) , unit_atom } ;
generic_args    = "<" , [ generic_arg , { "," , generic_arg } ] , ">" ;
generic_arg     = type | expr ;
cap_block       = "{" , [ cap_list ] , "}" ;
cap_list        = cap_name , { "," , cap_name } ;
cap_name        = upper_ident , [ "." , ident , "(" , [ attr_args ] , ")" ] ;
```

## A.6 Expressions

```ebnf
expr            = assignment ;
assignment      = ternary , [ assign_op , expr ] ;
assign_op       = "=" | "+=" | "-=" | "*=" | "/=" | "??=" ;
ternary         = coalesce , [ "if" , expr , "else" , ternary ] ;    (* see A.8 *)
coalesce        = or_expr , [ "??" , coalesce ] ;
or_expr         = and_expr , { "or" , and_expr } ;
and_expr        = cmp_expr , { "and" , cmp_expr } ;
cmp_expr        = range_expr , [ cmp_op , range_expr ] ;             (* non-chaining *)
cmp_op          = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
range_expr      = add_expr , [ ( ".." | "..=" ) , add_expr ] ;
add_expr        = mul_expr , { ( "+" | "-" ) , mul_expr } ;
mul_expr        = unary , { ( "*" | "/" | "%" ) , unary } ;
unary           = [ "-" | "not" ] , postfix ;
postfix         = primary , { "." , ident [ "(" , [ arg_list ] , ")" ]
                            | "(" , [ arg_list ] , ")"
                            | "[" , expr , "]"
                            | "?"
                            | "!" } ;
primary         = literal | ident | "(" , expr , ")"
                | list_lit | map_lit | struct_lit | call
                | "if" , expr , "then" , expr , "else" , expr
                | "if" , "let" , pattern , "=" , expr , ":" , block ,
                  [ "else" , ( block | if_expr ) ]
                | match_expr | block | closure | transaction_block
                | "start" , "(" , expr , ")" ;

list_lit        = "[" , [ expr , { "," , expr } ] , "]" ;
map_lit         = "[" , expr , ":" , expr , { "," , expr , ":" , expr } , "]" ;
struct_lit      = upper_ident , "(" , [ field_init , { "," , field_init } ] , ")" ;
field_init      = ident , ":" , expr ;
closure         = "|" , [ param_list , ] "|" , ( expr | block )
                | "||" , ( expr | block ) ;
match_expr      = "match" , expr , ":" , INDENT , { case_arm } , DEDENT ;
case_arm        = "case" , pattern , [ "when" , expr ] , ":" , ( block | expr , newline )
                | "default" , ":" , ( block | expr , newline ) ;
block           = INDENT , { stmt } , [ expr ] , DEDENT ;
stmt            = let_decl | expr , newline | "return" , [ expr ] , newline
                | "break" , [ ident ] , newline | "continue" , newline
                | loop_stmt | for_stmt | transaction_block ;
for_stmt        = "for" , ( pattern , "in" , expr , [ "key" , "=" , expr ]
                         | "await" , pattern , "in" , expr ) , ":" , block ;
loop_stmt       = ( "while" , [ "let" , pattern , "=" ] , expr
                  | "loop" ) , ":" , block ;
```

## A.7 Patterns

```ebnf
pattern         = alt_pattern ;
alt_pattern     = atom_pattern , { "|" , atom_pattern } ;
atom_pattern    = "_"
                | literal
                | ident , [ "@" , pattern ]                         (* binding with subpattern *)
                | upper_ident , [ "(" , [ pat_field , { "," , pat_field } ] , ")" ]
                | upper_ident , "." , upper_ident , [ "(" , [ pat_field , { "," , pat_field } ] , ")" ]
                | "(" , pattern , { "," , pattern } , ")"
                | "[" , pattern , { "," , pattern } , "]"
                | expr , ( ".." | "..=" ) , expr
                | expr , ":" , type                                 (* type-test, refines *)
                | ident , "{" , [ pat_field , { "," , pat_field } ] , [ ".." ] , "}" ;
pat_field       = ident , [ ":" , pattern ] | pattern ;
```

## A.8 Ambiguity resolutions (normative)

Three surface ambiguities are resolved by fixed rules rather than by precedence:

1. **`[...]` literals** are resolved by the expected type: vector for `vec2`/`vec3`/`vec4`, list for `[T]`, map for `[K: V]`; with no expected type, list (Chapter 10, §10.6).
2. **Postfix `!`** is a logical-not marker in *pattern* position (`throw!`), not an operator; in expression position `!` is not used at all (use `not`). Reserved for a future error-propagation variant and rejected today with a clear diagnostic.
3. **`if` in expression position** requires `then`/`else` on one line; `if` with `:` and a block is a statement form. Both are legal; the inline form is desugared to the block form.

### A.8.1 The expression precedence chain (amended at v22.0)

The operator hierarchy is a **chain**, and its members are one construct for the purposes of the leading-token law (A.11):

```text
precedence_chain = coalesce → or_expr → and_expr → cmp_expr → range_expr
                 → add_expr → mul_expr → unary → postfix
```

The reason this must be stated rather than assumed: `unary` carries an optional prefix (`[ "-" | "not" ]`), so every level above it inherits `-` and `not` as possible leading tokens. Six productions therefore share two leading pairs, and a parser does not choose between them by lookahead at all — it descends the chain by precedence. **Members of one declared chain are one construct; a leading pair shared across two chains, or between a chain member and a non-member, is `L-104`.**

This paragraph exists because the first conformance run found it missing (Appendix O.7). It is an amendment to the specification under rule I4 (§69.1): the analysis disagreed with the document's text, so the document was corrected rather than the tool.

## A.9 Layout algorithm

```text
At the start of each logical line, compare its indentation to the stack top:
  greater  → emit INDENT, push
  equal    → emit nothing
  less     → emit DEDENT until equal; a mismatch that never equals is an error (P-101)
At end of file, emit a DEDENT per remaining entry.

Continuation: a logical line continues when the previous physical line ends with
  an operator, a comma, "and", "or", "??", "=", "->", ":", "uses", an open
  delimiter ("(", "[", "<"), or a trailing "\".
A line beginning with "." continues the previous line (method chains).
Blank lines are ignored for layout purposes but preserved for the formatter.
Tabs in leading whitespace are an error (P-102).
```

---


## A.10 Edition 3 productions

The third edition adds four constructs and six annotations, and it parameterises two existing forms. The productions below extend the grammar above; where an alternative is added to an existing production, it is written as `name = name₀ | …` and the earlier alternatives are unchanged.

```ebnf
(* --- declarations added to A.2 -------------------------------------- *)
declaration     = declaration₀ | catalogue_decl | capability_decl ;
rel_decl        = rel_decl₀ , [ aggregate_clause ] ;

capability_decl = "@capability" , upper_ident , ":" , INDENT , { cap_item } , DEDENT ;
cap_item        = ( "scope" , ":" , string
                  | "grant_source" , ":" , grant_source
                  | "ops" , ":" , "[" , ident_list , "]"
                  | "attenuation" , ":" , "[" , ident_list , "]"
                  | "audit" , ":" , ident_list ) , newline ;
grant_source    = "OsGrant" , "(" , attr_args , ")"
                | "OperatorGrant" , "(" , attr_args , ")"
                | "ProxyOf" , "(" , cap_name , ")" ;        (* no ambient form *)

catalogue_decl  = [ "@locales" , ":" , "[" , locale_list , "]" , newline ]
                  , "catalogue" , upper_ident , ":" , INDENT , { message_decl } , DEDENT ;
message_decl    = ident , "(" , [ param_list ] , ")" , ":"
                  , ( "plural" | "one" ) , ":" , INDENT , { plural_arm } , DEDENT ;
plural_arm      = plural_cat , "->" , string , newline ;
plural_cat      = "zero" | "one" | "two" | "few" | "many" | "other" ;
locale_list     = locale , { "," , locale } ;

aggregate_clause= "aggregate" , ident , ":" , agg_fn
                  , [ "monotone" | "@nonmonotone" ]
                  , [ "support_index" , ":" , ( "on" | "off" ) ] , newline ;
agg_fn          = "min" | "max" | "union" | "count" | "sum" ;

(* --- types added to A.5 --------------------------------------------- *)
type_atom       = type_atom₀ | "streamed" , type ;
generic_arg     = type | expr | label ;
label           = upper_ident ;                    (* Public | Internal | Secret *)
                                                   (* Untrusted | Validated | Trusted *)

(* --- bindings added to A.2 / A.3 ------------------------------------ *)
state_decl      = state_decl₀ , [ "at" , tier ] , newline ;
tier            = "client" | "edge" | "origin" ;

(* --- statements ------------------------------------------------------ *)
stmt            = stmt₀ | attest_stmt ;
attest_stmt     = "attest" , "(" , expr , "," , "as" , ":" , label
                  , [ "," , "evidence" , ":" , expr ]
                  , [ "," , "audit" , ":" , expr ] , ")" , newline ;

(* --- validators ------------------------------------------------------ *)
validator_decl  = validator_decl₀ , [ cost_clause ] ;
cost_clause     = "cost" , ":" , ( "≤" | "<=" ) , cost_expr , newline ;
cost_expr       = cost_term , { ( "+" | "*" ) , cost_term } ;
cost_term       = integer | "len" , "(" , ident , ")" | "log2" , "(" , ident , ")" ;
```

Four lexical notes:

1. `attest`, `catalogue`, `plural`, `streamed`, `aggregate` and `at` are reserved keywords as of edition 3 (Appendix B.1). `monotone` and `support_index` are contextual: they are keywords only inside an `aggregate_clause`.
2. `zero`, `one`, `two`, `few`, `many`, `other` are contextual inside a `plural_arm`; outside a catalogue they are ordinary identifiers, so `let one = 1` still parses.
3. A label argument in `generic_args` is a *type-level* argument, not a value: `str<Untrusted>` parses as a generic application whose argument resolves in the label namespace. A `type` and a `label` cannot collide, because labels are a closed set in the prelude.
4. `streamed T` is a type constructor, not an annotation: it changes what the value carries (an `as_of` time) and what operations are legal on it (§57.1).

## A.11 Productions added in editions 4–12

Nine releases, and the grammar grows by less than the prose suggests: two type constructors, three expression or statement forms, three declaration blocks, and a rule about the grammar itself. The productions below extend those in A.2, A.5, A.6 and A.10; `…` denotes the earlier alternatives.

```ebnf
(* --- edition 4: the leading-token law, as a grammar-level condition ---- *)
(* Every production carries a leading_pair annotation. Within each of the *)
(* four context classes the mapping from leading_pair to production MUST  *)
(* be injective; the table is generated from this file and checked at     *)
(* grammar build time (L-104).                                            *)
leading_pair    = token , [ token ] ;

(* --- edition 5: size index, cost expressions, limits ------------------- *)
type_expr       = type_expr₀ , [ size_index ] ;
size_index      = "<" , int , [ "," , "max" , ":" , int ] , ">" ;
                (* on a table: "<" , type , "by" , ident , "," , "max" , ":" , int , ">" *)
cost_expr       = "O" , "(" , poly , ")" ;
poly            = term , { ("+" | "-") , term } ;
term            = coef , [ "*" ] , size_ref ;
size_ref        = "size" , "(" , ident , ")" | int ;
annotation      = annotation₀ | budget_attr ;
budget_attr     = "@budget" , "(" , "size" , ":" , ident , ")" ;
limits_block    = "limits" , ":" , INDENT , { limits_item } , DEDENT ;
limits_item     = ( "default" | ident ) , ":" , int , newline ;

(* --- edition 6: canonical version in the manifest ---------------------- *)
manifest_item   = manifest_item₀ | "canon_version" , ":" , int , newline ;
                (* the canonical-form function is normative prose — rules *)
                (* K1-K6 in §61.3 — not a production.                     *)

(* --- edition 7: pinned principals in data contracts -------------------- *)
type_expr       = … | "Pinned" , "<" , type_expr , ">" ;
annotation      = … | checkpoint_attr ;
checkpoint_attr = "@checkpoint_floor" , "(" , int , ")" ;

(* --- edition 8: descriptor authority ----------------------------------- *)
annotation      = … | authority_attr ;
authority_attr  = "@authority" , "(" , "root" , ":" , upper_ident
                , "," , "max_depth" , ":" , int
                , "," , "quorum" , ":" , int , "-of-" , int
                , "," , "revocable" , ":" , bool , ")" ;

(* --- edition 9: tier declassification and disclosure records ---------- *)
declassify_expr = "declassify" , [ "at" , "tier" , "(" , tier , ")" ]
                , expr , "," , "why" , ":" , string ;
tier            = "client" | "edge" | "origin" ;
saw_stmt        = "Saw" , "(" , "at" , ":" , tier
                , "," , "by" , ":" , expr
                , "," , "why" , ":" , string , ")" , newline ;

(* --- edition 10: staleness policy -------------------------------------- *)
product_item    = product_item₀ | staleness_block | on_stale_block ;
staleness_block = "staleness" , ":" , INDENT , { stale_item } , DEDENT ;
stale_item      = evidence_class , ":" , duration , newline ;
on_stale_block  = "on_stale" , ":" , INDENT , { stale_action_item } , DEDENT ;
stale_action_item = evidence_class , ":" , stale_action , newline ;
stale_action    = "refuse" | "read_only" | "degrade" , "(" , ident , ")" ;
evidence_class  = "identity" | "revocation" | "contract" ;
annotation      = … | "@pinned_until" , "(" , date , ")" ;

(* --- edition 11 adds no productions ------------------------------------ *)
(* `package`, evidence ledger and `Saw` records are vocabulary and        *)
(* manifest structure; the shipped unit is a noun, not a construct.       *)
(* --- edition 12 adds nothing at all (R11) ------------------------------ *)
```

The asymmetry between A.10 and A.11 is the release ledger's shape restated in grammar: edition 3 added four constructs in one release, and editions 4–12 add nine across nine. A decade of change that compiles into a shorter production list than a single earlier release is what L4 is supposed to produce.

---

## A.12 Edition 13–22 productions

**None.** The second decade adds no production, no type constructor, no statement form and no declaration block; Appendix A.11 remains the complete list of everything the language gained after edition 3. The only grammar-visible change in ten releases is a *restriction*: `on_stale.identity` loses one admissible value (R16), which is a smaller grammar than the one it replaces.

The absence is the point, and it is auditable: Appendix O.1's clause G1a has `adds_surface: none` in every one of the decade's ten records.

---

# Appendix B. Keyword and symbol reference

## B.1 Reserved keywords

| Category | Keywords |
| :--- | :--- |
| Modules | `module`, `import`, `from`, `export`, `as` |
| Bindings | `const`, `let`, `mut`, `state`, `store`, `derived`, `lens`, `effect` |
| Types | `type`, `struct`, `enum`, `trait`, `impl`, `for`, `where`, `open`, `self`, `Self` |
| Composition | `component`, `behavior`, `mixin`, `view`, `use`, `logic`, `style`, `tokens`, `using` |
| Distribution | `session`, `rel`, `query`, `sync`, `product`, `service`, `client`, `server`, `delivery` |
| Functions | `fn`, `async`, `await`, `start`, `return` |
| Effects | `uses`, `handle`, `with`, `deny`, `analyze` |
| Control flow | `if`, `then`, `else`, `match`, `case`, `default`, `when`, `for`, `in`, `while`, `loop`, `break`, `continue`, `key` |
| Operators (word) | `and`, `or`, `not` |
| Modules of truth | `true`, `false`, `None`, `Some`, `Ok`, `Err` (prelude, not reserved) |
| Product | `entry`, `platforms`, `offline`, `integrity`, `loading`, `updates`, `placement` |
| Testing | `test`, `property`, `expect`, `expect_validation_error` (the last two from `std/test`) |
| Migration | `migrate`, `from`, `to` |
| Third edition (Part XI) | `catalogue`, `plural`, `attest`, `streamed`, `aggregate`, `at` |
| Third edition, contextual | `monotone`, `support_index` (inside `aggregate`); `zero`, `one`, `two`, `few`, `many`, `other` (inside a `plural` arm) |
| Editions 4–12 (Part XII) | **none.** No reserved word is added in ten editions: `Pinned`, `Size`, `package` and the staleness blocks introduce type constructors, vocabulary and declaration keys, not keywords. The leading-token law (§61.1) is what keeps this possible — a construct that needs a new keyword to be distinguishable is a construct that has not been named properly |

## B.2 Symbols

| Symbol | Meaning | Chapter |
| :--- | :--- | :--- |
| `:` | block opener; type ascription; property separator | 5, 7 |
| `=` | binding, assignment, default value | 7 |
| `->` | return type; message direction in sessions | 9, 38 |
| `&`, `&mut` | shared / exclusive borrow; two-way binding | 15 |
| `?` | error propagation | 8 |
| `??` | optional coalescing | 8 |
| `@` | attribute marker | C |
| `$` | design token reference (`$color.accent`) | 34 |
| `#` | comment | 5 |
| `###` | documentation comment | 9 |
| `\|x\|` | closure parameters | 8 |
| `\|` | pattern alternative; bitwise-or is `bor` | 8 |
| `..`, `..=` | exclusive / inclusive range | 8 |
| `^` | power (numeric), exponent (units) | 8, 12 |
| `:_:`, `:-` | relation rule separator | 39 |
| `Linear<T>`, `Secret<T>` | discipline/label wrappers | 16, 17 |
| `<...>` | generic arguments; label arguments in edition 3 (`str<Untrusted>`) | 9, 55 |
| `≤`, `<=` | cost budget bound in a validator declaration | 56 |
| `FSI` … `PDI` | bidi isolate controls: emitted by the compiler, never written by hand | 58 |

---

# Appendix C. Attribute reference

## C.1 The attribute table

Attributes are a closed set. Each has a defined effect on the type system, the runtime, or the artifact.

| Attribute | Applies to | Parameters | Effect |
| :--- | :--- | :--- | :--- |
| `@sync` | `store`, `state` | `room`, `consistency`, `mode`, `register`, `arbiter`, `compaction` | replication (Ch. 36) |
| `@history` | `store` | `limit`, `overflow` | operation log (Ch. 27) |
| `@durable` | `store` | `scope`, `encryption`, `quota` | persistence (Ch. 35) |
| `@quota` | `store`, `state` | `size`, `overflow` | bounded size (Ch. 35) |
| `@derive` | `struct`, `enum` | trait list | derived impls (Ch. 13) |
| `@derive_default` | module manifest | trait list | project-wide derivation policy (Ch. 13) |
| `@copy` | `struct` | — | permit implicit copy (Ch. 16) |
| `@eq_approx` | `struct` field / `struct` | `tol` | approximate equality for floats (Ch. 13) |
| `@linear` | `struct` | — | mark as a resource (Ch. 16) |
| `@state` | `struct` | `Next`, … | typestate transitions (Ch. 16) |
| `@preserve_unknown` | `struct`, `store` | `limit` | carry unknown fields (Ch. 37); the paired policy is `@drop_unknown`, listed below |
| `@alias` | `struct` field | old name | compatibility alias (Ch. 37) |
| `@boundary_checked` | refinement | — | receiver validates; makes refinement addition compatible (Ch. 37) |
| `@gpu` | `fn` | `workgroup`, `precision`, `deterministic` | GPU placement (Ch. 41) |
| `@wasm` | `fn` | `simd`, `threads` | WASM placement (Ch. 51) |
| `@npu` | `fn` | `prefer`, `max_latency`, `model` | inference placement (Ch. 43) |
| `@cpu` | `fn` | — | opt out of acceleration (Ch. 41) |
| `@required` | placement attrs | — | mandatory target (Ch. 41) |
| `@fallback` | `fn` | function | fallback implementation (Ch. 41) |
| `@diff` | `fn` | `smooth`, `max_tape` | differentiability (Ch. 42) |
| `@zk` | `fn` | `backend` | circuit generation (Ch. 40) |
| `@memo` | `fn` | `bounded` | memoization (Ch. 24) |
| `@render` | graphics node | `prefer` | backend preference (Ch. 32) |
| `@ordered` | collection | — | deterministic iteration (Ch. 11) |
| `@env` | style block | condition list | environment condition (Ch. 34) |
| `@focus_order` | view node | — | explicit focus order (Ch. 32) |
| `@consequential` | `enum` variant / `fn` | — | requires confirmation (Ch. 43) |
| `@trusted_js` | `fn` | justification | interop boundary (Ch. 51) |
| `@wasm_import` | `fn` | `module`, `abi` | foreign module import (Ch. 51) |
| `@shared` | data declaration | — | permit shared-memory crossing (Ch. 50) |
| `@unchecked_arith` | `fn` | — | wrapping/saturating arithmetic (Ch. 11) |
| `@max_rows` | `rel` | n, overflow | relation size bound (Ch. 39) |
| `@server`, `@client`, `@edge` | `fn`, `component`, `service` | — | explicit placement (Ch. 41) |
| `@drop_unknown` | `struct`, `store` | — | the opposite policy: unknown fields are dropped rather than carried; only permitted where the contract declares __drop, so a schema that adds a field cannot arrive silently (Ch. 37, Ch. 39) |
| `@require_integrity` | `store` | — | referential checks (Ch. 18) |
| `@autonomous` | `fn` | — | permits applying consequential intents without confirmation (Ch. 43) |
| `@verify(strict)` | module, `fn`, `impl` | — | every obligation in scope must be discharged; validators are errors (`T-509`) (Ch. 56) |
| `@verify(exempt)` | `fn` | justification | opaque call permitted in a strict scope, must be listed in the manifest (`X-442`) (Ch. 59) |
| `@pure` | `fn`, `derived` | — | no effects, no ambient state; the checkable form of Ch. 27's requirement |
| `@deterministic` | `fn`, `derived` | — | same inputs and recorded effects give the same result (Ch. 27) |
| `@tier(client)`, `@tier(edge)`, `@tier(origin)` | `derived`, `state` | tier | force or declare placement; unsound placement is `X-311` (Ch. 57) |
| `@fresh(within: duration)` | `derived`, streamed reads | window | checked against the tier's declared propagation bound (`X-318`) (Ch. 59) |
| `@capability` | descriptor module only | `scope`, `grant_source`, `ops`, `attenuation`, `audit` | introduces a capability nominal (Ch. 55) |
| `@nonmonotone` | `aggregate` | — | full recompute with a declared budget (Ch. 57) |
| `@locales` | `catalogue` | locale list | declares the locale set that completeness is checked against (Ch. 59) |
| `@plural_rule(fn)` | `catalogue` | function | explicit plural-selection override, trusted and audited (Ch. 58) |
| `@keep` | `catalogue` entry | — | silences the unused-key diagnostic (Ch. 58) |
| `@additive` | declaration | — | issued by the compiler, never written: marks a removal or change as additive-compatible (Ch. 57) |

---

## C.2 Attributes and declaration keys added in editions 4–12

Six annotations and four declaration keys, all of them closed-set members under the append-only rule.

| Attribute | Applies to | Parameters | Effect | Release |
| :--- | :--- | :--- | :--- | :--- |
| `@budget(size: field)` | `fn` (validators) | the size-carrying parameter | the static cost bound is computed from the declared size rather than being a constant; the fuel counter may be lower, never higher (S11) | v5.0 |
| `@checkpoint_floor(n)` | `struct`, `type`, `store` | checkpoint index | the key-event log is promised never to be truncated below `n`; a store that cannot honour it refuses the write (`X-820`) | v7.0 |
| `@authority(root, max_depth, quorum, revocable)` | `@capability` descriptor | root nominal, depth ≤ 3, m-of-n, flag | pins the descriptor chain's origin, bounds its depth, requires a quorum for root rotation (S14) | v8.0 |
| `@edge_disclosure { labels, tiers, review }` | product manifest | label list, tier list, review date | the product-level permission for a declassification outside the origin (`C-510`) | v9.0 |
| `@pinned_until(date)` | field or value | date | an individual value's pin expires on this date, independent of its class bound (S15) | v10.0 |
| `@evidence(class)` | emitted only | `proven`, `validated`, `assumed` | written by the compiler into the package's evidence ledger; never written by hand (S16, `X-840`) | v11.0 |

And the declaration keys, which are product or manifest syntax rather than attributes:

| Key | Where | Values | Effect | Release |
| :--- | :--- | :--- | :--- | :--- |
| `limits:` | product | `default`, per-type maxima | supplies the size index for boundary types that do not declare one | v5.0 |
| `canon_version:` | manifest | integer | the canonical form the fingerprints were computed under; comparisons across versions are refused (`C-501`) | v6.0 |
| `staleness:` | product | `identity`, `revocation`, `contract` → duration | the declared age bound per evidence class; default `0` (S15) | v10.0 |
| `on_stale:` | product | per class → `refuse` / `read_only` / `degrade(feature)` | what happens when evidence is too old; `degrade` targets are cycle-checked (`X-830`) | v10.0 |

## C.3 Policy keys added in editions 13–22

The second decade adds no attribute. What it adds is *policy*: declarations of a deployment's stance, marked `policy:` and admissible only under gate clause G1b, which requires that a key change what a build claims rather than what a program means.

| Key | Where | Values | Effect | Release |
| :--- | :--- | :--- | :--- | :--- |
| `gate:` | manifest | a gate record (O.1's five fields) | makes the release auditable; a package without one is refused (`P-119`) | v13.0 |
| `incompat_budget:` | product | percentage | the false-incompatible rate a release may carry, **measured** over the corpus (`C-504`); inapplicable below twenty pairs (`C-506`) | v14.0 |
| `contract_corpus:` | product | `own`, `std/contracts/corpus`, both | the population the rate is measured against | v14.0 |
| `retain:` | product | per class → duration | the writer's retention commitment for checkpoint proofs and revocation lists; a window shorter than a declared floor fails the build (`X-823`) | v15.0 |
| `offline_max:` | product | duration | the longest a client may run without reaching a revocation point; with `staleness.revocation` it computes the window that bounds every descriptor's `expires` (`X-815`) | v17.0 |
| `reverify:` | product | `none` (default), `boundary` | enables boundary re-verification; results keyed by canonical surface (`X-842`, `X-843`) | v19.0 |
| *(removed)* `on_stale.identity: degrade` | — | — | **withdrawn** (`T-641`): the identity class permits `refuse` and `read_only` only (R16) | v18.0 |

---

# Appendix D. Capability reference

## D.1 The closed set

| Capability | Operations (representative) | Targets | Denial error |
| :--- | :--- | :--- | :--- |
| `Clock` | `now()`, `monotonic()`, `sleep(d)`, `after(d)`, `timer(interval)` | all | `CapabilityDenied` |
| `Random` | `bytes(n)`, `range(lo, hi)`, `pick(list)`, `shuffle(list)`, `seeded(seed)` | all | `CapabilityDenied` |
| `Net` | `get`, `post`, `subscribe`, `send`, `open(session)`, `scoped(hosts)`, `deny`, `mock`, `record`, `replay`, `rate(n/s)` | client, edge, server | `CapabilityDenied` / `NetError.Offline` |
| `Storage` | `read`, `write`, `delete`, `list`, `transaction`, `durable`, `ephemeral(quota)`, `scoped(path)` | client, server | `StorageError.*` |
| `Clipboard` | `read()`, `write(text)`, `write(html)` | client | `CapabilityDenied` |
| `Camera` | `stream(constraints)`, `photo()`, `deny()` | client | `CapabilityDenied` |
| `Microphone` | `stream()`, `level()`, `deny()` | client | `CapabilityDenied` |
| `SpatialSensor` | `pose()`, `depth()`, `planes()`, `mesh()` | client (XR) | `CapabilityUnavailable` |
| `Haptics` | `pulse(pattern)`, `deny()` | client | `CapabilityDenied` |
| `Gpu` | `adapter()`, `buffer(bytes)`, `dispatch(fn)`, `required(limits)` | client, server | `CapabilityUnavailable` |
| `Npu` | `local(model)`, `remote(provider, max_classification)`, `stub(out)`, `deny()` | client, edge, server | `InferenceError.Unavailable` |
| `Identity` | `new_key()`, `sign`, `verify`, `session(principal)`, `uid.new<T>()`, `delegate` | client, server, production | `CapabilityDenied` |
| `Audit` | `append(record)`, `query`, `verify_chain()` | server, production | `CapabilityDenied` |
| `Files` | `read`, `write`, `list`, `watch`, `scoped(dir)` | desktop, server | `IoError.*` |
| `Process` | `spawn`, `exec`, `env`, `scoped(user)` | server, desktop | `CapabilityDenied` |
| `Deploy` | `publish(artifact)`, `rollout(policy)`, `rollback(seq)`, `gate(feature)` | production only | `CapabilityDenied` |

Handlers, uniformly available: `deny()`, `mock(...)`, `record(...)`, `replay(...)`, `rate(...)`, `trace(...)`, `ephemeral(...)`, `scoped(...)`, and a narrowed implementation via `attenuate(...)` / `delegate(to: did)`. Monotonic narrowing is enforced (Ch. 20, §20.2).

---

## D.2 Descriptor-defined capabilities (edition 3)

The table above is the *closed* set: every capability the language itself provides. Edition 3 adds a controlled way for a platform to introduce a resource class the language did not anticipate, without re-creating ambient authority. The mechanism is a signed descriptor:

```bs
@capability Hsio
    scope: host "vendor.example.com/hsio-v2"
    grant_source: OsGrant(entitlement: "com.vendor.hsio")
    ops: [open, configure, close]
    attenuation: [rate, ttl, recipient]
    audit: grant, deny, revoke
```

| Rule | Requirement | Enforced by |
| :--- | :--- | :--- |
| Who may declare | only a descriptor module distributed with the toolchain | `C-311` if an application declares a nominal |
| Where authority comes from | `OsGrant`, `OperatorGrant`, or `ProxyOf(existing)`, always explicit | `C-312` when absent; there is no ambient form |
| Narrowing | applications may attenuate and may declare facades | `C-313` on a widening `ProxyOf` chain |
| Trust | the descriptor digest must appear in the signed toolchain bundle | `C-314` at compile time, `X-441` at verification |
| Audit | `grant`, `deny`, `revoke` are recorded with the source | runtime, `Audit` capability |

A descriptor is the only place in the language where a new authority may be *named*, and it is deliberately the one place that requires a signature rather than a declaration. Everything an application can do with it — narrow, delegate, revoke, or wrap it in a facade — is already expressible with the handlers of Chapter 20.

---

# Appendix E. Units and dimensions

## E.1 Base dimensions

| Dimension | Canonical unit | Exponents |
| :--- | :--- | :--- |
| Length | `m` | L |
| Mass | `kg` | M |
| Time | `s` | T |
| Current | `A` | I |
| Temperature | `K` | Θ |
| Amount | `mol` | N |
| Luminosity | `cd` | J |
| Information | `byte` | B |
| Angle | `rad` | A |
| Currency | application-defined | C |

## E.2 Common units

| Quantity | Units | Factor to canonical |
| :--- | :--- | :--- |
| Length | `m` (canonical), `cm` 1/100, `mm` 1/1000, `km` 1000, `in` 127/5000, `ft` 381/1250, `yd` 1143/1250, `mi` 201168/125 | exact rationals |
| Mass | `kg`, `g` 1/1000, `mg` 1e-6, `t` 1000, `lb` 45359237/1e8, `oz` 45359237/1.6e9 | exact |
| Time | `s`, `ms` 1/1000, `µs` 1e-6, `ns` 1e-9, `min` 60, `h` 3600, `d` 86400 | exact |
| Angle | `rad`, `deg` π/180, `turn` 2π, `grad` π/200 | exact × π |
| Frequency | `hz` = 1/s, `khz`, `mhz`, `ghz` | |
| Derived | `m/s`, `m/s^2`, `m^2`, `m^3`, `kg*m/s^2` (N), `kg*m^2/s^2` (J), `kg/(m*s^2)` (Pa), `J/s` (W), `A*s` (C), `J/C` (V) | dimension algebra |
| Information | `byte`, `kb` 1000, `kib` 1024, `mb`, `mib`, `gb`, `gib` | exact |
| Currency | application-defined; `usd`, `eur`, … | no implicit cross-currency |
| Screen | `px` = 1/96 in, `rem` = 16 px (context), `vw` = 1vw, `vh`, `fr`, `%` | layout contexts only |

## E.3 Unit rules

- `+`, `-`, `%`, comparisons require the same dimension.
- `*`, `/` compose dimensions; `^n` scales exponents by `n` (rational).
- `sqrt` halves exponents; permitted even when non-integral.
- Transcendental functions require angle or dimensionless input.
- Implicit conversion only for exact factors within one dimension.
- Currency has **no** implicit conversion; conversion requires an explicit rate with a timestamp.
- Erased at runtime; the dimension lives in the type (Ch. 12, §12.7).

---

# Appendix F. Diagnostic catalog

Every diagnostic has a stable identifier of the form *family-letter*, hyphen, three digits. The letter names the class of rule, never the subsystem that happens to implement it, because implementations reorganise and identifiers must not. An identifier is retired, never reused; a renumbered rule keeps its identifier.

This catalog lists every identifier the book names. An implementation's full catalog is larger — the conformance suite (§53.6) is the normative surface, and Appendix F is its index.

| Family | Class of rule | Example |
| :--- | :--- | :--- |
| `P` | lexical structure and layout | indentation does not match a block |
| `N` | names, modules, visibility | ambiguous import |
| `T` | types, refinements, proofs | unit mismatch |
| `O` | ownership, borrowing, linearity | use after move |
| `L` | lenses and binding stability | lens cost class changed |
| `E` | effects and authority | missing capability in `uses` |
| `C` | capability descriptors (edition 3) | nominal declared outside a descriptor |
| `F` | information flow: confidentiality and integrity | secret to a public sink |
| `I` | identity and key history (edition 3) | key-event chain too long |
| `R` | reactivity and relations | cycle among `derived` values |
| `S` | sessions and protocols | protocol outside the checked fragment |
| `V` | view construction and keying | missing `key=` |
| `A` | accessibility | missing accessible name |
| `G` | catalogues, locales, collation (edition 3) | plural category missing |
| `X` | placement, manifest, artifact verification | server-only capability reachable from a client |
| `K` | cost and performance budgets | artifact over its size budget |

## F.1 Lexical, names, types, ownership

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `P-101` | indentation does not match any enclosing block | error | 5 |
| `P-102` | tab in indentation | error | 5 |
| `P-103` | declaration is not allowed in a `view:` facet | error | 31 |
| `N-201` | `import` shadows a local declaration | error | 6 |
| `N-202` | ambiguous name from two imports; alias one | error | 6 |
| `T-214` | unit mismatch in operator | error | 12 |
| `T-241` | refinement not proved and no validator possible (non-boundary) | error | 14 |
| `T-260` | non-exhaustive match; unmatched: `Shape.Cylinder(_, _)` | error | 8 |
| `T-262` | `default:` on a closed enum absorbs future variants | warning | 8 |
| `T-271` | `i64` → `f64` loses precision; convert explicitly | error | 11 |
| `T-471` | relational refinement uses an atom outside the difference-logic fragment | error | 56 |
| `T-472` | relational refinement cannot be satisfied; witness cycle reported | error | 56 |
| `T-509` | `@verify(strict)` scope: obligation would become a validator | error | 56 |
| `O-301` | linear value not consumed on this path | error | 16 |
| `O-311` | cannot derive `Eq` for a type containing `f32`; use `@eq_approx` | error | 13 |
| `O-312` | cannot derive `Debug` for a type containing `Secret<T>` | error | 17 |
| `O-320` | two overlapping mutable paths into the same table | error | 15 |
| `L-104` | lens cost class changed (O(1) → O(n)) | warning | 15 |
| `L-211` | binding to an unstable lens | error | 15 |

## F.2 Authority, capabilities, and flow

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `E-401` | missing capability `Net` in `uses` row | error | 19 |
| `E-402` | handler widens authority: child requests more than parent grants | error | 20 |
| `E-403` | capability revoked at use site | runtime | 20 |
| `E-404` | validator performs an effect; a boundary check must be pure | error | 56 |
| `C-311` | capability nominal declared outside a descriptor module | error | 55 |
| `C-312` | capability descriptor has no `grant_source` | error | 55 |
| `C-313` | `ProxyOf` chain widens its source capability | error | 55 |
| `C-314` | descriptor digest is not in the signed toolchain bundle | error | 55 |
| `F-501` | `Secret<T>` flows into a public sink (`log`) | error | 17 |
| `F-502` | declassification requires `Audit` | error | 17 |
| `F-503` | joined value loses integrity: `Validated` and `Untrusted` reach a `Validated` sink | error | 55 |
| `F-504` | wrong direction: `declassify` lowers confidentiality, `attest` raises integrity | error | 55 |
| `F-505` | integrity promotion by an unregistered sanitizer | error | 55 |
| `I-207` | key-event chain exceeds `max_events`; resolution refused | error | 55 |

## F.3 Reactivity, relations, sessions

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `R-601` | cycle among `derived` values | error | 24 |
| `R-602` | `derived` body performs an effect | error | 24 |
| `R-603` | high-frequency store writes in a frame handler | warning | 50 |
| `R-604` | recursive non-monotone aggregate requested with incremental maintenance | error | 57 |
| `R-605` | aggregate exceeded its declared budget; fell back to full recompute | warning | 57 |
| `S-604` | session outside `regular-tree-v1` in a `strict` product | error | 57 |
| `S-701` | message sent to a role the protocol does not address | error | 38 |
| `S-702` | protocol outside the deadlock-free fragment | warning | 38 |

## F.4 View, accessibility, catalogues

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `V-301` | `key=` required: loop body contains stateful content | error | 32 |
| `A-101` | interactive element lacks an accessible name | error | 32 |
| `A-102` | input lacks an associated label | error | 32 |
| `A-103` | image lacks `alt`; decorative images need `alt: ""` explicitly | error | 32 |
| `A-104` | heading levels skipped within a section | error | 32 |
| `A-105` | interactive element nested inside another interactive element | error | 32 |
| `A-106` | form field set lacks `fieldset`/`legend` or an explicit group label | error | 32 |
| `A-107` | focus order deviates from document order without `@focus_order` | warning | 32 |
| `A-108` | `dialog` does not declare modality and focus restoration | error | 32 |
| `A-109` | surface content not exposed to the accessibility tree | error | 33 |
| `A-110` | contrast below declared target (7.1:1 of 4.5:1 required) | error | 34 |
| `A-111` | `markup` from an untrusted source without sanitization | error | 32 |
| `A-112` | no keyboard path to an interactive surface | error | 33 |
| `A-201` | region lacks a landmark role | warning | 32 |
| `A-202` | text smaller than the declared minimum scale | warning | 34 |
| `A-203` | motion rule lacks a reduced-motion variant | warning | 34 |
| `A-204` | control state conveyed only by colour | error | 34 |
| `A-205` | animation longer than the declared budget without a reduced-motion path | warning | 34 |
| `G-210` | catalogue is missing a plural category the locale requires | error | 58 |
| `G-211` | catalogue placeholder type does not match the declaration | error | 58 |
| `G-212` | plural category is unreachable in every declared locale | warning | 58 |
| `G-213` | `str` ordering without an explicit `Collation` | error | 58 |

## F.5 Placement, artifacts, cost

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `X-311` | `@tier` placement is unsound: an input is unavailable or secret-labelled | error | 57 |
| `X-318` | `@fresh(within:)` stronger than the tier's declared propagation bound | error | 57 |
| `X-441` | capability descriptor not in the signed toolchain bundle | verify | 55 |
| `X-442` | verification exemption present in code but absent from the manifest | verify | 56 |
| `X-801` | definition needs server-only capability `Storage(durable)` but is client-reachable | error | 41 |
| `X-802` | `offline: full` with a `strong`-consistency store | error | 46 |
| `X-803` | manifest permission set grew relative to the previous release | review | 46 |
| `X-804` | taint: server-only data reachable from a client output path | error | 46 |
| `X-805` | no compatible artifact for the client's contract fingerprint; compat shell served | runtime | 57 |
| `X-806` | client sequence below `downgrade_floor`; activation refused | runtime | 57 |
| `K-301` | high-frequency store writes in a frame handler | warning | 50 |
| `K-401` | initial client artifact exceeds the declared budget | warning | 50 |
| `K-402` | derivation degraded from `incremental` to `full` | warning | 24 |
| `K-503` | validator exceeded its declared cost budget; returns `BudgetExceeded` | runtime | 56 |

## F.6 What edition 3 adds

The third-edition proposals in Part XI introduce the `C`, `G` and `I` families and extend `T`, `F`, `R`, `S`, `X` and `K`:

| Proposal | New identifiers |
| :--- | :--- |
| P1 tier-pinned epochs | `X-311`, `X-318` |
| P2 contract fingerprints | `X-805`, `X-806` |
| P3 difference-logic relations | `T-471`, `T-472` |
| P4 integrity axis | `F-503`, `F-504`, `F-505` |
| P5 capability descriptors | `C-311`, `C-312`, `C-313`, `C-314`, `X-441` |
| P6 key event logs | `I-207` |
| P8 monotone aggregates | `R-604`, `R-605` |
| P9 typed catalogues | `G-210`, `G-211`, `G-212`, `G-213` |
| P10 `@verify` and the trust ledger | `T-509`, `X-442` |
| P11 protocol fragments | `S-604` |
| P12 enforced validator cost | `E-404`, `K-503` |

Two identifier changes were made while completing this catalog, because the same rule had been given two prefixes: `L-207` → `O-320` (overlapping mutable paths) and `L-301` → `O-301` (linear value not consumed). The ownership class is `O`; `L` is reserved for lenses.

---

## F.7 What editions 4–12 add

Twenty-five diagnostics in ten editions, all inside existing families (P, T, L, C, X, K) — no new family, which is the evidence that the append-only discipline held.

| Code | Message | Class | Release |
| :--- | :--- | :--- | :--- |
| `L-104` | leading token pair is ambiguous within a context class | grammar-build error | 4 |
| `L-105` | a declaration's discriminating token appears after a line break | formatter error | 4 |
| `T-617` | boundary type has no finite size | error | 5 |
| `T-618` | cost expression refers to a size not in scope | error | 5 |
| `K-504` | declared size is below the maximum observed in fixtures | warning | 5 |
| `C-501` | fingerprint comparison across `canon_version`s | error | 6 |
| `C-502` | canonical form recomputed by the receiver differs from the sender's digest | error (security) | 6 |
| `C-503` | store fingerprints not attributable to a `canon_version`; migration refused | error | 6, restated 12 |
| `X-820` | declared checkpoint floor cannot be honoured by this store | error | 7 |
| `X-821` | checkpoint floor outlives the store's history limit | error | 7 |
| `X-822` | a pin establishes a checkpoint later than the value's own issue date | warning | 7 |
| `X-810` | capability descriptor chain does not verify to a pinned root | error | 8 |
| `X-811` | capability descriptor expired | error | 8 |
| `X-812` | revocation point unreachable and the class bound is strict | error | 8 |
| `X-813` | root-rotation quorum transition is missing a signature | error | 8 |
| `C-510` | tier declassification without an `@edge_disclosure` policy | error | 9 |
| `C-511` | promotion across the trust axis without a registered sanitizer | error | 9 |
| `X-814` | `@edge_disclosure` names a label the edge's handlers cannot produce | error | 9 |
| `T-640` | a remote check cannot be attributed to an evidence class | error | 10 |
| `X-830` | an `on_stale.degrade` target depends on the stale class | error | 10 |
| `K-505` | declared staleness bound is longer than the observed refresh interval | warning | 10 |
| `X-840` | manifest claims an evidence class the ledger cannot support | error | 11 |
| `X-841` | a composition's evidence class computes lower than the manifest declares | error | 11 |
| `P-118` | package carries no evidence ledger; activation refused | runtime refusal | 11 |

---

## F.8 What editions 13–22 add

Sixteen diagnostics, no new family — the second decade's release conditions, its measurements and its governance refusals.

| Code | Message | Class | Release |
| :--- | :--- | :--- | :--- |
| `P-119` | package carries no gate record | error | 13 |
| `C-504` | false-incompatible rate exceeds the declared budget | error | 14 |
| `C-506` | contract corpus too small to yield a rate | error | 14 |
| `X-823` | retention window is shorter than a declared checkpoint floor | error | 15 |
| `X-824` | a pinned value is written by a package with no retention commitment | error | 15 |
| `C-505` | decoder can yield a partial value (conformance) | conformance failure | 16 |
| `X-815` | descriptor `expires` lies outside `revocation bound + offline_max` | error | 17 |
| `X-816` | activation cannot establish the revocation window from signed material | error | 17 |
| `K-506` | implied reissue interval is shorter than the observed one | warning | 17 |
| `T-641` | `on_stale.identity: degrade` is not an admissible value | error | 18 |
| `T-642` | a withholding refusal has no declared notice surface | error | 18 |
| `X-842` | composition re-verification cache miss; class joined conservatively | warning | 19 |
| `X-843` | re-verification cache key is not a canonical surface | error | 19 |
| `P-120` | manifest claims a guarantee whose covering test class is not in the profile | error | 20 |
| `X-850` | conformance profile incomplete for the claims made | error | 21 |
| `X-851` | oracle and implementation disagree; the specification is at fault (I4) | error | 21 |

---

# Appendix G. Edition delta: first edition → product → third

## G.1 Additions

| Area | Added in the product edition |
| :--- | :--- |
| Principle | spec §1.7 server-produced product model; invariant 13 (server-produced delivery), invariant 14 (execution follows responsibility) |
| Language | `product` declaration; `service` declaration (spec §2.6) |
| Standard library | `std/product`, `std/deploy` (§11) |
| Compiler | partition step into client/server/worker/edge (§13.1 step 8) |
| Runtime | split into client and server responsibilities (§13.2); artifact verification, manifest, symbol manifest |
| New chapters | §12 product production, packaging, and distribution (fourteen subsections); §12.6 build integrity and production security |
| Diagnostics | `X-###` placement/manifest class |
| Example | the case study gains the service, the product declaration, and the client snippet's partition notes |

## G.2 Modifications (same text, sharpened)

| Topic | First edition | Product edition |
| :--- | :--- | :--- |
| Web platform | "the web is a first-class platform" | plus: production output is built centrally, not per device |
| Unused code elimination | "removes unused code when safe" | plus: per-target reachability and partition-safety conditions |
| Offline | service-worker caching | plus: delivered package caching, and "must not silently apply an incompatible update to local data" |
| Hydration | selective | plus: explicitly distinguished from the production build |
| Secrets | not shipped to clients | plus: enforced by taint analysis and manifest checks |
| Signing | not mentioned | required (`integrity: signed`) |
| Version negotiation | structural data compatibility | plus: code + contract compatibility and a declared server compatibility window |

## G.3 Nothing removed in the second edition

No construct, rule, invariant, or claim from the first edition is withdrawn. The product edition is a superset in the strict sense: every first-edition program that is well-typed remains well-typed, and every first-edition guarantee remains in force. The single *behavioral* change is that a client no longer compiles source by default, which is a build-model change rather than a language change — and it is the change Chapter 2 argues was necessary.


## G.4 Second edition → third edition

Edition 3 is the delta proposed in Part XI and recorded in Appendix M. Its status is *accepted for edition 3*; the normative text now lives in this appendix set rather than in prose.

| Area | Change | Class | Normative text |
| :--- | :--- | :--- | :--- |
| Placement | tier lattice `client < edge < origin`; `state … at tier`; `@tier`; epoch vectors; `@fresh`; `streamed T` | A | §57.1, A.10, C |
| Manifest | `contract_fingerprint`, `downgrade_floor`, negotiation, compat shell | M | §57.2, G.4 |
| Refinements | relational atoms in `where`, restricted to difference logic; witness diagnostics | A | §56.1, A.2, F |
| Flow | integrity as a second axis; directional `declassify`/`attest`; validation-as-promotion | M | §55.3, A.5, A.10, C, F |
| Authority | capability descriptors; `OsGrant`/`OperatorGrant`/`ProxyOf`; verifier rule | A | §55.1, D.2, A.10, F |
| Identity | key event log with pre-rotation; `Pinned<Principal>`; checkpoints; `max_events` | M | §55.2, F |
| Relations | monotone aggregates with DRed support index; `@nonmonotone` fallback | A/M | §57.3, A.10, F |
| Protocols | fragment `regular-tree-v1`; per-session verdict; strict products refuse `unchecked` | A | §57.4, F |
| i18n | typed catalogues; CLDR completeness; `Collation` required for ordering; bidi isolates | M | Chapter 58, A.10, C, F |
| Verification | `@verify` (both modes); per-function trust ledger in the artifact | A | §56.3, C, F |
| Cost | validator cost algebra, static bound, fuel counter, `BudgetExceeded` | A/M | §56.4, A.10, F |
| Guarantees | S5′, S6′ (narrowed), S7′, S8′, S9′; new S11 (cost), S12 (verification attribution) | — | §59.3 |
| Invariants | unchanged; no invariant is weakened | — | §59.5 |

Two things are *not* in this delta, deliberately: specialization (`Q7`, deferred with its closing condition in §56.2) and arithmetic beyond difference logic (`R3`, refused in §56.1).

---

## G.5 Third edition → twelfth edition

Ten releases, one ladder. The full register is Appendix N.1; this is the delta at the granularity G.4 uses.

| Area | Change | Class | Releases | Normative text |
| :--- | :--- | :--- | :--- | :--- |
| Grammar | leading-token injectivity law; discriminating tokens printed on the declaration line | A | 4 | A.11, B.1 |
| Types | `Size` index; finite boundary types; `cost:` over declared sizes; `@budget(size)`; `limits:` | A + M | 5 | A.11, C.2, F.7 |
| Identity | canonical form K1–K6; `canon_version`; cross-version comparison refused (S13) | M | 6 | A.11, C.2, F.7 |
| Contracts | `Pinned<Principal>` mandatory in stored contracts; checkpoints, proofs, floors, truncation rules | M | 7 | A.11, C.2, F.7 |
| Authority | `@authority`; descriptor chains to pinned roots; depth bound; quorum rotation; revocation points (S14) | A + M | 8 | A.11, C.2, D.2, F.7 |
| Privacy | `declassify at tier`; `Saw(at:)`; `@edge_disclosure`; no laundering across the trust axis | A | 9 | A.11, C.2, F.7 |
| Freshness | `staleness:` and `on_stale:`; `@pinned_until`; attributed `Stale` refusals (S15) | A + M | 10 | A.11, C.2, F.7 |
| Delivery | `package` replaces `artifact` as the shipped unit; evidence ledger; composition joins downward (S16); invariant 15 | A + M | 11 | A.11, C.2, N.2, N.3 |
| Governance | moratorium (R11) with a written exit condition; `bs audit --to edition 12` | N | 12 | §63.3, §64.5 |
| Ledger | guarantees 12 → 16, refusals 4 → 11, open questions 18 → 24 | — | 3–12 | §63.4 |

Nothing is removed across these ten releases, which is the third time this appendix has been able to say that (G.3, G.4, now G.5). The two behaviours that change — a boundary type must be finitely sized, and aged evidence is refused — are *migrations* with tools, not withdrawals: every program that compiled at edition 3 compiles at edition 12 once the tool writes the maxima and the zero bounds into it.

---

## G.6 Twelfth edition → twenty-second edition

| Area | Change | Class | Releases | Normative text |
| :--- | :--- | :--- | :--- | :--- |
| Governance | the gate (G1a–G1e) replaces the plain moratorium; every release carries a record | A | 13 | §65.2, O.1 |
| Canonical identity | semantic canonicalisation refused; false-incompatible rate measured against a corpus | A | 14 | §66.1, C.3, F.8 |
| Contracts | retention of checkpoint proofs becomes the writer's recorded obligation | M | 15 | §66.2, C.3 |
| Boundaries | a bounded decode is atomic; no lenient or partial decode exists | A | 16 | §66.3 |
| Authority | revocation bounded by expiry, computed at activation | A | 17 | §67.1, C.3 |
| Freshness | identity staleness loses `degrade`; refusals carry a notice obligation | M | 18 | §67.2 |
| Evidence | compositions may be re-verified at their boundary; S16 qualified | A | 19 | §67.3 |
| Conformance | ten test classes with witnesses; the 18-class negative corpus; three profiles | A | 20 | §68, O.3, O.4 |
| Oracle | the reference interpreter specified as an oracle with limited authority; independence defined (I1–I4) | A | 21 | §69.1 |
| Gate | P13 (`@witness`) refused; the moratorium holds | N | 22 | §69.2, R17 |

Nothing is added to the surface across these ten releases — no construct, no annotation, no guarantee, no diagnostic family. Two guarantees are qualified (S13, S16), two strengthened (S14, S15), six questions are closed and three opened. This is the first delta in the appendix that adds nothing and can still be called a decade.

---

# Appendix H. Glossary

| Term | Meaning |
| :--- | :--- |
| **artifact** | a built output (client package, wasm module, server bundle, manifest) |
| **attenuation** | deriving a strictly weaker capability from a stronger one |
| **behavior** | reusable interaction logic attachable to a view node |
| **boundary** | a point where data crosses a trust or type domain; forces validation |
| **capability** | a value whose possession confers authority |
| **canonical form** | the single serialized representation of a value |
| **causal consistency** | ordering that preserves happens-before across replicas |
| **CRDT** | conflict-free replicated data type with a defined merge |
| **derived** | memoized pure value computed from other reactive values |
| **declassification** | audited, scoped, time-bounded release of labelled data |
| **dimension** | exponent vector over base dimensions |
| **effect row** | the set of capabilities a function requires |
| **elaboration** | the process of turning surface syntax into typed core |
| **fingerprint** | hash of a type's structural description |
| **facet** | one of `logic:`, `view:`, `style:` within a component |
| **glitch freedom** | no observer sees a mixture of pre- and post-commit state |
| **handler** | a value that supplies capabilities to a scope |
| **lens** | a compiler-tracked path to one value |
| **linear** | must be consumed exactly once |
| **manifest** | the signed description of a product artifact |
| **mixin** | parameterized presentation rules |
| **noninterference** | property that low-labelled outputs do not depend on high-labelled inputs |
| **placement** | which target (client/server/edge) a definition executes on |
| **presence** | ephemeral, rate-limited, non-durable shared state |
| **product** | the declared deliverable: client entry, services, delivery policy |
| **projection** | deriving a role's endpoint API from a global session type |
| **reduction** | a store's operation log for undo/replay |
| **refinement** | a base type plus a predicate |
| **relation** | a Datalog-style derived set over application data |
| **replay** | deterministic re-execution from recorded external inputs |
| **room** | a named replication domain |
| **service** | server-placed typed operations, not shipped to clients |
| **session type** | a protocol description checked for safety properties |
| **store** | structured, transactional, optionally durable/replicated data |
| **stratification** | the ordering condition making recursive rules well-defined |
| **structural description** | order-normalized summary of a type's shape |
| **typestate** | a value whose type changes as it progresses |
| **transaction** | the atomic unit of reactive state change |
| **uid** | a typed 128-bit cryptographically random identifier |
| **validator** | generated runtime check for a refinement at a boundary |

---

# Appendix I. Bibliography and further reading

## I.1 Type systems and verification

- Luis Damas, Robin Milner. *Principal type-schemes for functional programs.* POPL 1982. — Algorithm W and the basis for inference.
- Benjamin Pierce. *Types and Programming Languages.* MIT Press, 2002. — Reference for the core calculus underlying Chapter 10.
- Benjamin Pierce (ed.). *Advanced Topics in Types and Programming Languages.* MIT Press, 2004.
- Patrick Rondon, Ming Kawaguchi, Ranjit Jhala. *Liquid Types.* PLDI 2008. — The refinement-type architecture of Chapter 14.
- Ranjit Jhala, Niki Vazou. *Refinement Types: A Tutorial.* 2021.
- Andrew Kennedy. *Types for Units-of-Measure: Theory and Practice.* CEFP 2009; *Relational parametricity and units of measure.* POPL 1997. — The dimensional type discipline of Chapter 12.
- Robert Harper. *Practical Foundations for Programming Languages.* 2nd ed., CUP, 2016.
- Xavier Leroy. *Formal verification of a realistic compiler.* CACM 2009. — CompCert; the standard for compiler correctness arguments (Chapter 53).
- Luc Maranget. *Warnings for pattern matching.* JFP 2007. — Usefulness checking and witness reporting (Chapter 8).

## I.2 Ownership, effects, and linearity

- Nicholas Matsakis, Felix Klock. *The Rust Borrow Checker: Non-Lexical Lifetimes.* 2017–2021; and the *Polonius* formulation.
- Philip Wadler. *Linear Types Can Change the World!* 1990.
- Jean-Yves Girard. *Linear logic.* 1987.
- Daan Leijen. *Koka: Programming with Row-Polymorphic Effect Types.* 2014; *Type Directed Compilation of Row-Typed Algebraic Effects.* POPL 2017.
- Andrej Bauer, Matija Pretnar. *An Effect System for Algebraic Effects and Handlers.* 2015.
- Sam Lindley, Conor McBride, Craig McLaughlin. *Do be do be do.* (Frank.) 2017.
- John C. Reynolds. *Separation logic: a logic for shared mutable data structures.* LICS 2002.

## I.3 Information flow and security

- Dorothy Denning. *A lattice model of secure information flow.* CACM 1976.
- Andrew Myers. *JFlow/Jif: practical mostly-static information flow control.* POPL 1999.
- Andrei Sabelfeld, Andrew Myers. *Language-based information-flow security.* IEEE JSAC 2003.
- Dennis & Van Horn. *Programming semantics for multiprogrammed computations.* CACM 1966. — Capabilities.
- Mark Miller. *Robust Composition: Towards a Unified Approach to Access Control and Concurrency Control.* PhD thesis, 2006. — Object-capability model (Chapter 20).
- Torben P. Pedersen. *Non-Interactive and Information-Theoretic Secure Verifiable Secret Sharing.* CRYPTO 1991. — The commitment scheme used in the sealed-bid example (Chapter 16).
- Carl Ellison et al. *SPKI Certificate Theory.* RFC 2693, 1999; Ronald Rivest, Butler Lampson. *SDSI — A Simple Distributed Security Infrastructure.* 1996. — The delegation-certificate lineage named in Chapter 20.
- Birgisson et al. *Macaroons: Cookies with Contextual Caveats.* NDSS 2014. — Attenuation tokens.
- Biswas, Sorniotti et al. *Biscuit: offline attenuation.* 2023.
- NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA), August 2024; NIST IR 8547 (transition guidance, draft); NSA CNSA 2.0; EU NIS Cooperation Group PQC roadmap (June 2025); UK NCSC PQC migration timelines (March 2025). — Chapter 21's algorithm-agility rationale and the 2030/2035 deadlines.
- SLSA (Supply-chain Levels for Software Artifacts); in-toto attestations; Sigstore; The Update Framework (TUF). — Chapter 46.

## I.4 Distribution and data

- Marc Shapiro et al. *Conflict-free Replicated Data Types.* SSS 2011; *A comprehensive study of CRDTs.* INRIA RR-7687, 2011.
- Paulo Almeida, Carlos Baquero, Victor Fonte. *Delta State Replicated Data Types.* 2018.
- Martin Kleppmann, Alastair Beresford. *A Conflict-Free Replicated JSON Datatype.* 2017.
- Martin Kleppmann et al. *Local-first software: you own your data, in spite of the cloud.* Onward! 2019.
- Leslie Lamport. *Time, clocks, and the ordering of events in a distributed system.* CACM 1978.
- Kulkarni et al. *Logical Physical Clocks (HLC).* 2014.
- Leslie Lamport. *The Part-Time Parliament* (Paxos), 1998; Ongaro & Ousterhout, *Raft*, 2014.
- Pat Helland. *Immutability Changes Everything*; *Data on the Outside versus Data on the Inside.* CIDR 2005.
- Avro schema resolution and protobuf field-number evolution. — Practical baselines for Chapter 37.

## I.5 Protocols and queries

- Kohei Honda, Vasco Vasconcelos, Makoto Kubo. *Language primitives and type discipline for structured communication-based programming.* ESOP 1998.
- Nobuko Yoshida, Vasco Vasconcelos (eds.). *Session types* literature; Philip Wadler. *Propositions as Sessions.* ICFP 2012.
- Marco Carbone et al. *Multiparty Asynchronous Session Types.* POPL 2008. — Global protocols and projection (Chapter 38).
- Serge Abiteboul, Richard Hull, Victor Vianu. *Foundations of Databases.* 1995. — Datalog semantics and stratification.
- Frank McSherry et al. *Differential Dataflow.* CIDR 2013. — Incremental view maintenance (Chapter 39).

## I.6 Reactivity and UI

- Umut Acar. *Self-Adjusting Computation.* PhD thesis, CMU, 2005.
- Acar, Blelloch, Harper. *Adaptive functional programming.* POPL 2002.
- Adam Haile / *S.js*; Ryan Carniato / *Solid*; Rich Harris / *Svelte*; Evan You / *Vue reactivity* — engineering references for push-pull fine-grained reactivity (Chapter 23).
- Conal Elliott, Paul Hudak. *Functional Reactive Animation.* ICFP 1997.
- Elm architecture (Evan Czaplicki). *Asynchronous functional reactive programming for GUIs.* PLDI 2013.
- W3C. *Web Content Accessibility Guidelines 2.2*; *WAI-ARIA Authoring Practices*; *HTML Living Standard*; *CSS Grid*, *Container Queries*, *`:focus-visible`*. — Chapter 32's obligations.
- Adam Wiggins / Ink & Switch. *Local-first* essay series.

## I.7 Graphics, spatial, and heterogeneous compute

- Inigo Quilez. *Signed distance functions* and *smooth minimum* articles. — Chapter 33's SDF semantics.
- Akenine-Möller et al. *Real-Time Rendering.* 4th ed.
- W3C. *WebGPU Specification*; *WGSL Specification*; *WebXR Device API*; *WebNN (Candidate Recommendation, January 2026)*.
- WebGPU cross-browser availability in early 2026 and WebNN's flag-gated state (Chromium/Edge on Windows; positive Mozilla position; no Safari position) — implementation status assumed in Chapter 41.
- Baydin, Pearlmutter, Radul, Siskind. *Automatic Differentiation in Machine Learning: a Survey.* JMLR 2018. — Chapter 42.
- Griewank, Walther. *Evaluating Derivatives.* 2008. — Checkpointing, tape bounds, reverse-mode cost.

## I.8 AI in the application layer

- Willard & Louf. *Efficient Guided Generation for LLMs.* 2023. — Grammar-constrained decoding (Chapter 43).
- Geng et al. *Grammar-Constrained Decoding for Structured NLP Tasks.* 2023.
- OWASP. *Top 10 for LLM Applications* (prompt injection, insecure output handling). — Chapter 43, §43.7.
- Carlini et al. *Extracting Training Data from Large Language Models.* 2021. — Prompt/output label propagation rationale.

## I.9 Compilers, runtimes, and delivery

- Alfred Aho et al. *Compilers: Principles, Techniques, and Tools.* 2nd ed.
- Chris Lattner. *LLVM* architecture; *MLIR* — multi-level IRs (Chapter 44).
- Anders Hejlsberg et al. *The TypeScript compiler* — error-type recovery in practice.
- Salsa / rust-analyzer incremental computation model (Chapter 44, §44.6).
- WebAssembly Core Specification; WASI; *WebAssembly GC* proposal.
- The Update Framework (TUF) specification; Sigstore/Rekor transparency logs; reproducible-builds.org.
- NIST SP 800-218 (*Secure Software Development Framework*); SLSA v1.0.

## I.10 Prior unified languages (Chapter 1)

- Adam Chlipala. *Ur/Web: A Simple Model for Programming the Web.* POPL 2015; *Modular Development of Web Applications* (Ur/Web manual).
- Evan Czaplicki, Stephen Chong. *Asynchronous FRP for GUIs* (Elm). PLDI 2013.
- Paul Graunke et al. *Curl: a gentle slope language for the web.* 2007.
- Paul Chiusano / Unison: content-addressed code; *Unison documentation*.
- Dark (darklang) — deploy as a language primitive.
- Jonathan Edwards. *Subtext*; *Coherence* — on the readability of unified representations.

---

# Appendix J. Traceability: specification → book

This appendix exists so that a reader can verify coverage. Every numbered section of both published editions is listed against the chapters that document it in depth. Where the two editions differ, both are listed (E1 = web edition, E2 = product edition).

## J.1 First edition (web edition)

| Specification section | Documented in |
| :--- | :--- |
| Preface / thesis ("one coherent language") | Ch. 1 (§1.1–1.4), Ch. 3 |
| §1.1 One coherent programming model | Ch. 1, Ch. 3 (§3.2), Ch. 31 (§31.6) |
| §1.2 Readability before cleverness (5 rules) | Ch. 5 (layout, formatter), Ch. 7 (§7.1), Appendix A |
| §1.3 Correctness at the earliest useful point | Ch. 10 (§10.1), Ch. 14, Ch. 22, Ch. 53 (§53.1) |
| §1.4 The web is a first-class platform | Ch. 32, Ch. 45, Ch. 51 |
| spec §1.5 Progressive capability | Ch. 41 (§41.1, §41.7–41.8), Ch. 33 (§33.6) |
| spec §1.6 Explicit authority | Ch. 19, Ch. 20, Ch. 22 |
| §2.1 Modules and imports | Ch. 6 |
| §2.2 Declarations (12 forms) | Ch. 7 (full table), Ch. 9, Ch. 28–31 |
| §2.3 Attributes and event hooks | Ch. 7 (§7.10), Appendix C, Ch. 32 (§32.4) |
| §2.4 Inline and block forms | Ch. 9 (§9.4) |
| spec §2.5 Expressions and control flow | Ch. 8 |
| §3.1 Primitive and compound types | Ch. 11 |
| §3.2 Units of measure | Ch. 12, Appendix E |
| §3.3 Structs and enums | Ch. 13 |
| §3.4 Refinement types | Ch. 14 |
| §3.5 Ownership and mutable access; lenses | Ch. 15, Ch. 24 (§24.3) |
| §3.6 Identifiers and indexed tables | Ch. 18 |
| §3.7 Resource and linear types | Ch. 16 |
| §3.8 Information-flow types | Ch. 17 |
| §3.9 Errors and asynchronous work | Ch. 8 (§8.5), Ch. 26 |
| §4 Traits, behaviors, mixins, components (table) | Ch. 28–31 |
| §5.1–5.2 State categories; transactions | Ch. 7 (§7.3–7.7), Ch. 23 |
| §5.3 Lifecycle and cleanup | Ch. 25 |
| §5.4 History and replay | Ch. 27 |
| §6.1 Pure by default; standard capabilities | Ch. 19, Appendix D |
| §6.2 Capability handlers | Ch. 20 |
| §6.3 Identity and delegation | Ch. 21, Ch. 20 (§20.4) |
| §7.1 Local-first stores | Ch. 35 |
| §7.2 Replication and consistency; CRDTs | Ch. 36 |
| §7.3 Structural data compatibility | Ch. 37 |
| §7.4 Protocols as global sessions | Ch. 38 |
| §7.5 Declarative relations | Ch. 39, Ch. 24 (§24.2) |
| §7.6 Zero-knowledge computation | Ch. 40 |
| §8.1 Execution targets | Ch. 41 |
| §8.2 Differentiable programming | Ch. 42 |
| §8.3 Neural inference and structured AI | Ch. 43 |
| §9.1 Semantic web interface | Ch. 32 |
| §9.2 Two-dimensional graphics | Ch. 32 (§32.5), Ch. 33 |
| §9.3 Three-dimensional and spatial content | Ch. 33 |
| §9.4 Signed distance fields | Ch. 33 (§33.4) |
| §9.5 Local sub-views | Ch. 9 (§9.5) |
| §10.1 Design tokens | Ch. 34 (§34.1) |
| §10.2 Deterministic styling order | Ch. 34 (§34.2) |
| §10.3 Layout solvers | Ch. 34 (§34.4–34.5) |
| §11 Standard library areas | Ch. 48 |
| §11.1 Server rendering and streaming | Ch. 32 (§32.7) |
| §11.2 Routing and forms | Ch. 32 (§32.8) |
| §11.3 Workers and offline operation | Ch. 26 (§26.6), Ch. 35 |
| §12.1 Compiler responsibilities (8 steps) | Ch. 44 |
| §12.2 Runtime responsibilities | Ch. 45 |
| §12.3 Output targets | Ch. 45, Ch. 41 |
| §12.4 Diagnostics and tooling | Ch. 47, Appendix F |
| §13 Integrated example | Ch. 52 |
| §14 Permanent invariants (1–12) | Ch. 3 (one section per invariant) |

## J.2 Second edition (product edition)

The second edition contains the first edition's material with the additions below; where a section is *modified* rather than added, the modification is noted.

| Specification section | Status | Documented in |
| :--- | :--- | :--- |
| §1.4 (modified) production output built centrally | modified | Ch. 2 (§2.1), Ch. 46 |
| spec §1.7 The product is manufactured centrally | **added** | Ch. 4 (§4.1–4.4), Ch. 2 |
| §2.1 (modified) product declaration connects components and services | modified | Ch. 6, Ch. 4 |
| spec §2.6 Products and services | **added** | Ch. 4, Ch. 41 (§41.3) |
| §7.3 (clarified) compatibility at build and connection boundaries | modified | Ch. 37 (§37.7) |
| §11 (extended) `std/product`, `std/deploy` | **added** | Ch. 48 (§48.2–48.3) |
| §11.1 (modified) SSR distinguished from production build | modified | Ch. 32 (§32.7) |
| §11.3 (modified) delivered client package caching | modified | Ch. 35, Ch. 45 |
| §12 Product production, packaging, distribution | **added** | Ch. 46 (all), Ch. 4 |
| §12.1 The production-to-client flow | added | Ch. 4 (§4.2) |
| §12.2 What the server produces (6 artifact classes) | added | Ch. 4 (§4.3), Ch. 45 |
| §12.3 The client delivery model | added | Ch. 45 (§45.3, §45.6) |
| §12.4 Where execution happens | added | Ch. 41 (§41.3–41.4) |
| §12.5 Safe updates and product continuity | added | Ch. 37 (§37.7), Ch. 45 (§45.6), Ch. 46 (§46.5) |
| §12.6 Build integrity and production security | added | Ch. 46 (§46.1–46.4, §46.6) |
| §13.1 (extended) step 8 partition, step 9 sign/emit | modified | Ch. 44, Ch. 41 (§41.4) |
| §13.2 (split) client runtime / server runtime | modified | Ch. 45 (§45.1–45.4) |
| §13.3 (extended) desktop/mobile packages, workers/edge | modified | Ch. 45 (§45.3) |
| §13.4 Development and production tooling | added | Ch. 47 |
| §14 (extended) example gains service + product | modified | Ch. 52 (§52.2, §52.7) |
| §15 Invariants 13, 14 | **added** | Ch. 3 (§3.13–3.14), Ch. 46, Ch. 41 |

## J.3 Construct index

Every language construct that appears anywhere in either edition, and where its semantics are defined in this book.

| Construct | Defined in |
| :--- | :--- |
| `module`, `import`, `export` | Ch. 6 |
| `const`, `let`, `let mut` | Ch. 7 (§7.2) |
| `state`, `store`, `derived`, `lens`, `effect:`, `transaction:` | Ch. 7 (§7.3–7.7), Ch. 23–24 |
| `fn`, `async fn`, `start`, `await`, `?` | Ch. 9, Ch. 8 (§8.5), Ch. 26 |
| `type … where` (refinement) | Ch. 14 |
| `struct`, `enum`, field defaults, `open` | Ch. 13 |
| `trait`, `impl` | Ch. 28 |
| `behavior`, `use`, `logic:` | Ch. 29 |
| `mixin`, `when` rules, mixin extension | Ch. 30 |
| `component`, `logic:`/`view:`/`style:` | Ch. 31 |
| `view`, sub-view, `slot` | Ch. 9 (§9.5), Ch. 31 (§31.5) |
| `on` hooks: `click`, `key`, `frame`, `drag`, `recv`, lifecycle | Ch. 8 (§8.4), Ch. 25, Ch. 26, Ch. 38 |
| `@sync`, `@history`, `@gpu`, `@wasm`, `@npu`, `@diff`, `@zk` | Appendix C → Ch. 36, 27, 41, 42, 40 |
| `uses { … }` | Ch. 19 |
| `handle … with …` | Ch. 20 |
| `session`, `->`, `choice at`, `on recv` | Ch. 38 |
| `rel`, `:-`, `query` | Ch. 39 |
| `service`, `product`, `client:`/`server:`/`delivery:` | Ch. 4, Ch. 41 |
| `tokens`, `$token` references | Ch. 34 |
| `migrate … from n to m` | Ch. 35 (§35.3) |
| `test`, `property`, `expect` | Ch. 49 |
| `uid<T>`, `table<T by k>` | Ch. 18 |
| `Linear<T>`, `Secret<T>`, `Cap<T>`, `hash<T>` | Ch. 16, 17, 20, 13 |
| `Option`, `Result`, `?`, `match` exhaustiveness | Ch. 8, Ch. 11 (§11.4) |
| units in literals and types (`120m`, `m/s^2`, `px`, `fr`) | Ch. 12, Appendix E |
| layout syntax, inline/block equivalence, formatter | Ch. 5, Ch. 9 (§9.4) |
| `state … at client`, `@tier`, `@fresh`, `streamed T` | Ch. 57 (§57.1), Appendix A.10 |
| `@capability`, `OsGrant`, `OperatorGrant`, `ProxyOf` | Ch. 55 (§55.1), Appendix D.2 |
| `str<Untrusted>`, `Validated`, `Trusted`, `attest`, directional `declassify` | Ch. 55 (§55.3) |
| key event log, `Pinned<Principal>`, `did_at(seq)` | Ch. 55 (§55.2) |
| `aggregate … monotone`, `@nonmonotone`, `support_index` | Ch. 57 (§57.3) |
| `catalogue`, `plural`, `@locales`, `@plural_rule`, `Collation`, `fmt.*` | Ch. 58 |
| `@verify(strict)`, `@verify(exempt)`, trust ledger | Ch. 56 (§56.3) |
| `cost:` budget on a validator, cost algebra | Ch. 56 (§56.4) |
| relational `where` atoms (`a - b ≤ c`) | Ch. 56 (§56.1) |
| `Size` index (`str<n>`, `Bytes<n>`, `table<…, max: n>`), `cost: O(size(x))` | Ch. 61 (§61.2) |
| `Pinned<Principal>` in a stored contract, `@checkpoint_floor` | Ch. 62 (§62.1) |
| `declassify at tier(t)`, `Saw(at:)`, `@edge_disclosure` | Ch. 62 (§62.3) |
| `staleness:`, `on_stale:`, `@pinned_until`, `Stale` errors | Ch. 63 (§63.1) |
| evidence ledger, `package` (the shipped unit), composition join | Ch. 63 (§63.2) |
| `@budget(size)`, `@authority`, `canon_version` | Ch. 61–62, App. C.2 |
| `incompat_budget:`, `contract_corpus:`, `retain:`, `offline_max:`, `reverify:` | Ch. 66–67, App. C.3 |
| the gate record, conformance profiles, T1–T10, the oracle | Ch. 65–69, App. O |

## J.4 Claims audit

Every *guarantee-like* statement in either edition, and whether this book accepts it as stated, sharpens it, or bounds it.

| Specification claim | Treatment |
| :--- | :--- |
| "The compiler should reject mistakes when it can prove they are mistakes" | accepted; formalized as S1–S6 (Ch. 53) |
| "Runtime checks protect boundaries" | accepted; formalized as S2, with the closed boundary list (Ch. 14) |
| "Valid external data never accepted because its source claimed the type" | accepted as S2 |
| "A lens is not a promise that constant time" | accepted; cost classes (Ch. 15, §15.5) |
| "Expected constant time for point lookup" | accepted with "expected" preserved (Ch. 18) |
| "Search cost and recall depend on the backend" | accepted; semantic index named distinctly (Ch. 18) |
| "Collision extraordinarily unlikely without claiming impossibility" | accepted verbatim in spirit (Ch. 18) |
| "Reduces double-use errors without guaranteeing external institutions" | accepted; the program-vs-world distinction (Ch. 16, §16.4) |
| "Delegation is monotonic" | accepted as the central invariant (Ch. 20) |
| "A consistency choice is not a magic guarantee" | accepted; contract on the runtime (Ch. 36) |
| "Arbitrary objects are not automatically mergeable" | accepted; register/merge policy per store (Ch. 36) |
| "Structural compatibility, fail closed" | accepted; compatibility classes (Ch. 37) |
| "Protocol safety, but liveness depends on participants" | accepted; the proved/not-proved split (Ch. 38) |
| "Unsupported operations rejected, not approximated" | accepted for `@zk` and `@gpu` (Ch. 40, 41) |
| "Smoothness and sampling have limits the runtime must expose" | accepted (Ch. 33, §33.4) |
| "Constrained decoding prevents malformed structures, not wrong intent" | accepted; plus the `@consequential` pattern (Ch. 43) |
| "Reproducibility only where the environment is deterministic" | accepted; the non-determinism table (Ch. 27) |
| "Compiler errors identify location, rule, and correction" | accepted as a five-obligation norm (Ch. 47) |
| "Production builds do not ship source or the compiler" | accepted; symbol-manifest exception explained (Ch. 45) |
| "Signing keys never in client output" | accepted; strengthened by key separation (Ch. 46) |
| "A successful compile is not proof of security" | accepted; the threat model and non-goals (Ch. 22) |
| "A client must not silently apply an incompatible update" | accepted; verification step 6 (Ch. 45) |

Nothing in either edition is contradicted in this book. Three items are *bounded* rather than accepted wholesale — the reach of information-flow typing (no side channels), the determinism of accelerated execution, and the truth of zero-knowledge inputs — and each bound is stated where the claim is made, not only in a caveat appendix.

## J.5 Claims added or altered by the third edition

The audit above covers the two published editions. Edition 3 adds claims of its own, and they are audited the same way — each states what it covers, what it does not, and where the bound is written down.

| Claim | Status | Where it is bounded |
| :--- | :--- | :--- |
| S5′ information flow covers confidentiality **and** integrity | claimed for data flow only | side channels are untouched (§55.3, §17.5) |
| S6′ protocol safety holds inside `regular-tree-v1` to a declared depth | **narrowed** from the earlier unconditional statement | `unchecked` sessions make no claim; strict products refuse them (§57.4) |
| S7′ a secret is not computed outside its declared trust domain | claimed; checked by placement | clock skew and mis-declared propagation bounds are deployment facts (§57.1) |
| S8′ activation requires a compatible contract fingerprint and a sequence at or above `downgrade_floor` | claimed; verified in the activation path | canonical-form stability across compiler versions is an open question (Q15) |
| S9′ reactive consistency spans tiers by epoch pinning | claimed; tested by tier invariance | the epoch pins versions, not wall-clock time (§57.1) |
| S11 a validator completes within its budget or returns `BudgetExceeded` | claimed; enforced by the fuel counter | the bound is an upper bound: conservative analysis costs performance, never soundness (§56.4) |
| S12 every exported function's evidence class is recorded in the signed artifact | claimed; aggregated in the manifest | `proven` is relative to the solver's theory; solver soundness is assumed (§56.3) |
| A capability descriptor names where its authority comes from | claimed; syntactic and verified | the descriptor signing authority is a single point of compromise (Q13) |
| Identity survives key compromise | claimed for pre-rotation | compromise of both the current and the committed next key remains (§55.2) |

No claim in this table is broader than the mechanism that enforces it, which is the only test this appendix applies.

## J.6 Claims added or altered by editions 4–12

J.5 records what edition 3 added to the ledger. This is the rest of it, in the form the ledger's own discipline requires: the claim, the mechanism, and the thing it does not say.

| Claim | Statement, compressed | Enforced by | What it does not say |
| :--- | :--- | :--- | :--- |
| **S13** canonical identity | equal fingerprints iff byte-equal canonical forms; no cross-version comparison | canonical form K1–K6, `canon_version`, receiver-side recomputation | nothing about *behavioural* equivalence (Q19) |
| **S14** delegation reach | every capability traces to a signed root within depth and freshness | descriptor chains, quorum roots, revocation points | nothing about a well-signed capability that should not exist |
| **S15** staleness bound | no check relies on evidence older than its class bound; refusals attributed | `staleness:`, `on_stale:`, manifest budget | nothing where the evidence is unreachable at that locus (the edge caveat, N.3) |
| **S16** evidence completeness | every exported surface carries a class; compositions join downward | evidence ledger, activation check | nothing about the *quality* of `assumed` code (Q24a) |
| **S8′′** (extended) | package integrity now includes the evidence ledger | activation verifier | — |
| **Invariant 15** | evidence over assertion: every claim carries its class, upgraded only by re-verification | the whole v11.0 stack | nothing about claims made outside a package |

## J.7 Guarantees of editions 13–22

**None are added.** The second decade's contribution to the ledger is a *decidability* column and two qualifications, so this section records what changed in how existing claims are stated rather than new claims.

| Guarantee | Change | Where |
| :--- | :--- | :--- |
| S13 canonical identity | qualified: the false-incompatible rate is budgeted and measured; inapplicable under twenty pairs | §66.1, §69.5 |
| S14 delegation reach | strengthened: a computable worst case (`revocation bound + offline_max`), enforced by descriptor expiry at activation | §67.1, §69.5 |
| S15 staleness bound | strengthened: the identity class cannot degrade (R16) | §67.2 |
| S16 evidence completeness | qualified: compositions join downward except across a re-verified boundary | §67.3, §69.5 |
| all sixteen | each now names the test class that would fail if the claim were false | §69.5, O.3 |
