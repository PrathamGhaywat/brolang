use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    VarDecl {
        name: String,
        value: Expr,
        line: usize,
        col: usize,
    },
    Assign {
        name: String,
        value: Expr,
        line: usize,
        col: usize,
    },
    FuncDecl {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
        line: usize,
        col: usize,
    },
    Return {
        value: Option<Expr>,
        line: usize,
        col: usize,
    },
    If {
        cond: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>,
        line: usize,
        col: usize,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        line: usize,
        col: usize,
    },
    ExprStmt {
        expr: Expr,
        line: usize,
        col: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Gt,
    Gte,
    Lt,
    Lte,
    And,
    Or,
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Eq => "==",
            BinOp::NotEq => "!=",
            BinOp::Gt => ">",
            BinOp::Gte => ">=",
            BinOp::Lt => "<",
            BinOp::Lte => "<=",
            BinOp::And => "and",
            BinOp::Or => "or",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

impl fmt::Display for UnOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                UnOp::Neg => "-",
                UnOp::Not => "bruh",
            }
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64, usize, usize),
    Str(String, usize, usize),
    Bool(bool, usize, usize),
    Null(usize, usize),
    Array(Vec<Expr>, usize, usize),
    Ident(String, usize, usize),
    Unary {
        op: UnOp,
        expr: Box<Expr>,
        line: usize,
        col: usize,
    },
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
        line: usize,
        col: usize,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
        line: usize,
        col: usize,
    },
}

impl Expr {
    pub fn line(&self) -> usize {
        match self {
            Expr::Number(_, l, _)
            | Expr::Str(_, l, _)
            | Expr::Bool(_, l, _)
            | Expr::Null(l, _)
            | Expr::Array(_, l, _)
            | Expr::Ident(_, l, _)
            | Expr::Unary { line: l, .. }
            | Expr::Binary { line: l, .. }
            | Expr::Call { line: l, .. } => *l,
        }
    }

    pub fn col(&self) -> usize {
        match self {
            Expr::Number(_, _, c)
            | Expr::Str(_, _, c)
            | Expr::Bool(_, _, c)
            | Expr::Null(_, c)
            | Expr::Array(_, _, c)
            | Expr::Ident(_, _, c)
            | Expr::Unary { col: c, .. }
            | Expr::Binary { col: c, .. }
            | Expr::Call { col: c, .. } => *c,
        }
    }
}
