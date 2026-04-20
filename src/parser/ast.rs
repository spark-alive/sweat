#[derive(Debug, Clone)]
pub enum AstNode {
    Program(Vec<Statement>),
    Expression(Expression),
    Statement(Statement),
}

#[derive(Debug, Clone)]
pub enum Statement {
    Let { name: String, expr: Expression },
    FunctionDef { name: String, params: Vec<String>, body: Vec<Statement> },
    If { condition: Expression, then_body: Vec<Statement>, else_body: Option<Vec<Statement>> },
    While { condition: Expression, body: Vec<Statement> },
    Return(Option<Expression>),
    Expression(Expression),
}

#[derive(Debug, Clone)]
pub enum Expression {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Identifier(String),
    BinaryOp { left: Box<Expression>, op: String, right: Box<Expression> },
    UnaryOp { op: String, expr: Box<Expression> },
    Call { name: String, args: Vec<Expression> },
    Array(Vec<Expression>),
    Index { expr: Box<Expression>, index: Box<Expression> },
}
