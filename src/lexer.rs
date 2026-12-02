use crate::token::{DebugToken, Token};

pub fn lex(source: &str) -> Result<Vec<DebugToken>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;

    while i < chars.len() {
        match chars[i] {
            '\n' => {
                tokens.push(DebugToken {
                    token: Token::LineSeparator,
                    line,
                });
                line += 1;
                i += 1;
            }
            ' ' | '\t' | '\r' => i += 1,
            ',' => {
                tokens.push(DebugToken {
                    token: Token::Comma,
                    line,
                });
                i += 1;
            }
            ':' => {
                tokens.push(DebugToken {
                    token: Token::Colon,
                    line,
                });
                i += 1;
            }
            '*' => {
                tokens.push(DebugToken {
                    token: Token::Times,
                    line,
                });
                i += 1;
            }
            '+' => {
                tokens.push(DebugToken {
                    token: Token::Plus,
                    line,
                });
                i += 1;
            }
            '=' => {
                tokens.push(DebugToken {
                    token: Token::Equals,
                    line,
                });
                i += 1;
            }
            '<' => {
                tokens.push(DebugToken {
                    token: Token::Less,
                    line,
                });
                i += 1;
            }
            '(' => {
                tokens.push(DebugToken {
                    token: Token::LeftParenthesis,
                    line,
                });
                i += 1;
            }
            ')' => {
                tokens.push(DebugToken {
                    token: Token::RightParenthesis,
                    line,
                });
                i += 1;
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }

                let number: String = chars[start..i].iter().collect();
                let n = number
                    .parse::<u32>()
                    .map_err(|_| format!("line {line}: invalid number '{number}'"))?;

                tokens.push(DebugToken {
                    token: Token::Number(n),
                    line,
                });
            }
            c if c.is_alphabetic() => {
                let start = i;
                while i < chars.len() && chars[i].is_alphanumeric() {
                    i += 1;
                }

                let word: String = chars[start..i].iter().collect();
                tokens.push(DebugToken {
                    token: Token::Identifier(word),
                    line,
                });
            }
            c => return Err(format!("line {line}: unexpected character '{c}'")),
        }
    }

    Ok(tokens)
}
