use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Lex,
    Parse,
    Runtime,
}

impl ErrorKind {
    fn label(self) -> &'static str {
        match self {
            ErrorKind::Lex => "LEX ERROR",
            ErrorKind::Parse => "PARSE ERROR",
            ErrorKind::Runtime => "RUNTIME ERROR",
        }
    }
}

/// A Brolang error: technically useful, terminally online.
#[derive(Debug, Clone, PartialEq)]
pub struct BrolangError {
    pub kind: ErrorKind,
    pub line: usize,
    pub col: usize,
    /// The funny headline.
    pub joke: String,
    /// The technically useful explanation.
    pub note: String,
}

impl BrolangError {
    pub fn new(
        kind: ErrorKind,
        line: usize,
        col: usize,
        joke: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        BrolangError {
            kind,
            line,
            col,
            joke: joke.into(),
            note: note.into(),
        }
    }

    pub fn lex(line: usize, col: usize, joke: impl Into<String>, note: impl Into<String>) -> Self {
        Self::new(ErrorKind::Lex, line, col, joke, note)
    }

    pub fn parse(
        line: usize,
        col: usize,
        joke: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        Self::new(ErrorKind::Parse, line, col, joke, note)
    }

    pub fn runtime(
        line: usize,
        col: usize,
        joke: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        Self::new(ErrorKind::Runtime, line, col, joke, note)
    }
}

impl fmt::Display for BrolangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}\n  at line {}, column {}\n  {}",
            self.kind.label(),
            self.joke,
            self.line,
            self.col,
            self.note
        )
    }
}

impl std::error::Error for BrolangError {}

pub type Result<T> = std::result::Result<T, BrolangError>;
