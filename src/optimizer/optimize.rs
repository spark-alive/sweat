use crate::parser::ast::AstNode;

pub struct Optimizer;

impl Optimizer {
    pub fn new() -> Self {
        Optimizer
    }

    pub fn optimize(&self, ast: &AstNode) -> Result<AstNode, String> {
        Ok(ast.clone())
    }
}
