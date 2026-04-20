use crate::parser::ast::{AstNode, Expression, Statement};

pub struct CodeGenerator {
    output: String,
    indent_level: usize,
}

impl CodeGenerator {
    pub fn new() -> Self {
        CodeGenerator { output: String::new(), indent_level: 0 }
    }

    pub fn generate(&mut self, ast: &AstNode) -> Result<String, String> {
        match ast {
            AstNode::Program(statements) => {
                for stmt in statements { self.generate_statement(stmt)?; }
                Ok(self.output.clone())
            }
            _ => Err("Expected program node".to_string()),
        }
    }

    fn generate_statement(&mut self, stmt: &Statement) -> Result<(), String> {
        match stmt {
            Statement::Let { name, expr } => {
                self.emit_line(&format!("let {} = ", name))?;
                self.generate_expression(expr)?;
                self.output.push_str(";\n");
                Ok(())
            }
            Statement::FunctionDef { name, params, body } => {
                self.emit_line(&format!("fn {}({}) {{\n", name, params.join(", ")))?;
                self.indent_level += 1;
                for stmt in body { self.generate_statement(stmt)?; }
                self.indent_level -= 1;
                self.emit_line("}\n")?;
                Ok(())
            }
            Statement::Return(expr) => {
                self.emit("return")?;
                if let Some(e) = expr { self.output.push(' '); self.generate_expression(e)?; }
                self.output.push_str(";\n");
                Ok(())
            }
            Statement::Expression(expr) => {
                self.emit_line("")?;
                self.generate_expression(expr)?;
                self.output.push_str(";\n");
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn generate_expression(&mut self, expr: &Expression) -> Result<(), String> {
        match expr {
            Expression::Integer(n) => { self.output.push_str(&n.to_string()); Ok(()) }
            Expression::Float(f) => { self.output.push_str(&f.to_string()); Ok(()) }
            Expression::String(s) => { self.output.push('"'); self.output.push_str(s); self.output.push('"'); Ok(()) }
            Expression::Identifier(name) => { self.output.push_str(name); Ok(()) }
            Expression::BinaryOp { left, op, right } => {
                self.output.push('(');
                self.generate_expression(left)?;
                self.output.push(' ');
                self.output.push_str(op);
                self.output.push(' ');
                self.generate_expression(right)?;
                self.output.push(')');
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn emit(&mut self, text: &str) -> Result<(), String> {
        self.output.push_str(text);
        Ok(())
    }

    fn emit_line(&mut self, text: &str) -> Result<(), String> {
        for _ in 0..self.indent_level { self.output.push_str("    "); }
        self.output.push_str(text);
        Ok(())
    }
}
