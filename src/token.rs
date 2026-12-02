#[derive(Debug, Clone, PartialEq)]
pub struct DebugToken {
    pub token: Token,
    pub line: u32,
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