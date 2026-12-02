use crate::diagnostic::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum StringPart {
    Literal(String),
    Expr(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Layout tokens
    Newline,
    Indent,
    Dedent,
    Eof,

    // Identifiers & literals
    Ident(String),
    UpperIdent(String),
    IntLit(i64, Option<String>),
    FloatLit(f64, Option<String>),
    StrLit(Vec<StringPart>),
    RawStrLit(String),
    BytesLit(Vec<u8>),
    CharLit(char),
    BoolLit(bool),
    DocComment(String),

    // Core & Module keywords
    Module,
    Import,
    Export,
    From,
    As,
    TypeKw,
    UnitKw,
    Const,
    Let,
    Mut,
    State,
    Store,
    Derived,
    Lens,
    Effect,
    Transaction,
    Handle,
    With,
    Fn,
    Async,
    Await,
    Start,
    Struct,
    Enum,
    Open,
    Trait,
    Impl,
    For,
    In,
    While,
    Loop,
    Break,
    Continue,
    Return,
    If,
    Then,
    Else,
    Match,
    Case,
    Default,
    When,
    Uses,
    And,
    Or,
    Not,
    On,
    Test,
    Property,
    Where,
    Band,
    Bor,
    Bxor,
    Bnot,
    Panic,

    // Composition, View, Style, Distribution, Authority, Validation
    Component,
    Behavior,
    Mixin,
    View,
    Use,
    Logic,
    Style,
    Tokens,
    Using,
    Session,
    Choice,
    Rel,
    Aggregate,
    Service,
    Product,
    Catalogue,
    Plural,
    Attest,
    Declassify,
    Streamed,
    At,
    Migrate,
    Validator,
    Cost,
    Invariant,
    Cascade,
    Via,
    Remove,
    Route,
    Key,

    // Punctuation & operators
    Colon,      // :
    ColonDash,  // :-
    Comma,      // ,
    Dot,        // .
    DotDot,     // ..
    DotDotEq,   // ..=
    Arrow,      // ->
    FatArrow,   // =>
    AtSign,     // @
    Dollar,     // $
    Pipe,       // |
    PipePipe,   // ||
    Amp,        // &
    AmpMut,     // &mut
    Question,   // ?
    QuestionQ,  // ??
    Bang,       // !
    Plus,       // +
    Minus,      // -
    Star,       // *
    Slash,      // /
    Percent,    // %
    Caret,      // ^
    Eq,         // =
    PlusEq,     // +=
    MinusEq,    // -=
    StarEq,     // *=
    SlashEq,    // /=
    QEq,        // ??=
    EqEq,       // ==
    NotEq,      // !=
    Lt,         // <
    LtEq,       // <=
    Gt,         // >
    GtEq,       // >=

    // Delimiters
    LParen,     // (
    RParen,     // )
    LBracket,   // [
    RBracket,   // ]
    LBrace,     // {
    RBrace,     // }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

pub fn keyword_from_str(s: &str) -> Option<TokenKind> {
    match s {
        "module" => Some(TokenKind::Module),
        "import" => Some(TokenKind::Import),
        "export" => Some(TokenKind::Export),
        "from" => Some(TokenKind::From),
        "as" => Some(TokenKind::As),
        "type" => Some(TokenKind::TypeKw),
        "unit" => Some(TokenKind::UnitKw),
        "const" => Some(TokenKind::Const),
        "let" => Some(TokenKind::Let),
        "mut" => Some(TokenKind::Mut),
        "state" => Some(TokenKind::State),
        "store" => Some(TokenKind::Store),
        "derived" => Some(TokenKind::Derived),
        "lens" => Some(TokenKind::Lens),
        "effect" => Some(TokenKind::Effect),
        "transaction" => Some(TokenKind::Transaction),
        "handle" => Some(TokenKind::Handle),
        "with" => Some(TokenKind::With),
        "fn" => Some(TokenKind::Fn),
        "async" => Some(TokenKind::Async),
        "await" => Some(TokenKind::Await),
        "start" => Some(TokenKind::Start),
        "struct" => Some(TokenKind::Struct),
        "enum" => Some(TokenKind::Enum),
        "open" => Some(TokenKind::Open),
        "trait" => Some(TokenKind::Trait),
        "impl" => Some(TokenKind::Impl),
        "for" => Some(TokenKind::For),
        "in" => Some(TokenKind::In),
        "while" => Some(TokenKind::While),
        "loop" => Some(TokenKind::Loop),
        "break" => Some(TokenKind::Break),
        "continue" => Some(TokenKind::Continue),
        "return" => Some(TokenKind::Return),
        "if" => Some(TokenKind::If),
        "then" => Some(TokenKind::Then),
        "else" => Some(TokenKind::Else),
        "match" => Some(TokenKind::Match),
        "case" => Some(TokenKind::Case),
        "default" => Some(TokenKind::Default),
        "when" => Some(TokenKind::When),
        "uses" => Some(TokenKind::Uses),
        "and" => Some(TokenKind::And),
        "or" => Some(TokenKind::Or),
        "not" => Some(TokenKind::Not),
        "on" => Some(TokenKind::On),
        "test" => Some(TokenKind::Test),
        "property" => Some(TokenKind::Property),
        "where" => Some(TokenKind::Where),
        "band" => Some(TokenKind::Band),
        "bor" => Some(TokenKind::Bor),
        "bxor" => Some(TokenKind::Bxor),
        "bnot" => Some(TokenKind::Bnot),
        "panic" => Some(TokenKind::Panic),
        "component" => Some(TokenKind::Component),
        "behavior" => Some(TokenKind::Behavior),
        "mixin" => Some(TokenKind::Mixin),
        "view" => Some(TokenKind::View),
        "use" => Some(TokenKind::Use),
        "logic" => Some(TokenKind::Logic),
        "style" => Some(TokenKind::Style),
        "tokens" => Some(TokenKind::Tokens),
        "using" => Some(TokenKind::Using),
        "session" => Some(TokenKind::Session),
        "choice" => Some(TokenKind::Choice),
        "rel" => Some(TokenKind::Rel),
        "aggregate" => Some(TokenKind::Aggregate),
        "service" => Some(TokenKind::Service),
        "product" => Some(TokenKind::Product),
        "catalogue" => Some(TokenKind::Catalogue),
        "plural" => Some(TokenKind::Plural),
        "attest" => Some(TokenKind::Attest),
        "declassify" => Some(TokenKind::Declassify),
        "streamed" => Some(TokenKind::Streamed),
        "at" => Some(TokenKind::At),
        "migrate" => Some(TokenKind::Migrate),
        "validator" => Some(TokenKind::Validator),
        "cost" => Some(TokenKind::Cost),
        "invariant" => Some(TokenKind::Invariant),
        "cascade" => Some(TokenKind::Cascade),
        "via" => Some(TokenKind::Via),
        "remove" => Some(TokenKind::Remove),
        "route" => Some(TokenKind::Route),
        "key" => Some(TokenKind::Key),
        "true" => Some(TokenKind::BoolLit(true)),
        "false" => Some(TokenKind::BoolLit(false)),
        _ => None,
    }
}
