use std::fmt;

/// Token represents a lexical token in the Tengo language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Token {
    Illegal,
    EOF,
    Comment,
    // Literals
    Ident,
    Int,
    Float,
    Char,
    String,
    // Operators
    Add,          // +
    Sub,          // -
    Mul,          // *
    Quo,          // /
    Rem,          // %
    And,          // &
    Or,           // |
    Xor,          // ^
    Shl,          // <<
    Shr,          // >>
    AndNot,       // &^
    AddAssign,    // +=
    SubAssign,    // -=
    MulAssign,    // *=
    QuoAssign,    // /=
    RemAssign,    // %=
    AndAssign,    // &=
    OrAssign,     // |=
    XorAssign,    // ^=
    ShlAssign,    // <<=
    ShrAssign,    // >>=
    AndNotAssign, // &^=
    LAnd,         // &&
    LOr,          // ||
    Inc,          // ++
    Dec,          // --
    Equal,        // ==
    Less,         // <
    Greater,      // >
    Assign,       // =
    Not,          // !
    NotEqual,     // !=
    LessEq,       // <=
    GreaterEq,    // >=
    Define,       // :=
    Ellipsis,     // ...
    LParen,       // (
    LBrack,       // [
    LBrace,       // {
    Comma,        // ,
    Period,       // .
    RParen,       // )
    RBrack,       // ]
    RBrace,       // }
    Semicolon,    // ;
    Colon,        // :
    Question,     // ?
    // Keywords
    Break,
    Continue,
    Else,
    For,
    Func,
    Error,
    Immutable,
    If,
    Return,
    Export,
    True,
    False,
    In,
    Undefined,
    Import,
}

impl Token {
    pub fn string(&self) -> &'static str {
        match self {
            Token::Illegal => "ILLEGAL",
            Token::EOF => "EOF",
            Token::Comment => "COMMENT",
            Token::Ident => "IDENT",
            Token::Int => "INT",
            Token::Float => "FLOAT",
            Token::Char => "CHAR",
            Token::String => "STRING",
            Token::Add => "+",
            Token::Sub => "-",
            Token::Mul => "*",
            Token::Quo => "/",
            Token::Rem => "%",
            Token::And => "&",
            Token::Or => "|",
            Token::Xor => "^",
            Token::Shl => "<<",
            Token::Shr => ">>",
            Token::AndNot => "&^",
            Token::AddAssign => "+=",
            Token::SubAssign => "-=",
            Token::MulAssign => "*=",
            Token::QuoAssign => "/=",
            Token::RemAssign => "%=",
            Token::AndAssign => "&=",
            Token::OrAssign => "|=",
            Token::XorAssign => "^=",
            Token::ShlAssign => "<<=",
            Token::ShrAssign => ">>=",
            Token::AndNotAssign => "&^=",
            Token::LAnd => "&&",
            Token::LOr => "||",
            Token::Inc => "++",
            Token::Dec => "--",
            Token::Equal => "==",
            Token::Less => "<",
            Token::Greater => ">",
            Token::Assign => "=",
            Token::Not => "!",
            Token::NotEqual => "!=",
            Token::LessEq => "<=",
            Token::GreaterEq => ">=",
            Token::Define => ":=",
            Token::Ellipsis => "...",
            Token::LParen => "(",
            Token::LBrack => "[",
            Token::LBrace => "{",
            Token::Comma => ",",
            Token::Period => ".",
            Token::RParen => ")",
            Token::RBrack => "]",
            Token::RBrace => "}",
            Token::Semicolon => ";",
            Token::Colon => ":",
            Token::Question => "?",
            Token::Break => "break",
            Token::Continue => "continue",
            Token::Else => "else",
            Token::For => "for",
            Token::Func => "func",
            Token::Error => "error",
            Token::Immutable => "immutable",
            Token::If => "if",
            Token::Return => "return",
            Token::Export => "export",
            Token::True => "true",
            Token::False => "false",
            Token::In => "in",
            Token::Undefined => "undefined",
            Token::Import => "import",
        }
    }

    /// Returns the operator precedence for binary operators.
    pub fn precedence(&self) -> i32 {
        match self {
            Token::LOr => 1,
            Token::LAnd => 2,
            Token::Equal | Token::NotEqual | Token::Less | Token::LessEq | Token::Greater | Token::GreaterEq => 3,
            Token::Add | Token::Sub | Token::Or | Token::Xor => 4,
            Token::Mul | Token::Quo | Token::Rem | Token::Shl | Token::Shr | Token::And | Token::AndNot => 5,
            _ => 0,
        }
    }

    pub fn is_literal(&self) -> bool {
        matches!(self, Token::Ident | Token::Int | Token::Float | Token::Char | Token::String)
    }

    pub fn is_operator(&self) -> bool {
        matches!(self,
            Token::Add | Token::Sub | Token::Mul | Token::Quo | Token::Rem |
            Token::And | Token::Or | Token::Xor | Token::Shl | Token::Shr | Token::AndNot |
            Token::AddAssign | Token::SubAssign | Token::MulAssign | Token::QuoAssign |
            Token::RemAssign | Token::AndAssign | Token::OrAssign | Token::XorAssign |
            Token::ShlAssign | Token::ShrAssign | Token::AndNotAssign |
            Token::LAnd | Token::LOr | Token::Inc | Token::Dec |
            Token::Equal | Token::Less | Token::Greater | Token::Assign | Token::Not |
            Token::NotEqual | Token::LessEq | Token::GreaterEq | Token::Define | Token::Ellipsis |
            Token::LParen | Token::LBrack | Token::LBrace | Token::Comma | Token::Period |
            Token::RParen | Token::RBrack | Token::RBrace | Token::Semicolon | Token::Colon | Token::Question
        )
    }

    pub fn is_keyword(&self) -> bool {
        matches!(self,
            Token::Break | Token::Continue | Token::Else | Token::For | Token::Func |
            Token::Error | Token::Immutable | Token::If | Token::Return | Token::Export |
            Token::True | Token::False | Token::In | Token::Undefined | Token::Import
        )
    }

    /// Returns true if the token is an assignment operator.
    pub fn is_assign_op(&self) -> bool {
        matches!(self,
            Token::Assign | Token::AddAssign | Token::SubAssign | Token::MulAssign |
            Token::QuoAssign | Token::RemAssign | Token::AndAssign | Token::OrAssign |
            Token::XorAssign | Token::ShlAssign | Token::ShrAssign | Token::AndNotAssign |
            Token::Define
        )
    }

    /// Returns the base operator for compound assignment operators.
    pub fn assign_op_base(&self) -> Option<Token> {
        match self {
            Token::AddAssign => Some(Token::Add),
            Token::SubAssign => Some(Token::Sub),
            Token::MulAssign => Some(Token::Mul),
            Token::QuoAssign => Some(Token::Quo),
            Token::RemAssign => Some(Token::Rem),
            Token::AndAssign => Some(Token::And),
            Token::OrAssign => Some(Token::Or),
            Token::XorAssign => Some(Token::Xor),
            Token::ShlAssign => Some(Token::Shl),
            Token::ShrAssign => Some(Token::Shr),
            Token::AndNotAssign => Some(Token::AndNot),
            _ => None,
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.string())
    }
}

/// Look up an identifier to see if it's a keyword.
pub fn lookup_ident(ident: &str) -> Token {
    match ident {
        "break" => Token::Break,
        "continue" => Token::Continue,
        "else" => Token::Else,
        "for" => Token::For,
        "func" => Token::Func,
        "error" => Token::Error,
        "immutable" => Token::Immutable,
        "if" => Token::If,
        "return" => Token::Return,
        "export" => Token::Export,
        "true" => Token::True,
        "false" => Token::False,
        "in" => Token::In,
        "undefined" => Token::Undefined,
        "import" => Token::Import,
        _ => Token::Ident,
    }
}
