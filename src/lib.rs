pub mod token;
pub mod error;
pub mod ast;
pub mod scanner;
pub mod parser;
pub mod opcode;
pub mod object;
pub mod symbol_table;
pub mod compiler;
pub mod vm;
pub mod builtins;
pub mod stdlib;

use std::collections::HashMap;

use error::{SourceFileSet, TengoError, CompileError, RuntimeError};
use object::Object;
use compiler::{Bytecode, Compiler};
use symbol_table::SymbolTable;
use vm::VM;

/// Script represents a compilable and executable Tengo script.
pub struct Script {
    input: Vec<u8>,
    variables: HashMap<String, Object>,
    modules: HashMap<String, Object>,
    max_allocs: i64,
    max_const_objects: i64,
    enable_file_import: bool,
    import_dir: String,
}

/// Compiled represents a compiled Tengo script ready for execution.
pub struct Compiled {
    bytecode: Bytecode,
    globals: Vec<Object>,
    global_indexes: HashMap<String, usize>,
    max_allocs: i64,
}

impl Script {
    pub fn new(input: Vec<u8>) -> Self {
        Script {
            input,
            variables: HashMap::new(),
            modules: stdlib::get_all_modules(),
            max_allocs: -1,
            max_const_objects: -1,
            enable_file_import: false,
            import_dir: String::new(),
        }
    }

    /// Add a variable to the script.
    pub fn add(&mut self, name: &str, value: Object) {
        self.variables.insert(name.to_string(), value);
    }

    /// Remove a variable from the script.
    pub fn remove(&mut self, name: &str) {
        self.variables.remove(name);
    }

    /// Set the maximum number of object allocations.
    pub fn set_max_allocs(&mut self, n: i64) {
        self.max_allocs = n;
    }

    /// Set the maximum number of constant objects.
    pub fn set_max_const_objects(&mut self, n: i64) {
        self.max_const_objects = n;
    }

    /// Enable file importing from the specified directory.
    pub fn set_import_dir(&mut self, dir: &str) {
        self.enable_file_import = true;
        self.import_dir = dir.to_string();
    }

    /// Add builtin modules.
    pub fn set_imports(&mut self, modules: HashMap<String, Object>) {
        self.modules = modules;
    }

    /// Compile the script.
    pub fn compile(&self) -> Result<Compiled, TengoError> {
        let mut file_set = SourceFileSet::new();

        // Create symbol table with predefined variables
        let mut symbol_table = SymbolTable::new();
        let mut globals = vec![Object::Undefined; vm::GLOBALS_SIZE];
        let mut global_indexes = HashMap::new();

        // Define builtin functions
        for (name, idx) in builtins::builtin_names() {
            symbol_table.define_builtin(idx, name);
        }

        // Define user variables
        for (name, value) in &self.variables {
            let sym = symbol_table.define(name);
            globals[sym.index] = value.clone();
            global_indexes.insert(name.clone(), sym.index);
        }

        // Parse
        let file = parser::parse_file(&mut file_set, "(main)", &self.input)
            .map_err(|errors| {
                let first = &errors[0];
                TengoError::Parse(error::ParseError {
                    pos: file_set.position(first.pos),
                    msg: first.msg.clone(),
                })
            })?;

        // Compile
        let mut compiler = Compiler::new(
            file_set,
            symbol_table,
            Vec::new(),
            self.modules.clone(),
        );
        compiler.compile(&file).map_err(TengoError::from)?;

        let bytecode = compiler.bytecode();

        // Check constant count limit
        if self.max_const_objects >= 0 {
            let count: usize = bytecode.constants.iter().map(object::count_objects).sum();
            if count as i64 > self.max_const_objects {
                return Err(TengoError::Compile(CompileError {
                    pos: error::SourceFilePos {
                        filename: String::new(),
                        offset: 0,
                        line: 0,
                        column: 0,
                    },
                    msg: format!("exceeding constant objects limit: {}", count),
                }));
            }
        }

        Ok(Compiled {
            bytecode,
            globals,
            global_indexes,
            max_allocs: self.max_allocs,
        })
    }
}

impl Compiled {
    /// Run the compiled script.
    pub fn run(&mut self) -> Result<(), TengoError> {
        let mut vm = VM::new(&self.bytecode, self.globals.clone(), self.max_allocs);
        vm.run().map_err(TengoError::from)?;

        // Update globals after execution
        self.globals = vm.globals().to_vec();
        Ok(())
    }

    /// Get a variable by name.
    pub fn get(&self, name: &str) -> Option<&Object> {
        self.global_indexes.get(name).map(|&idx| &self.globals[idx])
    }

    /// Set a variable by name.
    pub fn set(&mut self, name: &str, value: Object) -> Result<(), RuntimeError> {
        if let Some(&idx) = self.global_indexes.get(name) {
            self.globals[idx] = value;
            Ok(())
        } else {
            Err(RuntimeError::Custom(format!("variable '{}' not defined", name)))
        }
    }

    /// Get all variables.
    pub fn get_all(&self) -> HashMap<String, Object> {
        let mut result = HashMap::new();
        for (name, &idx) in &self.global_indexes {
            let val = &self.globals[idx];
            if !matches!(val, Object::Undefined) {
                result.insert(name.clone(), val.clone());
            }
        }
        result
    }

    /// Clone the compiled script for concurrent execution.
    pub fn clone_compiled(&self) -> Compiled {
        Compiled {
            bytecode: self.bytecode.clone(),
            globals: self.globals.clone(),
            global_indexes: self.global_indexes.clone(),
            max_allocs: self.max_allocs,
        }
    }
}

/// Evaluate a simple expression.
pub fn eval(expr: &str, params: HashMap<String, Object>) -> Result<Object, TengoError> {
    let code = format!("__res__ := ({})", expr);
    let mut script = Script::new(code.into_bytes());
    for (name, value) in params {
        script.add(&name, value);
    }
    script.add("__res__", Object::Undefined);

    let mut compiled = script.compile()?;
    compiled.run()?;

    Ok(compiled.get("__res__").cloned().unwrap_or(Object::Undefined))
}
