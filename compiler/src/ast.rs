use crate::diagnostic::Span;

#[derive(Debug, Clone)]
pub struct Program {
    pub module: Option<Vec<String>>,
    pub imports: Vec<ImportDecl>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub kind: ImportKind,
    pub from: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ImportKind {
    Named(Vec<ImportItem>),
    Default(String),
    Namespace(String),
}

#[derive(Debug, Clone)]
pub struct ImportItem {
    pub name: String,
    pub alias: Option<String>,
    pub is_type: bool,
}

#[derive(Debug, Clone)]
pub struct Attribute {
    pub name: String,
    pub args: Vec<AttrArg>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct AttrArg {
    pub key: Option<String>,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub attrs: Vec<Attribute>,
    pub exported: bool,
    pub doc: Option<String>,
    pub kind: ItemKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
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
        dim: String,
        factor: Option<Expr>,
        base_unit: Option<String>,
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
        /// Declared typestate names from `@state(Draft, Review, Published)`.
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

#[derive(Debug, Clone)]
pub struct FieldDecl {
    pub attrs: Vec<Attribute>,
    pub name: String,
    pub ty: TypeExpr,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct VariantDecl {
    pub name: String,
    pub fields: Vec<(Option<String>, TypeExpr)>,
}

#[derive(Debug, Clone)]
pub struct FnSig {
    pub is_async: bool,
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub uses: Vec<String>,
    pub default_body: Option<Expr>,
}

#[derive(Debug, Clone)]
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
    /// `@requires(State)` — method can only be called when the receiver is in this state.
    pub requires_state: Option<String>,
    /// `@transitions(to: State)` — after the call, the receiver moves to this state.
    pub transitions_to: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Option<TypeExpr>,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone)]
pub enum TypeExpr {
    Named(String, Vec<TypeExpr>),
    List(Box<TypeExpr>),
    Map(Box<TypeExpr>, Box<TypeExpr>),
    Tuple(Vec<TypeExpr>),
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
    Unit,
    Never,
}

// ---------------------------------------------------------------------------
// Component, Behavior, Mixin, View, Style, Tokens
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ComponentDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub uses: Vec<String>,
    pub logic: Vec<Item>,
    pub view: Vec<ViewNode>,
    pub style_theme: Option<String>,
    pub style: Vec<StyleItem>,
}

#[derive(Debug, Clone)]
pub struct BehaviorDecl {
    pub name: String,
    pub generics: Vec<String>,
    pub params: Vec<Param>,
    pub uses: Vec<String>,
    pub logic: Vec<Item>,
}

#[derive(Debug, Clone)]
pub struct MixinDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub extends: Option<String>,
    pub rules: Vec<StyleItem>,
}

#[derive(Debug, Clone)]
pub struct ViewDef {
    pub name: String,
    pub params: Vec<Param>,
    pub nodes: Vec<ViewNode>,
}

#[derive(Debug, Clone)]
pub enum ViewNode {
    Element(ViewElement),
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
        span: Span,
    },
    Slot {
        name: String,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub struct ViewElement {
    pub tag: String,
    pub classes: Vec<String>,
    pub inline_props: Vec<(String, Expr)>,
    pub text: Option<Expr>,
    pub props: Vec<ViewProp>,
    pub children: Vec<ViewNode>,
    pub uses: Vec<(String, Vec<Arg>)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ViewProp {
    pub name: String,
    pub value: ViewPropVal,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ViewPropVal {
    Expr(Expr),
    Bind(Expr),
    Event {
        hook: String,
        modifiers: Vec<String>,
        handler: Expr,
    },
}

#[derive(Debug, Clone)]
pub enum StyleItem {
    Rule {
        selector: String,
        props: Vec<(String, Expr)>,
        whens: Vec<(String, Vec<(String, Expr)>)>,
        uses: Vec<(String, Vec<Arg>)>,
    },
    Env {
        conds: Vec<String>,
        rules: Vec<StyleItem>,
    },
    Prop {
        name: String,
        value: Expr,
    },
    When {
        cond: String,
        props: Vec<(String, Expr)>,
    },
}

#[derive(Debug, Clone)]
pub struct TokensDef {
    pub name: String,
    pub groups: Vec<(String, Vec<(String, Expr)>)>,
}

// ---------------------------------------------------------------------------
// Relations (Datalog), Sessions, Services, Products, Catalogues, Capabilities
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct RelDef {
    pub name: String,
    pub params: Vec<(String, Option<TypeExpr>)>,
    pub kind: RelKind,
    pub aggregate: Option<AggregateClause>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum RelKind {
    Extensional(Expr),
    Intensional {
        head_args: Vec<Expr>,
        body: Vec<RelAtom>,
    },
}

#[derive(Debug, Clone)]
pub enum RelAtom {
    Pos { name: String, args: Vec<Expr> },
    Neg { name: String, args: Vec<Expr> },
    Filter(Expr),
}

#[derive(Debug, Clone)]
pub struct AggregateClause {
    pub field: String,
    pub op: String, // min | max | union | count | sum
    pub monotone: bool,
    pub nonmonotone: bool,
    pub support_index: bool,
}

#[derive(Debug, Clone)]
pub struct SessionDef {
    pub name: String,
    pub participants: Vec<(String, TypeExpr)>,
    pub stmts: Vec<SessionStmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct ServiceDef {
    pub name: String,
    pub methods: Vec<FnDecl>,
    pub routes: Vec<(String, String)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ProductDef {
    pub name: String,
    pub sections: Vec<(String, Vec<(String, Expr)>)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct CatalogueDef {
    pub name: String,
    pub locales: Vec<String>,
    pub messages: Vec<CatalogueMsg>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct CatalogueMsg {
    pub name: String,
    pub params: Vec<Param>,
    pub is_plural: bool,
    pub arms: Vec<(String, Expr)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct MigrateDef {
    pub target: String,
    pub from_ver: String,
    pub to_ver: String,
    pub func: FnDecl,
}

// ---------------------------------------------------------------------------
// Blocks, Statements, Expressions, Patterns
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
    pub span: Span,
}

#[derive(Debug, Clone)]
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
    OnHandler {
        hook: String,
        args: Vec<String>,
        when_cond: Option<Expr>,
        body: Block,
        span: Span,
    },
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Debug, Clone)]
pub enum StrInterpPart {
    Literal(String),
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Int(i64, Option<String>),
    Float(f64, Option<String>),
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
    Map(Vec<(Expr, Expr)>),
    Tuple(Vec<Expr>),
    StructLit {
        name: String,
        fields: Vec<(String, Expr)>,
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
        target: Box<Expr>,
        op: AssignOp,
        value: Box<Expr>,
    },
    Field {
        expr: Box<Expr>,
        name: String,
    },
    MethodCall {
        expr: Box<Expr>,
        method: String,
        args: Vec<Arg>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Arg>,
    },
    Index {
        expr: Box<Expr>,
        index: Box<Expr>,
    },
    Try(Box<Expr>),
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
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
        params: Vec<Param>,
        is_async: bool,
        body: Box<Expr>,
    },
    Block(Block),
    Transaction(Block),
    Handle {
        cap: String,
        handler: Box<Expr>,
        body: Block,
    },
    Start(Box<Expr>),
    Await(Box<Expr>),
    Declassify {
        tier: Option<String>,
        expr: Box<Expr>,
        why: Option<String>,
    },
    Panic(Box<Expr>),
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub name: Option<String>,
    pub value: Expr,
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
    Band,
    Bor,
    Bxor,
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

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Option<Pattern>,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Wildcard,
    Ident(String),
    BindAt(String, Box<Pattern>),
    Literal(Box<Expr>),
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
    TypeTest {
        name: String,
        ty: TypeExpr,
    },
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
    Alt(Vec<Pattern>),
}
