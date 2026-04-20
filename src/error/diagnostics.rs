#[derive(Debug, Clone)]
pub enum DiagnosticLevel {
    Error, Warning, Info,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl Diagnostic {
    pub fn new(level: DiagnosticLevel, message: String, line: usize, column: usize) -> Self {
        Diagnostic { level, message, line, column }
    }

    pub fn error(message: String, line: usize, column: usize) -> Self {
        Diagnostic::new(DiagnosticLevel::Error, message, line, column)
    }

    pub fn warning(message: String, line: usize, column: usize) -> Self {
        Diagnostic::new(DiagnosticLevel::Warning, message, line, column)
    }
}

pub struct DiagnosticCollector {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticCollector {
    pub fn new() -> Self {
        DiagnosticCollector { diagnostics: Vec::new() }
    }

    pub fn add(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    pub fn report(&self) {
        for diagnostic in &self.diagnostics {
            let level_str = match diagnostic.level {
                DiagnosticLevel::Error => "error",
                DiagnosticLevel::Warning => "warning",
                DiagnosticLevel::Info => "info",
            };
            println!("{}: {}:{}:{} - {}", level_str, diagnostic.line, diagnostic.column, diagnostic.line, diagnostic.message);
        }
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| matches!(d.level, DiagnosticLevel::Error))
    }
}
