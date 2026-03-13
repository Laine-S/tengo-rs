# tengo-rs

A Rust implementation of the [Tengo](https://github.com/nicholasgasior/tengo) scripting language — a fast, secure, embeddable scripting language written in pure Rust.

## Features

- **Full Tengo language compatibility** — supports all Tengo syntax including variables, functions, closures, arrays, maps, for-in loops, modules, and more
- **Embeddable** — easily embed as a scripting engine in Rust applications via the `Script` API
- **Interactive REPL** — built-in REPL with line editing support (rustyline)
- **Standard library** — 10 built-in modules: `fmt`, `math`, `text`, `times`, `rand`, `json`, `base64`, `hex`, `os`, `enum`
- **Secure sandbox** — configurable resource limits (max allocations, max constants)
- **Optimized VM** — stack-based bytecode virtual machine with 49 opcodes
- **Performance optimizations**:
  - `Rc` (non-atomic reference counting) for single-threaded VM
  - `Rc<RefCell>` for lightweight closure variable capture
  - Specialized `AppendLocal`/`AppendGlobal` opcodes for in-place array append
  - Tail call optimization (TCO) preventing stack overflow on tail-recursive calls
- **Small binary** — ~1.9 MB release build (vs Go's ~5.0 MB)

## Installation

### From source

```bash
git clone https://github.com/peeweep/tengo-rs.git
cd tengo-rs
cargo build --release
```

The binary will be at `target/release/tengo-rs`.

### As a library

Add to your `Cargo.toml`:

```toml
[dependencies]
tengo-rs = { git = "https://github.com/peeweep/tengo-rs.git" }
```

## Usage

### CLI — Run a script

```bash
tengo-rs script.tengo
```

### CLI — REPL

```bash
tengo-rs
```

```
tengo-rs REPL v0.1.0 (Rust implementation)
Type 'exit' or Ctrl-C to quit.

>> a := 10 + 20
>> a
30
```

### CLI — Compile only

```bash
tengo-rs -o output.tgc script.tengo
```

### CLI flags

```
Usage: tengo-rs [flags] [input-file]

Flags:
  -o <output>    Compile to bytecode file
  -resolve <dir> Set module import path
  -version       Show version
  -help          Show this help
```

### Embed in Rust

```rust
use tengo_rs::{Script, object::Object};

fn main() {
    // Create and run a script
    let mut script = Script::new(b"result := a + b".to_vec());
    script.add("a", Object::Int(10));
    script.add("b", Object::Int(20));
    script.add("result", Object::Undefined);

    let mut compiled = script.compile().unwrap();
    compiled.run().unwrap();

    let result = compiled.get("result").unwrap();
    println!("result = {}", result.string_value()); // result = 30
}
```

### Evaluate expressions

```rust
use tengo_rs::{eval, object::Object};
use std::collections::HashMap;

fn main() {
    let mut params = HashMap::new();
    params.insert("x".to_string(), Object::Int(5));
    params.insert("y".to_string(), Object::Int(3));

    let result = eval("x * y + 1", params).unwrap();
    println!("{}", result.string_value()); // 16
}
```

## Language Overview

Tengo is a dynamically-typed scripting language with clean, Go-like syntax.

### Types

```go
// Integers and floats
a := 42
b := 3.14

// Strings
s := "hello, world"
s2 := `raw string`

// Booleans
t := true
f := false

// Arrays
arr := [1, 2, 3, "mixed", true]

// Maps
m := {name: "Alice", age: 30}

// Undefined
u := undefined
```

### Functions and Closures

```go
// Named function
add := func(a, b) {
    return a + b
}

// Closure
counter := func() {
    count := 0
    return func() {
        count++
        return count
    }
}
c := counter()
c() // 1
c() // 2
```

### Control Flow

```go
// If-else
if x > 10 {
    // ...
} else if x > 5 {
    // ...
} else {
    // ...
}

// Ternary
result := x > 0 ? "positive" : "non-positive"

// For loop
for i := 0; i < 10; i++ {
    // ...
}

// For-in
for key, value in {a: 1, b: 2} {
    // ...
}

// While-like
for x > 0 {
    x--
}
```

### Modules

```go
fmt := import("fmt")
math := import("math")

fmt.println("pi =", math.pi)
fmt.println("sqrt(2) =", math.sqrt(2))
```

### Error Handling

```go
result := func() {
    x := 0
    if x == 0 {
        return error("division by zero")
    }
    return 10 / x
}()

if is_error(result) {
    fmt := import("fmt")
    fmt.println("Error:", result)
}
```

## Standard Library Modules

| Module   | Description                                  |
|----------|----------------------------------------------|
| `fmt`    | Formatted output (`println`, `sprintf`, etc.) |
| `math`   | Math functions and constants (`sqrt`, `pi`, `abs`, etc.) |
| `text`   | String manipulation (`contains`, `split`, `replace`, `trim`, etc.) |
| `times`  | Date/time functions (`now`, `parse`, `format`, `sleep`, etc.) |
| `rand`   | Random number generation (`int`, `float`, `seed`, etc.) |
| `json`   | JSON encode/decode (`encode`, `decode`, `indent`) |
| `base64` | Base64 encode/decode (`encode`, `decode`) |
| `hex`    | Hex encode/decode (`encode`, `decode`) |
| `os`     | OS functions (`args`, `getenv`, `exit`, etc.) |
| `enum`   | Enum helpers (functional operations on iterables) |

### Builtin Functions

| Function    | Description                              |
|-------------|------------------------------------------|
| `len(x)`    | Length of string, array, map, or bytes   |
| `append(arr, items...)` | Append items to an array     |
| `copy(x)`   | Shallow copy of array or map             |
| `string(x)` | Convert to string                        |
| `int(x)`    | Convert to integer                       |
| `float(x)`  | Convert to float                         |
| `bool(x)`   | Convert to boolean                       |
| `char(x)`   | Convert int to character                 |
| `bytes(x)`  | Convert to bytes                         |
| `type_name(x)` | Get type name as string               |
| `is_error(x)`  | Check if value is an error            |
| `is_undefined(x)` | Check if value is undefined        |
| `is_int(x)` | Check if value is an integer             |
| `is_float(x)` | Check if value is a float              |
| `is_string(x)` | Check if value is a string            |
| `is_bool(x)` | Check if value is a boolean             |
| `is_array(x)` | Check if value is an array             |
| `is_map(x)` | Check if value is a map                  |
| `is_callable(x)` | Check if value is callable           |
| `is_bytes(x)` | Check if value is bytes                |
| `is_char(x)` | Check if value is a character           |
| `format(fmt, args...)` | Format a string (sprintf-style) |
| `print(args...)` | Print to stdout                      |
| `println(args...)` | Print to stdout with newline       |
| `range(start, stop)` | Create an integer range            |

## Benchmarks

Comparison with the original Go Tengo implementation (lower is better):

| Benchmark        | Go (ms) | Rust (ms) | Ratio  |
|------------------|---------|-----------|--------|
| Fibonacci(30)    | 155     | 243       | 1.57x  |
| Sum 1M           | 53      | 73        | 1.38x  |
| Array 10K append | 1.4     | 2.4       | 1.7x   |
| Map 10K          | 2.7     | 6.1       | 2.3x   |
| String concat 1K | 0.11    | 0.20      | 1.8x   |
| Closure 100K     | 7.1     | 13.5      | 1.9x   |

> Benchmarked on the same machine. Rust implementation is ~1.4x-2.3x slower than Go, mainly due to differences in GC strategy (Go's GC vs Rust's reference counting). The Rust version offers memory safety without a garbage collector and produces a smaller binary.

## Project Structure

```
tengo-rs/
├── src/
│   ├── lib.rs          # Public API (Script, Compiled, eval)
│   ├── main.rs         # CLI entry point and REPL
│   ├── scanner.rs      # Lexical scanner/tokenizer
│   ├── token.rs        # Token types
│   ├── ast.rs          # Abstract syntax tree definitions
│   ├── parser.rs       # Recursive descent parser
│   ├── compiler.rs     # Bytecode compiler
│   ├── opcode.rs       # Opcode definitions (49 opcodes)
│   ├── vm.rs           # Stack-based virtual machine
│   ├── object.rs       # Object types and operations
│   ├── symbol_table.rs # Symbol table for scoping
│   ├── builtins.rs     # Built-in functions
│   ├── error.rs        # Error types
│   └── stdlib/         # Standard library modules
│       ├── mod.rs
│       ├── fmt.rs
│       ├── math.rs
│       ├── text.rs
│       ├── times.rs
│       ├── rand_mod.rs
│       ├── json.rs
│       ├── base64_mod.rs
│       ├── hex_mod.rs
│       └── os.rs
├── examples/           # Example Tengo scripts
│   ├── hello.tengo
│   ├── benchmark.tengo
│   └── ...
├── tests/              # Integration tests
├── Cargo.toml
└── README.md
```

## Architecture

The tengo-rs execution pipeline:

```
Source Code → Scanner → Parser → AST → Compiler → Bytecode → VM → Result
```

1. **Scanner** tokenizes source code into a stream of tokens
2. **Parser** builds an abstract syntax tree (AST) using recursive descent
3. **Compiler** compiles the AST into bytecode instructions with constant pool
4. **VM** executes bytecode on a stack-based virtual machine (2048 stack slots, 1024 globals, 1024 call frames)

## Running Tests

```bash
cargo test
```

103 tests covering core functionality and all standard library modules.

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [Tengo](https://github.com/nicholasgasior/tengo) — the original Go implementation by Daniel Kang
- Inspired by the simplicity and elegance of the Tengo language design
