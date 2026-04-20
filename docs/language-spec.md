# Sweat Language Specification

## Basic Syntax

### Variables
\`\`\`sweat
let x = 42;
let name = "Sweat";
\`\`\`

### Functions
\`\`\`sweat
fn add(a, b) {
    return a + b;
}
\`\`\`

### Control Flow
\`\`\`sweat
if x > 0 { print("positive"); }
while x < 100 { x = x + 1; }
\`\`\`

## Operators

- Arithmetic: `+`, `-`, `*`, `/`
- Comparison: `==`, `!=`, `<`, `<=`, `>`, `>=`
