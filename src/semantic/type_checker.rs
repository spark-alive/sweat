use crate::parser::ast::{AstNode, Expression, Statement};
use super::symbol_table::SymbolTable;

pub struct TypeChecker {
    symbol_table: SymbolTable,
}

impl TypeChecker {
    pub fn new() -> Self {
        TypeChecker { symbol_table: SymbolTable::new() }
    }

    pub fn check(&mut self, ast: &AstNode) -> Result<(), String> {
        match ast {
            AstNode::Program(statements) => {
                for stmt in statements {
                    self.check_statement(stmt)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn check_statement(&mut self, stmt: &Statement) -> Result<(), String> {
        match stmt {
            Statement::Let { name, expr } => { self.check_expression(expr)?; Ok(()) }
            Statement::FunctionDef { name, params, body } => {
                self.symbol_table.enter_scope();
                for param in params {}
                for stmt in body { self.check_statement(stmt)?; }
                self.symbol_table.exit_scope();
                Ok(())
            }
            Statement::If { condition, then_body, else_body } => {
                self.check_expression(condition)?;
                for stmt in then_body { self.check_statement(stmt)?; }
                if let Some(else_stmts) = else_body {
                    for stmt in else_stmts { self.check_statement(stmt)?; }
                }
                Ok(())
            }
            Statement::While { condition, body } => {
                self.check_expression(condition)?;
                for stmt in body { self.check_statement(stmt)?; }
                Ok(())
            }
            Statement::Return(expr) => { if let Some(e) = expr { self.check_expression(e)?; } Ok(()) }
            Statement::Expression(expr) => self.check_expression(expr),
        }
    }

    fn check_expression(&mut self, expr: &Expression) -> Result<(), String> {
        match expr {
            Expression::BinaryOp { left, op, right } => {
                self.check_expression(left)?;
                self.check_expression(right)?;
                Ok(())
            }
            Expression::Call { name, args } => {
                for arg in args { self.check_expression(arg)?; }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
