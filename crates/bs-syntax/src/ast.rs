//! Concrete & Abstract Syntax Tree definitions for BetterScript v52.0.

use bs_diagnostics::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub module: Option<Vec<String>>,
    pub imports: Vec<ImportDecl>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportDecl {
    pub kind: ImportKind,
    pub from: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImportKind {
    Named(Vec<ImportItem>),
    Default(String),
    Namespace(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportItem {
    pub name: String,
    pub alias: Option<String>,
    pub is_type: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttrArg {
    pub key: Option<String>,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub args: Vec<AttrArg>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub attrs: Vec<Attribute>,
    pub exported: bool,
    pub doc: Option<String>,
    pub kind: ItemKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemKind {
    Const {
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
    },
    Let {
        mutable: bool,
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
    },
    State {
        name: String,
        ty: Option<TypeExpr>,
        tier: Option<String>,
        value: Expr,
    },
    Store {
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
        invariant: Option<Expr>,
        cascade: Option<(String, String)>,
    },
    Derived {
        name: String,
        ty: Option<TypeExpr>,
        body: Expr,
    },
    Lens {
        name: String,
        ty: Option<TypeExpr>,
        body: Expr,
    },
    Effect {
        deps: Vec<String>,
        when_cond: Option<Expr>,
        body: Block,
    },
    UnitDecl {
        name: String,
        expr: String,
    },
    TypeAlias {
        name: String,
        generics: Vec<String>,
        ty: TypeExpr,
        where_pred: Option<Expr>,
    },
    Validator {
        type_name: String,
        fn_name: String,
        params: Vec<Param>,
        cost_bound: Option<Expr>,
        body: Block,
    },
    Struct {
        name: String,
        generics: Vec<String>,
        fields: Vec<FieldDecl>,
        state_transitions: Vec<String>,
    },
    Enum {
        name: String,
        generics: Vec<String>,
        open: bool,
        variants: Vec<VariantDecl>,
    },
    Trait {
        name: String,
        assoc_types: Vec<String>,
        methods: Vec<FnSig>,
    },
    Impl {
        trait_name: Option<String>,
        target: String,
        methods: Vec<FnDecl>,
    },
    Fn(FnDecl),
    Component(ComponentDecl),
    Behavior(BehaviorDecl),
    Mixin(MixinDecl),
    ViewDecl(ViewDef),
    TokensDecl(TokensDef),
    RelDecl(RelDef),
    SessionDecl(SessionDef),
    ServiceDecl(ServiceDef),
    ProductDecl(ProductDef),
    CatalogueDecl(CatalogueDef),
    CapabilityDecl(CapabilityDef),
    MigrateDecl(MigrateDef),
    Test {
        name: String,
        body: Block,
    },
    Property {
        name: String,
        body: Block,
    },
    Stmt(Stmt),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnDecl {
    pub is_async: bool,
    pub name: String,
    pub generics: Vec<String>,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub uses: Option<Vec<String>>,
    pub body: Expr,
    pub attrs: Vec<Attribute>,
    pub doc: Option<String>,
    pub span: Span,
    pub requires_state: Option<String>,
    pub transitions_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Option<TypeExpr>,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDecl {
    pub attrs: Vec<Attribute>,
    pub name: String,
    pub ty: TypeExpr,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariantDecl {
    pub name: String,
    pub fields: Vec<(Option<String>, TypeExpr)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnSig {
    pub is_async: bool,
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub uses: Vec<String>,
    pub default_body: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeExpr {
    Named(String, Vec<TypeExpr>),
    Unit,
    Never,
    Tuple(Vec<TypeExpr>),
    List(Box<TypeExpr>),
    Map(Box<TypeExpr>, Box<TypeExpr>),
    Optional(Box<TypeExpr>),
    Streamed(Box<TypeExpr>),
    Borrow {
        mutable: bool,
        inner: Box<TypeExpr>,
    },
    Fn {
        params: Vec<TypeExpr>,
        ret: Option<Box<TypeExpr>>,
        uses: Vec<String>,
    },
}

impl TypeExpr {
    /// Extract declared boundary `Size` index (`str<256>`, `Bytes<4096>`, `table<Row by k, max: 50000>`).
    pub fn declared_max_size(&self) -> Option<u64> {
        match self {
            TypeExpr::Named(n, args) if n == "str" || n == "Bytes" || n == "bytes" => {
                args.first().and_then(|a| match a {
                    TypeExpr::Named(num, _) => num.parse::<u64>().ok(),
                    _ => None,
                })
            }
            TypeExpr::Named(n, args) if n == "table" => args.iter().rev().find_map(|a| match a {
                TypeExpr::Named(num, _) => num.parse::<u64>().ok(),
                _ => None,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComponentDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub uses: Vec<String>,
    pub logic: Vec<Item>,
    pub view: Vec<ViewNode>,
    pub style_theme: Option<String>,
    pub style: Vec<StyleItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorDecl {
    pub name: String,
    pub generics: Vec<String>,
    pub params: Vec<Param>,
    pub uses: Vec<String>,
    pub logic: Vec<Item>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MixinDecl {
    pub name: String,
    pub base: Option<String>,
    pub params: Vec<Param>,
    pub items: Vec<StyleItem>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewDef {
    pub name: Option<String>,
    pub params: Vec<Param>,
    pub uses: Vec<String>,
    pub nodes: Vec<ViewNode>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewProp {
    pub name: String,
    pub value: ViewPropVal,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewPropVal {
    Expr(Expr),
    Bind(Expr),
    Event {
        hook: String,
        modifiers: Vec<String>,
        handler: Expr,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewNode {
    Element {
        tag: String,
        classes: Vec<String>,
        inline_props: Vec<(String, Expr)>,
        text: Option<Expr>,
        props: Vec<ViewProp>,
        children: Vec<ViewNode>,
        uses: Vec<(String, Vec<Arg>)>,
        span: Span,
    },
    For {
        pattern: Pattern,
        iter: Expr,
        key: Option<Expr>,
        body: Vec<ViewNode>,
        span: Span,
    },
    If {
        cond: Expr,
        then_nodes: Vec<ViewNode>,
        else_nodes: Vec<ViewNode>,
        span: Span,
    },
    Match {
        expr: Expr,
        arms: Vec<(Option<Pattern>, Vec<ViewNode>)>,
        span: Span,
    },
    Use {
        name: String,
        args: Vec<Arg>,
        children: Vec<ViewNode>,
        span: Span,
    },
    Text {
        expr: Expr,
        span: Span,
    },
    Let {
        mutable: bool,
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
        span: Span,
    },
    Slot {
        name: Option<String>,
        fallback: Vec<ViewNode>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum StyleItem {
    Env {
        conds: Vec<String>,
        rules: Vec<StyleItem>,
    },
    When {
        cond: String,
        props: Vec<(String, Expr)>,
    },
    Rule {
        selector: String,
        props: Vec<(String, Expr)>,
        whens: Vec<(String, Vec<(String, Expr)>)>,
        uses: Vec<(String, Vec<Arg>)>,
    },
    Prop {
        name: String,
        value: Expr,
    },
    Use {
        name: String,
        args: Vec<Arg>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokensDef {
    pub name: String,
    pub groups: Vec<(String, Vec<(String, Expr)>)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelAggregate {
    pub field: String,
    pub op: String,
    pub monotone: bool,
    pub nonmonotone: bool,
    pub support_index: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelDef {
    pub name: String,
    pub params: Vec<(String, Option<TypeExpr>)>,
    pub kind: RelKind,
    pub aggregate: Option<RelAggregate>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RelKind {
    Extensional(Expr),
    Intensional {
        head_args: Vec<Expr>,
        body: Vec<RelAtom>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum RelAtom {
    Pos { name: String, args: Vec<Expr> },
    Neg { name: String, args: Vec<Expr> },
    Filter(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionDef {
    pub name: String,
    pub participants: Vec<(String, TypeExpr)>,
    pub stmts: Vec<SessionStmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SessionStmt {
    Send {
        from: String,
        to: String,
        msg: String,
        payload: Vec<(String, TypeExpr)>,
        span: Span,
    },
    Choice {
        at: String,
        branches: Vec<(String, Vec<SessionStmt>)>,
        span: Span,
    },
    Loop {
        body: Vec<SessionStmt>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceDef {
    pub name: String,
    pub methods: Vec<FnDecl>,
    pub routes: Vec<(String, String)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProductDef {
    pub name: String,
    pub sections: Vec<(String, Vec<(String, Expr)>)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CatalogueDef {
    pub name: String,
    pub locales: Vec<String>,
    pub messages: Vec<CatalogueMsg>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CatalogueMsg {
    pub name: String,
    pub params: Vec<Param>,
    pub is_plural: bool,
    pub arms: Vec<(String, Expr)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CapabilityDef {
    pub name: String,
    pub attrs: Vec<Attribute>,
    pub scope: Option<String>,
    pub grant_source: Option<String>,
    pub ops: Vec<String>,
    pub attenuation: Vec<String>,
    pub audit: Vec<String>,
    pub expires: Option<String>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MigrateDef {
    pub target: String,
    pub from_ver: String,
    pub to_ver: String,
    pub steps: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        mutable: bool,
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
        span: Span,
    },
    State {
        name: String,
        ty: Option<TypeExpr>,
        tier: Option<String>,
        value: Expr,
        span: Span,
    },
    Derived {
        name: String,
        ty: Option<TypeExpr>,
        body: Expr,
        span: Span,
    },
    Effect {
        deps: Vec<String>,
        when_cond: Option<Expr>,
        body: Block,
        span: Span,
    },
    OnHandler {
        hook: String,
        args: Vec<String>,
        when_cond: Option<Expr>,
        body: Block,
        span: Span,
    },
    Return(Option<Expr>, Span),
    Break(Option<String>, Span),
    Continue(Span),
    For {
        pattern: Pattern,
        iter: Expr,
        key: Option<Expr>,
        is_await: bool,
        body: Block,
        span: Span,
    },
    While {
        pattern: Option<Pattern>,
        cond: Expr,
        body: Block,
        span: Span,
    },
    Loop {
        label: Option<String>,
        body: Block,
        span: Span,
    },
    Transaction {
        body: Block,
        span: Span,
    },
    Handle {
        cap: String,
        handler: Expr,
        body: Block,
        span: Span,
    },
    HandleComponent {
        target: Expr,
        withs: Vec<Expr>,
        span: Span,
    },
    Attest {
        expr: Expr,
        as_label: String,
        evidence: Option<Expr>,
        audit: Option<Expr>,
        span: Span,
    },
    ExpectValidationError {
        body: Block,
        span: Span,
    },
    RelDecl(Box<RelDef>),
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    pub name: Option<String>,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StrInterpPart {
    Literal(String),
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Int(i64, Option<String>),
    Float(f64, Option<String>),
    Decimal(String, Option<String>),
    Bool(bool),
    Char(char),
    Str(Vec<StrInterpPart>),
    RawStr(String),
    Bytes(Vec<u8>),
    UnitLit,
    Ident(String),
    TokenRef {
        group: String,
        name: String,
    },
    List(Vec<Expr>),
    Tuple(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    StructLit {
        name: String,
        fields: Vec<(String, Expr)>,
    },
    Field {
        expr: Box<Expr>,
        name: String,
    },
    Index {
        expr: Box<Expr>,
        index: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        type_args: Vec<TypeExpr>,
        args: Vec<Arg>,
    },
    MethodCall {
        expr: Box<Expr>,
        method: String,
        type_args: Vec<TypeExpr>,
        args: Vec<Arg>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Assign {
        op: AssignOp,
        target: Box<Expr>,
        value: Box<Expr>,
    },
    Try(Box<Expr>),
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    If {
        cond: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },
    IfLet {
        pattern: Pattern,
        expr: Box<Expr>,
        then_block: Block,
        else_branch: Option<Box<Expr>>,
    },
    Match {
        expr: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    Closure {
        is_async: bool,
        params: Vec<Param>,
        body: Box<Expr>,
    },
    Block(Block),
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
    Transaction(Block),
    Handle {
        cap: String,
        handler: Box<Expr>,
        body: Block,
    },
    Declassify {
        tier: Option<String>,
        expr: Box<Expr>,
        why: Option<String>,
    },
    Start(Box<Expr>),
    Await(Box<Expr>),
    Query {
        vars: Vec<String>,
        rel: String,
        args: Vec<Expr>,
    },
    Grad {
        func: Box<Expr>,
        at: Option<Box<Expr>>,
    },
    Panic(Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
    Coalesce,
    BitAnd,
    BitOr,
    BitXor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    Bnot,
    Borrow,
    BorrowMut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    CoalesceAssign,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard,
    Ident(String),
    Literal(Box<Expr>),
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
    Tuple(Vec<Pattern>),
    List(Vec<Pattern>),
    Variant {
        enum_name: Option<String>,
        variant: String,
        fields: Vec<Pattern>,
    },
    Struct {
        name: String,
        fields: Vec<(String, Pattern)>,
        rest: bool,
    },
    BindAt(String, Box<Pattern>),
    TypeTest {
        name: String,
        ty: TypeExpr,
    },
    Alt(Vec<Pattern>),
}
