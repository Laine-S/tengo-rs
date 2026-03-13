use crate::error::Pos;
use crate::token::Token;

/// AST Node trait.
pub trait Node {
    fn pos(&self) -> Pos;
    fn end(&self) -> Pos;
}

/// Identifier list for function parameters.
#[derive(Debug, Clone)]
pub struct IdentList {
    pub lparen: Pos,
    pub var_args: bool,
    pub list: Vec<Ident>,
    pub rparen: Pos,
}

/// Identifier node.
#[derive(Debug, Clone)]
pub struct Ident {
    pub name: String,
    pub name_pos: Pos,
}

impl Node for Ident {
    fn pos(&self) -> Pos { self.name_pos }
    fn end(&self) -> Pos { Pos(self.name_pos.0 + self.name.len()) }
}

// ============ EXPRESSIONS ============

#[derive(Debug, Clone)]
pub enum Expr {
    Bad(BadExpr),
    Ident(Ident),
    IntLit(IntLit),
    FloatLit(FloatLit),
    BoolLit(BoolLit),
    CharLit(CharLit),
    StringLit(StringLit),
    UndefinedLit(UndefinedLit),
    ArrayLit(ArrayLit),
    MapLit(MapLit),
    FuncLit(FuncLit),
    UnaryExpr(UnaryExpr),
    BinaryExpr(BinaryExpr),
    CondExpr(CondExpr),
    ParenExpr(ParenExpr),
    CallExpr(CallExpr),
    IndexExpr(IndexExpr),
    SliceExpr(SliceExpr),
    SelectorExpr(SelectorExpr),
    ImportExpr(ImportExpr),
    ErrorExpr(ErrorExpr),
    ImmutableExpr(ImmutableExpr),
}

impl Node for Expr {
    fn pos(&self) -> Pos {
        match self {
            Expr::Bad(e) => e.from,
            Expr::Ident(e) => e.pos(),
            Expr::IntLit(e) => e.value_pos,
            Expr::FloatLit(e) => e.value_pos,
            Expr::BoolLit(e) => e.value_pos,
            Expr::CharLit(e) => e.value_pos,
            Expr::StringLit(e) => e.value_pos,
            Expr::UndefinedLit(e) => e.token_pos,
            Expr::ArrayLit(e) => e.lbrack,
            Expr::MapLit(e) => e.lbrace,
            Expr::FuncLit(e) => e.type_pos,
            Expr::UnaryExpr(e) => e.token_pos,
            Expr::BinaryExpr(e) => e.lhs.pos(),
            Expr::CondExpr(e) => e.cond.pos(),
            Expr::ParenExpr(e) => e.lparen,
            Expr::CallExpr(e) => e.func.pos(),
            Expr::IndexExpr(e) => e.expr.pos(),
            Expr::SliceExpr(e) => e.expr.pos(),
            Expr::SelectorExpr(e) => e.expr.pos(),
            Expr::ImportExpr(e) => e.token_pos,
            Expr::ErrorExpr(e) => e.error_pos,
            Expr::ImmutableExpr(e) => e.token_pos,
        }
    }

    fn end(&self) -> Pos {
        match self {
            Expr::Bad(e) => e.to,
            Expr::Ident(e) => e.end(),
            Expr::IntLit(e) => Pos(e.value_pos.0 + e.literal.len()),
            Expr::FloatLit(e) => Pos(e.value_pos.0 + e.literal.len()),
            Expr::BoolLit(e) => if e.value { Pos(e.value_pos.0 + 4) } else { Pos(e.value_pos.0 + 5) },
            Expr::CharLit(e) => Pos(e.value_pos.0 + e.literal.len()),
            Expr::StringLit(e) => Pos(e.value_pos.0 + e.literal.len()),
            Expr::UndefinedLit(e) => Pos(e.token_pos.0 + 9),
            Expr::ArrayLit(e) => Pos(e.rbrack.0 + 1),
            Expr::MapLit(e) => Pos(e.rbrace.0 + 1),
            Expr::FuncLit(e) => e.body.end(),
            Expr::UnaryExpr(e) => e.expr.end(),
            Expr::BinaryExpr(e) => e.rhs.end(),
            Expr::CondExpr(e) => e.false_expr.end(),
            Expr::ParenExpr(e) => Pos(e.rparen.0 + 1),
            Expr::CallExpr(e) => Pos(e.rparen.0 + 1),
            Expr::IndexExpr(e) => Pos(e.rbrack.0 + 1),
            Expr::SliceExpr(e) => Pos(e.rbrack.0 + 1),
            Expr::SelectorExpr(e) => e.sel.end(),
            Expr::ImportExpr(e) => Pos(e.rparen.0 + 1),
            Expr::ErrorExpr(e) => Pos(e.rparen.0 + 1),
            Expr::ImmutableExpr(e) => Pos(e.rparen.0 + 1),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BadExpr {
    pub from: Pos,
    pub to: Pos,
}

#[derive(Debug, Clone)]
pub struct IntLit {
    pub value: i64,
    pub value_pos: Pos,
    pub literal: String,
}

#[derive(Debug, Clone)]
pub struct FloatLit {
    pub value: f64,
    pub value_pos: Pos,
    pub literal: String,
}

#[derive(Debug, Clone)]
pub struct BoolLit {
    pub value: bool,
    pub value_pos: Pos,
}

#[derive(Debug, Clone)]
pub struct CharLit {
    pub value: char,
    pub value_pos: Pos,
    pub literal: String,
}

#[derive(Debug, Clone)]
pub struct StringLit {
    pub value: String,
    pub value_pos: Pos,
    pub literal: String,
}

#[derive(Debug, Clone)]
pub struct UndefinedLit {
    pub token_pos: Pos,
}

#[derive(Debug, Clone)]
pub struct ArrayLit {
    pub elements: Vec<Expr>,
    pub lbrack: Pos,
    pub rbrack: Pos,
}

#[derive(Debug, Clone)]
pub struct MapElementLit {
    pub key: String,
    pub key_pos: Pos,
    pub colon_pos: Pos,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct MapLit {
    pub elements: Vec<MapElementLit>,
    pub lbrace: Pos,
    pub rbrace: Pos,
}

#[derive(Debug, Clone)]
pub struct FuncLit {
    pub type_pos: Pos,
    pub params: Option<IdentList>,
    pub body: Box<Stmt>,
}

#[derive(Debug, Clone)]
pub struct UnaryExpr {
    pub token: Token,
    pub token_pos: Pos,
    pub expr: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct BinaryExpr {
    pub lhs: Box<Expr>,
    pub rhs: Box<Expr>,
    pub token: Token,
    pub token_pos: Pos,
}

#[derive(Debug, Clone)]
pub struct CondExpr {
    pub cond: Box<Expr>,
    pub true_expr: Box<Expr>,
    pub false_expr: Box<Expr>,
    pub question_pos: Pos,
    pub colon_pos: Pos,
}

#[derive(Debug, Clone)]
pub struct ParenExpr {
    pub expr: Box<Expr>,
    pub lparen: Pos,
    pub rparen: Pos,
}

#[derive(Debug, Clone)]
pub struct CallExpr {
    pub func: Box<Expr>,
    pub lparen: Pos,
    pub args: Vec<Expr>,
    pub ellipsis: Pos,
    pub rparen: Pos,
}

#[derive(Debug, Clone)]
pub struct IndexExpr {
    pub expr: Box<Expr>,
    pub lbrack: Pos,
    pub index: Box<Expr>,
    pub rbrack: Pos,
}

#[derive(Debug, Clone)]
pub struct SliceExpr {
    pub expr: Box<Expr>,
    pub lbrack: Pos,
    pub low: Option<Box<Expr>>,
    pub high: Option<Box<Expr>>,
    pub rbrack: Pos,
}

#[derive(Debug, Clone)]
pub struct SelectorExpr {
    pub expr: Box<Expr>,
    pub sel: Ident,
}

#[derive(Debug, Clone)]
pub struct ImportExpr {
    pub module_name: String,
    pub token_pos: Pos,
    pub lparen: Pos,
    pub rparen: Pos,
}

#[derive(Debug, Clone)]
pub struct ErrorExpr {
    pub expr: Box<Expr>,
    pub error_pos: Pos,
    pub lparen: Pos,
    pub rparen: Pos,
}

#[derive(Debug, Clone)]
pub struct ImmutableExpr {
    pub expr: Box<Expr>,
    pub token_pos: Pos,
    pub lparen: Pos,
    pub rparen: Pos,
}

// ============ STATEMENTS ============

#[derive(Debug, Clone)]
pub enum Stmt {
    Bad(BadStmt),
    Expr(ExprStmt),
    Assign(AssignStmt),
    Block(BlockStmt),
    If(IfStmt),
    For(ForStmt),
    ForIn(ForInStmt),
    Return(ReturnStmt),
    Branch(BranchStmt),
    Export(ExportStmt),
    Empty(EmptyStmt),
    IncDec(IncDecStmt),
}

impl Node for Stmt {
    fn pos(&self) -> Pos {
        match self {
            Stmt::Bad(s) => s.from,
            Stmt::Expr(s) => s.expr.pos(),
            Stmt::Assign(s) => s.lhs[0].pos(),
            Stmt::Block(s) => s.lbrace,
            Stmt::If(s) => s.if_pos,
            Stmt::For(s) => s.for_pos,
            Stmt::ForIn(s) => s.for_pos,
            Stmt::Return(s) => s.return_pos,
            Stmt::Branch(s) => s.token_pos,
            Stmt::Export(s) => s.export_pos,
            Stmt::Empty(s) => s.semicolon,
            Stmt::IncDec(s) => s.expr.pos(),
        }
    }

    fn end(&self) -> Pos {
        match self {
            Stmt::Bad(s) => s.to,
            Stmt::Expr(s) => s.expr.end(),
            Stmt::Assign(s) => s.rhs.last().map_or(Pos::NO_POS, |e| e.end()),
            Stmt::Block(s) => Pos(s.rbrace.0 + 1),
            Stmt::If(s) => s.else_stmt.as_ref().map_or(s.body.end(), |e| e.end()),
            Stmt::For(s) => s.body.end(),
            Stmt::ForIn(s) => s.body.end(),
            Stmt::Return(s) => s.result.as_ref().map_or(Pos(s.return_pos.0 + 6), |r| r.end()),
            Stmt::Branch(s) => Pos(s.token_pos.0 + s.token.string().len()),
            Stmt::Export(s) => s.result.end(),
            Stmt::Empty(s) => Pos(s.semicolon.0 + 1),
            Stmt::IncDec(s) => Pos(s.token_pos.0 + 2),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BadStmt {
    pub from: Pos,
    pub to: Pos,
}

#[derive(Debug, Clone)]
pub struct ExprStmt {
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct AssignStmt {
    pub lhs: Vec<Expr>,
    pub rhs: Vec<Expr>,
    pub token: Token,
    pub token_pos: Pos,
}

#[derive(Debug, Clone)]
pub struct BlockStmt {
    pub stmts: Vec<Stmt>,
    pub lbrace: Pos,
    pub rbrace: Pos,
}

impl Node for BlockStmt {
    fn pos(&self) -> Pos { self.lbrace }
    fn end(&self) -> Pos { Pos(self.rbrace.0 + 1) }
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub if_pos: Pos,
    pub init: Option<Box<Stmt>>,
    pub cond: Expr,
    pub body: Box<Stmt>,
    pub else_stmt: Option<Box<Stmt>>,
}

#[derive(Debug, Clone)]
pub struct ForStmt {
    pub for_pos: Pos,
    pub init: Option<Box<Stmt>>,
    pub cond: Option<Expr>,
    pub post: Option<Box<Stmt>>,
    pub body: Box<Stmt>,
}

#[derive(Debug, Clone)]
pub struct ForInStmt {
    pub for_pos: Pos,
    pub key: Ident,
    pub value: Option<Ident>,
    pub iterable: Expr,
    pub body: Box<Stmt>,
}

#[derive(Debug, Clone)]
pub struct ReturnStmt {
    pub return_pos: Pos,
    pub result: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct BranchStmt {
    pub token: Token,
    pub token_pos: Pos,
    pub label: Option<Ident>,
}

#[derive(Debug, Clone)]
pub struct ExportStmt {
    pub export_pos: Pos,
    pub result: Expr,
}

#[derive(Debug, Clone)]
pub struct EmptyStmt {
    pub semicolon: Pos,
    pub implicit: bool,
}

#[derive(Debug, Clone)]
pub struct IncDecStmt {
    pub expr: Expr,
    pub token: Token,
    pub token_pos: Pos,
}

/// A file represents a parsed source file.
#[derive(Debug, Clone)]
pub struct File {
    pub input_file: usize, // index into SourceFileSet
    pub stmts: Vec<Stmt>,
}
