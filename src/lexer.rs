use crate::error::{BrolangError, Result};
use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Lexer {
            src: src.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn peek2(&self) -> Option<u8> {
        self.src.get(self.pos + 1).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.pos += 1;
        if c == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn err(&self, joke: impl Into<String>, note: impl Into<String>) -> BrolangError {
        BrolangError::lex(self.line, self.col, joke, note)
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' {
                self.bump();
            } else {
                break;
            }
        }
    }

    /// `brainrot`, `//`, and `#` all start comments that run to end of line.
    fn skip_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == b'\n' {
                break;
            }
            self.bump();
        }
    }

    fn lex_number(&mut self) -> Result<Token> {
        let start = self.pos;
        let start_line = self.line;
        let start_col = self.col;
        let mut dot_seen = false;

        while let Some(c) = self.peek() {
            match c {
                b'0'..=b'9' | b'_' => {
                    self.bump();
                }
                b'.' if !dot_seen => {
                    dot_seen = true;
                    self.bump();
                }
                _ => break,
            }
        }

        let raw = &self.src[start..self.pos];
        let text = String::from_utf8_lossy(raw);
        let cleaned: String = text.chars().filter(|&ch| ch != '_').collect();

        match cleaned.parse::<f64>() {
            Ok(value) => Ok(Token::new(
                TokenKind::Number(value),
                start_line,
                start_col,
                text.into_owned(),
            )),
            Err(_) => Err(self.err(
                "That number is delulu.",
                format!("could not parse '{}' as a number", cleaned),
            )),
        }
    }

    fn lex_string(&mut self) -> Result<Token> {
        let start_line = self.line;
        let start_col = self.col;
        self.bump(); // opening quote
        let mut out = String::new();

        loop {
            let Some(c) = self.bump() else {
                return Err(self.err(
                    "Bro left the string hanging.",
                    "unterminated string literal",
                ));
            };
            match c {
                b'"' => break,
                b'\\' => {
                    let esc = self.bump().ok_or_else(|| {
                        self.err(
                            "Bro left the string hanging.",
                            "unterminated escape sequence",
                        )
                    })?;
                    match esc {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        other => {
                            out.push('\\');
                            out.push(other as char);
                        }
                    }
                }
                other => out.push(other as char),
            }
        }

        Ok(Token::new(TokenKind::Str(out), start_line, start_col, ""))
    }

    fn keyword(ident: &str) -> Option<TokenKind> {
        Some(match ident {
            "sigma" => TokenKind::Sigma,
            "rizz" => TokenKind::Rizz,
            "gyatt" => TokenKind::Gyatt,
            "skibidi" => TokenKind::Skibidi,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "end" => TokenKind::End,
            "bro" => TokenKind::Bro,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "bruh" => TokenKind::Bruh,
            "brainrot" => TokenKind::Brainrot,
            "null" => TokenKind::Null,
            "true" | "based" | "no_cap" | "bet" => TokenKind::True,
            "false" | "cringe" | "cap" => TokenKind::False,
            "W" => TokenKind::True,
            "L" => TokenKind::False,
            _ => return None,
        })
    }

    fn lex_ident(&mut self) -> Result<Token> {
        let start = self.pos;
        let start_line = self.line;
        let start_col = self.col;
        self.bump(); // first char

        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == b'_' {
                self.bump();
            } else {
                break;
            }
        }

        let text = String::from_utf8_lossy(&self.src[start..self.pos]).into_owned();

        match Self::keyword(&text) {
            Some(kind) => {
                // brainrot starts a comment and eats the rest of the line.
                if matches!(kind, TokenKind::Brainrot) {
                    self.skip_comment();
                    self.next_token()
                } else {
                    Ok(Token::new(kind, start_line, start_col, text))
                }
            }
            None => Ok(Token::new(
                TokenKind::Ident(text.clone()),
                start_line,
                start_col,
                text,
            )),
        }
    }

    pub fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        let Some(c) = self.peek() else {
            return Ok(Token::new(TokenKind::Eof, self.line, self.col, ""));
        };

        let line = self.line;
        let col = self.col;

        match c {
            b'0'..=b'9' | b'_' => self.lex_number(),
            b'.' if self.peek2().is_some_and(|d| d.is_ascii_digit()) => self.lex_number(),
            b'"' => self.lex_string(),
            b'/' if self.peek2() == Some(b'/') => {
                self.bump();
                self.bump();
                self.skip_comment();
                self.next_token()
            }
            b'#' => {
                self.bump();
                self.skip_comment();
                self.next_token()
            }
            b'+' => {
                self.bump();
                Ok(Token::new(TokenKind::Plus, line, col, "+"))
            }
            b'-' => {
                self.bump();
                Ok(Token::new(TokenKind::Minus, line, col, "-"))
            }
            b'*' => {
                self.bump();
                Ok(Token::new(TokenKind::Star, line, col, "*"))
            }
            b'/' => {
                self.bump();
                Ok(Token::new(TokenKind::Slash, line, col, "/"))
            }
            b'%' => {
                self.bump();
                Ok(Token::new(TokenKind::Percent, line, col, "%"))
            }
            b'!' => {
                self.bump();
                if self.peek() == Some(b'=') {
                    self.bump();
                    Ok(Token::new(TokenKind::NotEq, line, col, "!="))
                } else {
                    Err(self.err(
                        "Bruh, use 'bruh' for that.",
                        "bare '!' is not an operator; try the 'bruh' keyword",
                    ))
                }
            }
            b'=' => {
                self.bump();
                if self.peek() == Some(b'=') {
                    self.bump();
                    Ok(Token::new(TokenKind::Eq, line, col, "=="))
                } else {
                    Ok(Token::new(TokenKind::Assign, line, col, "="))
                }
            }
            b'>' => {
                self.bump();
                if self.peek() == Some(b'=') {
                    self.bump();
                    Ok(Token::new(TokenKind::Gte, line, col, ">="))
                } else {
                    Ok(Token::new(TokenKind::Gt, line, col, ">"))
                }
            }
            b'<' => {
                self.bump();
                if self.peek() == Some(b'=') {
                    self.bump();
                    Ok(Token::new(TokenKind::Lte, line, col, "<="))
                } else {
                    Ok(Token::new(TokenKind::Lt, line, col, "<"))
                }
            }
            b'(' => {
                self.bump();
                Ok(Token::new(TokenKind::LParen, line, col, "("))
            }
            b')' => {
                self.bump();
                Ok(Token::new(TokenKind::RParen, line, col, ")"))
            }
            b'[' => {
                self.bump();
                Ok(Token::new(TokenKind::LBracket, line, col, "["))
            }
            b']' => {
                self.bump();
                Ok(Token::new(TokenKind::RBracket, line, col, "]"))
            }
            b',' => {
                self.bump();
                Ok(Token::new(TokenKind::Comma, line, col, ","))
            }
            other if other.is_ascii_alphabetic() => self.lex_ident(),
            other => Err(self.err(
                "What the skibidi is that?",
                format!("unexpected character '{}'", other as char),
            )),
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token()?;
            let done = matches!(tok.kind, TokenKind::Eof);
            tokens.push(tok);
            if done {
                break;
            }
        }
        Ok(tokens)
    }
}

/// Convenience wrapper so callers don't have to deal with `Lexer` directly.
pub fn tokenize(src: &str) -> Result<Vec<Token>> {
    Lexer::new(src).tokenize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src)
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .filter(|k| !matches!(k, TokenKind::Eof))
            .collect()
    }

    #[test]
    fn lexes_number_literals() {
        let toks = kinds("1 2.5 6_7 100.0 0.5");
        assert_eq!(
            toks,
            vec![
                TokenKind::Number(1.0),
                TokenKind::Number(2.5),
                TokenKind::Number(67.0),
                TokenKind::Number(100.0),
                TokenKind::Number(0.5),
            ]
        );
    }

    #[test]
    fn six_seven_literal_is_sixty_seven() {
        let toks = tokenize("6_7").unwrap();
        assert_eq!(toks[0].kind, TokenKind::Number(67.0));
        assert_eq!(toks[0].lexeme, "6_7");
    }

    #[test]
    fn lexes_strings_with_escapes() {
        let toks = tokenize("\"a\\nb\\\"c\"").unwrap();
        assert_eq!(toks[0].kind, TokenKind::Str("a\nb\"c".to_string()));
    }

    #[test]
    fn lexes_brainrot_comments() {
        let toks =
            tokenize("sigma x = 1 bro brainrot this is a comment bro\nprint(x) bro").unwrap();
        let kinds: Vec<_> = toks.iter().map(|t| t.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Sigma,
                TokenKind::Ident("x".into()),
                TokenKind::Assign,
                TokenKind::Number(1.0),
                TokenKind::Bro,
                TokenKind::Ident("print".into()),
                TokenKind::LParen,
                TokenKind::Ident("x".into()),
                TokenKind::RParen,
                TokenKind::Bro,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_normal_comments() {
        let toks = tokenize("// hello\n# world\nsigma x = 2 bro").unwrap();
        let kinds: Vec<_> = toks.iter().map(|t| t.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Sigma,
                TokenKind::Ident("x".into()),
                TokenKind::Assign,
                TokenKind::Number(2.0),
                TokenKind::Bro,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn keywords_map_to_boolean_literals() {
        let toks = tokenize("based no_cap bet cap cringe L W true false").unwrap();
        let kinds: Vec<_> = toks.iter().map(|t| t.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::True,
                TokenKind::True,
                TokenKind::True,
                TokenKind::False,
                TokenKind::False,
                TokenKind::False,
                TokenKind::True,
                TokenKind::True,
                TokenKind::False,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn tracks_positions() {
        let toks = tokenize("sigma\n  x = 1 bro").unwrap();
        assert_eq!((toks[0].line, toks[0].col), (1, 1));
        assert_eq!((toks[1].line, toks[1].col), (2, 3));
        assert_eq!((toks[4].line, toks[4].col), (2, 9));
        assert_eq!((toks[5].line, toks[5].col), (2, 12));
    }

    #[test]
    fn reports_unterminated_string() {
        let err = tokenize("\"no end").unwrap_err();
        assert_eq!(err.kind, ErrorKind::Lex);
        assert!(err.joke.contains("hanging"));
    }

    #[test]
    fn reports_bare_bang() {
        let err = tokenize("x ! y").unwrap_err();
        assert_eq!(err.kind, ErrorKind::Lex);
        assert!(err.joke.contains("bruh"));
    }

    #[test]
    fn brainrot_is_not_an_identifier() {
        let toks = tokenize("brainrot_maxxing = 1 bro").unwrap();
        let kinds: Vec<_> = toks.iter().map(|t| t.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Ident("brainrot_maxxing".into()),
                TokenKind::Assign,
                TokenKind::Number(1.0),
                TokenKind::Bro,
                TokenKind::Eof,
            ]
        );
    }
}
