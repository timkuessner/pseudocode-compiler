use crate::{
    ast::{BinaryOperator, Expression, Function, Parameter, Program, Statement},
    error::{AppResult, CompileError, ErrorKind, SourceLocation},
    token::{DebugToken, Token},
};

pub fn parse(tokens: Vec<DebugToken>) -> AppResult<Program> {
    Parser::new(tokens).parse_program()
}

struct Parser {
    tokens: Vec<DebugToken>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<DebugToken>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn parse_program(&mut self) -> AppResult<Program> {
        let mut functions = Vec::new();

        self.skip_lines();

        while !self.is_at_end() {
            functions.push(self.parse_function()?);
            self.skip_lines();
        }

        Ok(Program { functions })
    }

    fn parse_function(&mut self) -> AppResult<Function> {
        let name = self.expect_identifier()?;

        self.expect(Token::LeftParenthesis)?;

        let mut parameters = Vec::new();

        if !self.check(&Token::RightParenthesis) {
            loop {
                let param_name = self.expect_identifier()?;

                self.expect(Token::Colon)?;

                let data_type = self.expect_identifier()?;

                parameters.push(Parameter {
                    name: param_name,
                    data_type,
                });

                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
        }

        self.expect(Token::RightParenthesis)?;
        self.expect(Token::Colon)?;

        let return_type = self.expect_identifier()?;

        self.expect_line()?;

        let body = self.parse_function_body()?;

        Ok(Function {
            name,
            parameters,
            return_type,
            body,
        })
    }

    fn parse_function_body(&mut self) -> AppResult<Vec<Statement>> {
        let mut statements = Vec::new();

        self.skip_lines();

        while !self.is_at_end() && !self.is_function_start() {
            statements.push(self.parse_statement()?);
            self.expect_line()?;
        }

        Ok(statements)
    }

    fn parse_statement(&mut self) -> AppResult<Statement> {
        if self.check_identifier("while") {
            return self.parse_while();
        }

        if self.check_identifier("return") {
            return self.parse_return();
        }

        self.parse_variable_statement()
    }

    fn parse_variable_statement(&mut self) -> AppResult<Statement> {
        let name = self.expect_identifier()?;

        if self.match_token(&Token::Colon) {
            let data_type = self.expect_identifier()?;

            self.expect(Token::Equals)?;

            let value = self.parse_expression(0)?;

            return Ok(Statement::Declaration {
                name,
                data_type,
                value,
            });
        }

        if self.match_token(&Token::Assign) {
            let value = self.parse_expression(0)?;

            return Ok(Statement::Assignment { name, value });
        }

        Err(self.error("expected ':' or ':='"))
    }

    fn parse_while(&mut self) -> AppResult<Statement> {
        self.expect_identifier_value("while")?;

        let condition = self.parse_expression(0)?;

        self.expect_identifier_value("do")?;
        self.expect_line()?;

        let mut body = Vec::new();

        self.skip_lines();

        while !self.is_at_end() && !self.check_identifier("end") {
            body.push(self.parse_statement()?);
            self.expect_line()?;
        }

        self.expect_identifier_value("end")?;

        Ok(Statement::While { condition, body })
    }

    fn parse_return(&mut self) -> AppResult<Statement> {
        self.expect_identifier_value("return")?;

        let expression = self.parse_expression(0)?;

        Ok(Statement::Return(expression))
    }

    fn parse_expression(&mut self, min_precedence: u8) -> AppResult<Expression> {
        let mut left = self.parse_primary()?;

        loop {
            let Some((operator, precedence)) = self.current_operator() else {
                break;
            };

            if precedence < min_precedence {
                break;
            }

            self.advance();

            let right = self.parse_expression(precedence + 1)?;

            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_primary(&mut self) -> AppResult<Expression> {
        if let Some(Token::Number(value)) = self.current_token() {
            let value = *value;
            self.advance();

            return Ok(Expression::Number(value));
        }

        if let Some(Token::Identifier(name)) = self.current_token() {
            let name = name.clone();
            self.advance();

            return Ok(Expression::Identifier(name));
        }

        if self.match_token(&Token::LeftParenthesis) {
            let expression = self.parse_expression(0)?;

            self.expect(Token::RightParenthesis)?;

            return Ok(expression);
        }

        Err(self.error("expected expression"))
    }

    fn current_operator(&self) -> Option<(BinaryOperator, u8)> {
        match self.current_token()? {
            Token::Equals => Some((BinaryOperator::Equal, 1)),
            Token::Less => Some((BinaryOperator::Less, 1)),
            Token::LessEqual => Some((BinaryOperator::LessEqual, 1)),

            Token::Plus => Some((BinaryOperator::Add, 2)),
            Token::Minus => Some((BinaryOperator::Subtract, 2)),

            Token::Times => Some((BinaryOperator::Multiply, 3)),
            Token::Divide => Some((BinaryOperator::Divide, 3)),

            _ => None,
        }
    }

    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.position).map(|t| &t.token)
    }

    fn advance(&mut self) {
        if !self.is_at_end() {
            self.position += 1;
        }
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.tokens.len()
    }

    fn check(&self, token: &Token) -> bool {
        self.current_token() == Some(token)
    }

    fn match_token(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: Token) -> AppResult<()> {
        if self.match_token(&token) {
            Ok(())
        } else {
            Err(self.error(&format!("expected {token:?}")))
        }
    }

    fn expect_identifier(&mut self) -> AppResult<String> {
        if let Some(Token::Identifier(name)) = self.current_token() {
            let name = name.clone();
            self.advance();
            Ok(name)
        } else {
            Err(self.error("expected identifier"))
        }
    }

    fn expect_identifier_value(&mut self, expected: &str) -> AppResult<()> {
        if self.check_identifier(expected) {
            self.advance();
            Ok(())
        } else {
            Err(self.error(&format!("expected '{expected}'")))
        }
    }

    fn check_identifier(&self, expected: &str) -> bool {
        matches!(
            self.current_token(),
            Some(Token::Identifier(name)) if name == expected
        )
    }

    fn expect_line(&mut self) -> AppResult<()> {
        if self.is_at_end() || self.match_token(&Token::LineSeparator) {
            self.skip_lines();
            Ok(())
        } else {
            Err(self.error("expected end of line"))
        }
    }

    fn skip_lines(&mut self) {
        while self.match_token(&Token::LineSeparator) {}
    }

    fn is_function_start(&self) -> bool {
        matches!(
            (
                self.tokens.get(self.position).map(|t| &t.token),
                self.tokens.get(self.position + 1).map(|t| &t.token),
            ),
            (Some(Token::Identifier(_)), Some(Token::LeftParenthesis))
        )
    }

    fn error(&self, message: &str) -> CompileError {
        let location = self
            .tokens
            .get(self.position)
            .or_else(|| self.tokens.last())
            .map(|token| token.location.clone());

        CompileError::new(ErrorKind::Parse, message, location)
    }
}
