# Sweat Compiler Architecture

## Overview

The Sweat compiler is structured into several key phases:

1. **Lexical Analysis (Lexer)** - Tokenizes source code
2. **Syntax Analysis (Parser)** - Builds an Abstract Syntax Tree (AST)
3. **Semantic Analysis** - Type checking and symbol resolution
4. **Code Generation** - Produces target code
5. **Optimization** - Performs optimization passes

## Compilation Pipeline

\`\`\`
Source Code → Lexer → Parser → Semantic Analysis → Optimizer → Code Generator → Target Code
\`\`\`

## Development Roadmap

- [ ] Complete lexer
- [ ] Implement parser
- [ ] Build symbol table and type system
- [ ] Implement code generation
- [ ] Add optimization passes
- [ ] Create standard library
- [ ] Build CLI tool
