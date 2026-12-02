use crate::error::SourceLocation;

#[derive(Debug, Clone)]
pub struct DebugToken {
    pub token: Token,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Identifier(String),
    Number(u32),

    Plus,
    Minus,
    Times,
    Divide,

    Equals,
    Less,
    LessEqual,

    Assign,

    Comma,
    Colon,
    LeftParenthesis,
    RightParenthesis,

    LineSeparator,
}
