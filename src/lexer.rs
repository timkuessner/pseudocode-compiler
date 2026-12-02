use crate::{
    error::{AppResult, CompileError, ErrorKind, SourceLocation},
    token::{DebugToken, Token},
};

pub fn lex(source: &str) -> AppResult<Vec<DebugToken>> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();

    let mut i = 0;
    let mut line = 1;
    let mut column = 1;

    while i < chars.len() {
        let c = chars[i];
        match c {
            '\n' => {
                tokens.push(DebugToken {
                    token: Token::LineSeparator,
                    location: SourceLocation {
                        line,
                        column,
                        length: 1,
                    },
                });
                line += 1;
                column = 1;
                i += 1;
            }
            ' ' | '\t' | '\r' => {
                i += 1;
                column += 1;
            }
            ':' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(DebugToken {
                    token: Token::Assign,
                    location: SourceLocation {
                        line,
                        column,
                        length: 2,
                    },
                });
                i += 2;
                column += 2;
            }
            '<' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(DebugToken {
                    token: Token::LessEqual,
                    location: SourceLocation {
                        line,
                        column,
                        length: 2,
                    },
                });

                i += 2;
                column += 2;
            }
            ',' | ':' | '+' | '-' | '*' | '/' | '=' | '<' | '(' | ')' => {
                let token = match c {
                    ',' => Token::Comma,
                    ':' => Token::Colon,
                    '+' => Token::Plus,
                    '-' => Token::Minus,
                    '*' => Token::Times,
                    '/' => Token::Divide,
                    '=' => Token::Equals,
                    '<' => Token::Less,
                    '(' => Token::LeftParenthesis,
                    ')' => Token::RightParenthesis,
                    _ => unreachable!(),
                };

                tokens.push(DebugToken {
                    token,
                    location: SourceLocation {
                        line,
                        column,
                        length: 1,
                    },
                });

                i += 1;
                column += 1;
            }
            c if c.is_ascii_digit() => {
                let start = i;
                let start_column = column;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                    column += 1;
                }

                let number: String = chars[start..i].iter().collect();

                let value = number.parse::<u32>().map_err(|_| {
                    CompileError::new(
                        ErrorKind::Lex,
                        format!("invalid number '{number}'"),
                        Some(SourceLocation {
                            line,
                            column: start_column,
                            length: i - start,
                        }),
                    )
                })?;

                tokens.push(DebugToken {
                    token: Token::Number(value),
                    location: SourceLocation {
                        line,
                        column: start_column,
                        length: i - start,
                    },
                });
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                let start_column = column;

                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                    column += 1;
                }

                let word: String = chars[start..i].iter().collect();
                tokens.push(DebugToken {
                    token: Token::Identifier(word),
                    location: SourceLocation {
                        line,
                        column: start_column,
                        length: i - start,
                    },
                });
            }

            c => {
                return Err(CompileError::new(
                    ErrorKind::Lex,
                    format!("unexpected character '{c}'"),
                    Some(SourceLocation {
                        line,
                        column,
                        length: 1,
                    }),
                ));
            }
        }
    }

    Ok(tokens)
}
