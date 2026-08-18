#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
    pub lexeme: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals
    Number(f64),
    Str(String),
    Ident(String),

    // Keywords
    Sigma,
    Rizz,
    Gyatt,
    Skibidi,
    If,
    Else,
    End,
    Bro,
    And,
    Or,
    Bruh,
    Brainrot,
    Null,

    // Boolean literals
    True,
    False,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    Eq,
    NotEq,
    Gt,
    Gte,
    Lt,
    Lte,
    Assign,

    // Delimiters
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,

    Eof,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize, col: usize, lexeme: impl Into<String>) -> Self {
        Token {
            kind,
            line,
            col,
            lexeme: lexeme.into(),
        }
    }

    /// Human-readable description of the token kind, used in error messages.
    pub fn describe(&self) -> String {
        match &self.kind {
            TokenKind::Number(_) => format!("number '{}'", self.lexeme),
            TokenKind::Str(_) => format!("string \"{}\"", self.lexeme),
            TokenKind::Ident(_) => format!("identifier '{}'", self.lexeme),
            TokenKind::Sigma => "'sigma'".to_string(),
            TokenKind::Rizz => "'rizz'".to_string(),
            TokenKind::Gyatt => "'gyatt'".to_string(),
            TokenKind::Skibidi => "'skibidi'".to_string(),
            TokenKind::If => "'if'".to_string(),
            TokenKind::Else => "'else'".to_string(),
            TokenKind::End => "'end'".to_string(),
            TokenKind::Bro => "'bro'".to_string(),
            TokenKind::And => "'and'".to_string(),
            TokenKind::Or => "'or'".to_string(),
            TokenKind::Bruh => "'bruh'".to_string(),
            TokenKind::Brainrot => "'brainrot'".to_string(),
            TokenKind::Null => "'null'".to_string(),
            TokenKind::True => "'true'".to_string(),
            TokenKind::False => "'false'".to_string(),
            TokenKind::Plus => "'+'".to_string(),
            TokenKind::Minus => "'-'".to_string(),
            TokenKind::Star => "'*'".to_string(),
            TokenKind::Slash => "'/'".to_string(),
            TokenKind::Percent => "'%'".to_string(),
            TokenKind::Bang => "'!'".to_string(),
            TokenKind::Eq => "'=='".to_string(),
            TokenKind::NotEq => "'!='".to_string(),
            TokenKind::Gt => "'>'".to_string(),
            TokenKind::Gte => "'>='".to_string(),
            TokenKind::Lt => "'<'".to_string(),
            TokenKind::Lte => "'<='".to_string(),
            TokenKind::Assign => "'='".to_string(),
            TokenKind::LParen => "'('".to_string(),
            TokenKind::RParen => "')'".to_string(),
            TokenKind::LBracket => "'['".to_string(),
            TokenKind::RBracket => "']'".to_string(),
            TokenKind::Comma => "','".to_string(),
            TokenKind::Eof => "end of file".to_string(),
        }
    }
}
