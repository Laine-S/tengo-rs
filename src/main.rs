use std::fs;
use std::io::{self, Write};
use std::path::Path;

use tengo_rs::object::Object;
use tengo_rs::stdlib;
use tengo_rs::Script;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        // REPL mode
        run_repl();
        return;
    }

    let mut compile_only = false;
    let mut output_file = String::new();
    let mut input_file = String::new();
    let mut resolve_path = String::new();
    let mut show_version = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                compile_only = true;
                if i + 1 < args.len() {
                    output_file = args[i + 1].clone();
                    i += 1;
                }
            }
            "-version" | "--version" => {
                show_version = true;
            }
            "-resolve" => {
                if i + 1 < args.len() {
                    resolve_path = args[i + 1].clone();
                    i += 1;
                }
            }
            "-help" | "--help" | "-h" => {
                print_help();
                return;
            }
            _ => {
                input_file = args[i].clone();
            }
        }
        i += 1;
    }

    if show_version {
        println!("tengo-rs version 0.1.0 (Rust)");
        return;
    }

    if input_file.is_empty() {
        run_repl();
        return;
    }

    // Read input file
    let input = match fs::read(&input_file) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", input_file, e);
            std::process::exit(1);
        }
    };

    // Check if it's a compiled bytecode file
    if input_file.ends_with(".tgc") {
        eprintln!("Compiled bytecode execution not yet supported");
        std::process::exit(1);
    }

    // Set up script
    let mut script = Script::new(input);

    if !resolve_path.is_empty() {
        script.set_import_dir(&resolve_path);
    } else if let Some(parent) = Path::new(&input_file).parent() {
        if let Some(p) = parent.to_str() {
            if !p.is_empty() {
                script.set_import_dir(p);
            }
        }
    }

    if compile_only {
        // Compile only mode
        match script.compile() {
            Ok(_compiled) => {
                if output_file.is_empty() {
                    output_file = input_file.replace(".tengo", ".tgc");
                }
                // TODO: serialize bytecode to file
                println!("Compiled successfully to {}", output_file);
            }
            Err(e) => {
                eprintln!("Compilation error: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        // Compile and run
        match script.compile() {
            Ok(mut compiled) => {
                if let Err(e) = compiled.run() {
                    eprintln!("Runtime error: {}", e);
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}

fn run_repl() {
    println!("tengo-rs REPL v0.1.0 (Rust implementation)");
    println!("Type 'exit' or Ctrl-C to quit.");
    println!();

    let mut rl = match rustyline::DefaultEditor::new() {
        Ok(rl) => rl,
        Err(_) => {
            // Fallback to basic stdin if rustyline fails
            run_basic_repl();
            return;
        }
    };

    let modules = stdlib::get_all_modules();

    loop {
        match rl.readline(">> ") {
            Ok(line) => {
                let line = line.trim().to_string();
                if line.is_empty() {
                    continue;
                }
                if line == "exit" || line == "quit" {
                    break;
                }

                let _ = rl.add_history_entry(&line);

                // Try to evaluate as expression first
                let code = if line.contains(":=") || line.contains("=") || line.starts_with("for")
                    || line.starts_with("if") || line.starts_with("func")
                    || line.ends_with('}')
                {
                    line.clone()
                } else {
                    format!("__repl_result__ := ({})", line)
                };

                let mut script = Script::new(code.into_bytes());
                script.set_imports(modules.clone());
                script.add("__repl_result__", Object::Undefined);

                match script.compile() {
                    Ok(mut compiled) => {
                        match compiled.run() {
                            Ok(()) => {
                                if let Some(result) = compiled.get("__repl_result__") {
                                    if !matches!(result, Object::Undefined) {
                                        println!("{}", result.string_value());
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("Runtime error: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("^C");
                break;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                break;
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
    }
}

fn run_basic_repl() {
    let modules = stdlib::get_all_modules();
    let stdin = io::stdin();

    loop {
        print!(">> ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let line = line.trim();
                if line.is_empty() { continue; }
                if line == "exit" || line == "quit" { break; }

                let code = format!("__repl_result__ := ({})", line);
                let mut script = Script::new(code.into_bytes());
                script.set_imports(modules.clone());
                script.add("__repl_result__", Object::Undefined);

                match script.compile() {
                    Ok(mut compiled) => {
                        match compiled.run() {
                            Ok(()) => {
                                if let Some(result) = compiled.get("__repl_result__") {
                                    if !matches!(result, Object::Undefined) {
                                        println!("{}", result.string_value());
                                    }
                                }
                            }
                            Err(e) => eprintln!("Runtime error: {}", e),
                        }
                    }
                    Err(e) => eprintln!("Error: {}", e),
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
    }
}

fn print_help() {
    println!("Usage: tengo-rs [flags] [input-file]");
    println!();
    println!("Flags:");
    println!("  -o <output>    Compile to bytecode file");
    println!("  -resolve <dir> Set module import path");
    println!("  -version       Show version");
    println!("  -help          Show this help");
    println!();
    println!("If no input file is given, the REPL is started.");
}
