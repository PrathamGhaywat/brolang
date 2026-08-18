use crate::ast::{BinOp, Expr, Program, Stmt, UnOp};
use crate::error::{BrolangError, Result};
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos + 1)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_is(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(kind)
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        if !matches!(tok.kind, TokenKind::Eof) {
            self.pos += 1;
        }
        tok
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current().kind) == std::mem::discriminant(kind)
    }

    fn check_eof(&self) -> bool {
        matches!(self.current().kind, TokenKind::Eof)
    }

    fn expect(&mut self, kind: &TokenKind) -> Result<Token> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            Err(self.eof_or(
                "unexpected token",
                &format!(
                    "expected {}, got {}",
                    kind_desc(kind),
                    self.current().describe()
                ),
            ))
        }
    }

    fn eof_or(&self, joke: &str, note: &str) -> BrolangError {
        if self.check_eof() {
            BrolangError::parse(
                self.current().line,
                self.current().col,
                joke,
                "unexpected end of file",
            )
        } else {
            BrolangError::parse(self.current().line, self.current().col, joke, note)
        }
    }

    fn err(&self, joke: &str, note: &str) -> BrolangError {
        BrolangError::parse(self.current().line, self.current().col, joke, note)
    }

    fn expect_bro(&mut self) -> Result<()> {
        if self.check(&TokenKind::Bro) {
            self.advance();
            Ok(())
        } else {
            Err(self.eof_or(
                "You really forgot your bro?",
                &format!("expected 'bro', got {}", self.current().describe()),
            ))
        }
    }

    pub fn parse_program(mut self) -> Result<Program> {
        let mut stmts = Vec::new();
        while !self.check_eof() {
            stmts.push(self.parse_statement()?);
        }
        Ok(Program { stmts })
    }

    fn parse_statement(&mut self) -> Result<Stmt> {
        let tok = self.current().clone();
        match tok.kind {
            TokenKind::Sigma => {
                let sig = self.advance();
                let name_tok = self.expect_ident_name("sigma")?;
                self.expect(&TokenKind::Assign).map_err(|_| {
                    self.err(
                        "That sigma is cooked.",
                        &format!("expected '=' after variable name '{}'", name_tok.lexeme),
                    )
                })?;
                let value = self.parse_expr()?;
                self.expect_bro()?;
                Ok(Stmt::VarDecl {
                    name: name_tok.lexeme,
                    value,
                    line: sig.line,
                    col: sig.col,
                })
            }
            TokenKind::Rizz if self.peek_is(&TokenKind::LParen) => {
                let expr = self.parse_expr()?;
                let line = expr.line();
                let col = expr.col();
                self.expect_bro()?;
                Ok(Stmt::ExprStmt { expr, line, col })
            }
            TokenKind::Rizz => {
                let rizz = self.advance();
                let name_tok = self.expect_ident_name("rizz")?;
                self.expect(&TokenKind::LParen).map_err(|_| {
                    self.err(
                        "Rizz failed to rizz.",
                        &format!("expected '(' after function name '{}'", name_tok.lexeme),
                    )
                })?;
                let mut params = Vec::new();
                if !self.check(&TokenKind::RParen) {
                    loop {
                        let p = self.expect_ident_name("parameter")?;
                        params.push(p.lexeme);
                        if self.check(&TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RParen).map_err(|_| {
                    self.err(
                        "Rizz overflowed the rizzler.",
                        "expected ')' to close the parameter list",
                    )
                })?;
                self.expect_bro()?;
                let body = self.parse_block()?;
                self.expect(&TokenKind::End).map_err(|_| {
                    self.eof_or(
                        "Bro never finished his rizz.",
                        &format!("expected 'end' to close function '{}'", name_tok.lexeme),
                    )
                })?;
                self.expect_bro()?;
                Ok(Stmt::FuncDecl {
                    name: name_tok.lexeme,
                    params,
                    body,
                    line: rizz.line,
                    col: rizz.col,
                })
            }
            TokenKind::Gyatt => {
                let gy = self.advance();
                let value = if self.check(&TokenKind::Bro) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect_bro()?;
                Ok(Stmt::Return {
                    value,
                    line: gy.line,
                    col: gy.col,
                })
            }
            TokenKind::Skibidi => {
                let sk = self.advance();
                let cond = self.parse_expr()?;
                self.expect_bro()?;
                let body = self.parse_block()?;
                self.expect(&TokenKind::End).map_err(|_| {
                    self.eof_or(
                        "That loop fell off.",
                        "expected 'end' to close the skibidi loop",
                    )
                })?;
                self.expect_bro()?;
                Ok(Stmt::While {
                    cond,
                    body,
                    line: sk.line,
                    col: sk.col,
                })
            }
            TokenKind::If => {
                let if_tok = self.advance();
                let cond = self.parse_expr()?;
                self.expect_bro()?;
                let then_block = self.parse_block()?;
                let else_block = if self.check(&TokenKind::Else) {
                    self.advance();
                    self.expect_bro()?;
                    Some(self.parse_block()?)
                } else {
                    None
                };
                self.expect(&TokenKind::End).map_err(|_| {
                    self.eof_or(
                        "Bro forgot to close the if.",
                        "expected 'end' to close the if block",
                    )
                })?;
                self.expect_bro()?;
                Ok(Stmt::If {
                    cond,
                    then_block,
                    else_block,
                    line: if_tok.line,
                    col: if_tok.col,
                })
            }
            TokenKind::Ident(_) => {
                let name = tok.lexeme.clone();
                let line = tok.line;
                let col = tok.col;
                if self.peek_is(&TokenKind::Assign) {
                    self.advance();
                    self.advance();
                    let value = self.parse_expr()?;
                    self.expect_bro()?;
                    Ok(Stmt::Assign {
                        name,
                        value,
                        line,
                        col,
                    })
                } else {
                    let expr = self.parse_expr()?;
                    self.expect_bro()?;
                    Ok(Stmt::ExprStmt { expr, line, col })
                }
            }
            _ => {
                let expr = self.parse_expr()?;
                let line = expr.line();
                let col = expr.col();
                self.expect_bro()?;
                Ok(Stmt::ExprStmt { expr, line, col })
            }
        }
    }

    fn expect_ident_name(&mut self, ctx: &str) -> Result<Token> {
        match self.current().kind {
            TokenKind::Ident(_) => Ok(self.advance()),
            _ => Err(self.eof_or(
                "That identifier is so over.",
                &format!(
                    "expected an identifier for {ctx}, got {}",
                    self.current().describe()
                ),
            )),
        }
    }

    /// Statements until `else` or `end`.
    fn parse_block(&mut self) -> Result<Vec<Stmt>> {
        let mut stmts = Vec::new();
        while !self.check_eof() && !self.check(&TokenKind::Else) && !self.check(&TokenKind::End) {
            stmts.push(self.parse_statement()?);
        }
        Ok(stmts)
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr> {
        let mut left = self.parse_and()?;
        while self.check(&TokenKind::Or) {
            let op_tok = self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinOp::Or,
                right: Box::new(right),
                line: op_tok.line,
                col: op_tok.col,
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr> {
        let mut left = self.parse_equality()?;
        while self.check(&TokenKind::And) {
            let op_tok = self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinOp::And,
                right: Box::new(right),
                line: op_tok.line,
                col: op_tok.col,
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Eq => BinOp::Eq,
                TokenKind::NotEq => BinOp::NotEq,
                _ => break,
            };
            let op_tok = self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
                line: op_tok.line,
                col: op_tok.col,
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Gte => BinOp::Gte,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Lte => BinOp::Lte,
                _ => break,
            };
            let op_tok = self.advance();
            let right = self.parse_additive()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
                line: op_tok.line,
                col: op_tok.col,
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            let op_tok = self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
                line: op_tok.line,
                col: op_tok.col,
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            let op_tok = self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
                line: op_tok.line,
                col: op_tok.col,
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        let tok = self.current().clone();
        match tok.kind {
            TokenKind::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnOp::Neg,
                    expr: Box::new(expr),
                    line: tok.line,
                    col: tok.col,
                })
            }
            TokenKind::Bruh => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnOp::Not,
                    expr: Box::new(expr),
                    line: tok.line,
                    col: tok.col,
                })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr> {
        let tok = self.current().clone();
        match tok.kind {
            TokenKind::Number(n) => {
                self.advance();
                Ok(Expr::Number(n, tok.line, tok.col))
            }
            TokenKind::Str(s) => {
                self.advance();
                Ok(Expr::Str(s, tok.line, tok.col))
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Bool(true, tok.line, tok.col))
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Bool(false, tok.line, tok.col))
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expr::Null(tok.line, tok.col))
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen).map_err(|_| {
                    self.err("Bro opened a paren and never closed it.", "expected ')'")
                })?;
                Ok(expr)
            }
            TokenKind::LBracket => {
                self.advance();
                let mut elems = Vec::new();
                if !self.check(&TokenKind::RBracket) {
                    loop {
                        elems.push(self.parse_expr()?);
                        if self.check(&TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RBracket).map_err(|_| {
                    self.err(
                        "That array is a basement dweller.",
                        "expected ']' to close the array",
                    )
                })?;
                Ok(Expr::Array(elems, tok.line, tok.col))
            }
            TokenKind::Ident(_) => {
                let name = tok.lexeme.clone();
                let line = tok.line;
                let col = tok.col;
                self.advance();
                if self.check(&TokenKind::LParen) {
                    self.parse_call_rest(name, line, col)
                } else {
                    Ok(Expr::Ident(name, line, col))
                }
            }
            TokenKind::Rizz => {
                let line = tok.line;
                let col = tok.col;
                self.advance();
                if self.check(&TokenKind::LParen) {
                    self.parse_call_rest("rizz".to_string(), line, col)
                } else {
                    Err(self.eof_or(
                        "Rizz was not rizzing.",
                        &format!(
                            "expected '(' after 'rizz', got {}",
                            self.current().describe()
                        ),
                    ))
                }
            }
            _ => Err(self.eof_or(
                "What the skibidi are you doing?",
                &format!("expected an expression, got {}", self.current().describe()),
            )),
        }
    }

    fn parse_call_rest(&mut self, callee: String, line: usize, col: usize) -> Result<Expr> {
        self.advance(); // '('
        let mut args = Vec::new();
        if !self.check(&TokenKind::RParen) {
            loop {
                args.push(self.parse_expr()?);
                if self.check(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen).map_err(|_| {
            self.err(
                "Call ended mid-glaze.",
                "expected ')' after function arguments",
            )
        })?;
        Ok(Expr::Call {
            callee,
            args,
            line,
            col,
        })
    }
}

fn kind_desc(kind: &TokenKind) -> String {
    Token::new(kind.clone(), 0, 0, "").describe()
}

pub fn parse(tokens: Vec<Token>) -> Result<Program> {
    Parser::new(tokens).parse_program()
}

pub fn parse_source(src: &str) -> Result<Program> {
    let tokens = crate::lexer::tokenize(src)?;
    parse(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{BinOp, Stmt};

    fn program(src: &str) -> Program {
        parse_source(src).unwrap()
    }

    #[test]
    fn parses_var_decl() {
        let p = program("sigma x = 10 bro");
        assert_eq!(p.stmts.len(), 1);
        assert!(matches!(
            &p.stmts[0],
            Stmt::VarDecl { name, value: Expr::Number(10.0, _, _), .. } if name == "x"
        ));
    }

    #[test]
    fn parses_assignment() {
        let p = program("sigma x = 1 bro x = x + 1 bro");
        assert_eq!(p.stmts.len(), 2);
        assert!(matches!(&p.stmts[1], Stmt::Assign { name, .. } if name == "x"));
    }

    #[test]
    fn parses_function() {
        let p = program("rizz add(a, b) bro gyatt a + b bro end bro");
        assert_eq!(p.stmts.len(), 1);
        match &p.stmts[0] {
            Stmt::FuncDecl {
                name, params, body, ..
            } => {
                assert_eq!(name, "add");
                assert_eq!(params, &vec!["a".to_string(), "b".to_string()]);
                assert_eq!(body.len(), 1);
            }
            other => panic!("expected func decl, got {:?}", other),
        }
    }

    #[test]
    fn parses_if_else() {
        let p = program("if x > 0 bro print(\"pos\") bro else bro print(\"neg\") bro end bro");
        assert_eq!(p.stmts.len(), 1);
        match &p.stmts[0] {
            Stmt::If {
                cond,
                then_block,
                else_block,
                ..
            } => {
                assert!(matches!(cond, Expr::Binary { op: BinOp::Gt, .. }));
                assert_eq!(then_block.len(), 1);
                assert_eq!(else_block.as_ref().unwrap().len(), 1);
            }
            other => panic!("expected if, got {:?}", other),
        }
    }

    #[test]
    fn parses_while() {
        let p = program("skibidi x > 0 bro x = x - 1 bro end bro");
        assert_eq!(p.stmts.len(), 1);
        assert!(matches!(&p.stmts[0], Stmt::While { .. }));
    }

    #[test]
    fn operator_precedence() {
        let p = program("sigma x = 1 + 2 * 3 bro");
        match &p.stmts[0] {
            Stmt::VarDecl {
                value:
                    Expr::Binary {
                        left,
                        op: BinOp::Add,
                        right,
                        ..
                    },
                ..
            } => {
                assert!(matches!(**left, Expr::Number(1.0, _, _)));
                assert!(matches!(**right, Expr::Binary { op: BinOp::Mul, .. }));
            }
            other => panic!("expected binary add, got {:?}", other),
        }
    }

    #[test]
    fn bruh_is_prefix_not() {
        let p = program("sigma x = bruh true bro");
        match &p.stmts[0] {
            Stmt::VarDecl {
                value:
                    Expr::Unary {
                        op: UnOp::Not,
                        expr,
                        ..
                    },
                ..
            } => {
                assert!(matches!(**expr, Expr::Bool(true, _, _)));
            }
            other => panic!("expected unary not, got {:?}", other),
        }
    }

    #[test]
    fn parses_arrays() {
        let p = program("sigma a = [1, 2, 3] bro");
        match &p.stmts[0] {
            Stmt::VarDecl {
                value: Expr::Array(elems, _, _),
                ..
            } => assert_eq!(elems.len(), 3),
            other => panic!("expected array, got {:?}", other),
        }
    }

    #[test]
    fn nested_blocks() {
        let p = program("skibidi true bro if x == 1 bro sigma y = 2 bro end bro end bro");
        match &p.stmts[0] {
            Stmt::While { body, .. } => assert_eq!(body.len(), 1),
            other => panic!("expected while, got {:?}", other),
        }
    }

    #[test]
    fn call_in_statement() {
        let p = program("print(mog(10, 20)) bro");
        assert!(
            matches!(&p.stmts[0], Stmt::ExprStmt { expr: Expr::Call { callee, .. }, .. } if callee == "print")
        );
    }

    #[test]
    fn rizz_builtin_call_is_not_a_func_decl() {
        let p = program("print(rizz(10)) bro");
        assert!(matches!(
            &p.stmts[0],
            Stmt::ExprStmt { expr: Expr::Call { callee, .. }, .. } if callee == "print"
        ));
    }

    #[test]
    fn missing_bro_errors() {
        let err = parse_source("sigma x = 10").unwrap_err();
        assert!(err.joke.contains("bro"), "joke was: {}", err.joke);
        assert_eq!(err.line, 1);
    }

    #[test]
    fn unterminated_function_errors_at_eof() {
        let err = parse_source("rizz f() bro gyatt 1 bro").unwrap_err();
        assert!(err.note.contains("end of file"));
    }

    #[test]
    fn unexpected_token_errors() {
        let err = parse_source("sigma = 5 bro").unwrap_err();
        assert_eq!(err.kind, crate::error::ErrorKind::Parse);
    }

    #[test]
    fn multiple_statements() {
        let p = program("sigma a = 1 bro sigma b = 2 bro sigma c = a + b bro");
        assert_eq!(p.stmts.len(), 3);
    }
}
