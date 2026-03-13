/// Symbol scope types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolScope {
    Global,
    Local,
    Builtin,
    Free,
}

/// A symbol in the symbol table.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub scope: SymbolScope,
    pub index: usize,
    pub local_assigned: bool,
}

/// Symbol table for scope management.
#[derive(Debug, Clone)]
pub struct SymbolTable {
    pub parent: Option<Box<SymbolTable>>,
    pub block: bool,
    store: Vec<Symbol>,
    pub num_definition: usize,
    pub max_definition: usize,
    pub free_symbols: Vec<Symbol>,
    pub original_symbols: Vec<Symbol>,
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            parent: None,
            block: false,
            store: Vec::new(),
            num_definition: 0,
            max_definition: 0,
            free_symbols: Vec::new(),
            original_symbols: Vec::new(),
        }
    }

    pub fn new_with_parent(parent: SymbolTable, block: bool) -> Self {
        SymbolTable {
            parent: Some(Box::new(parent)),
            block,
            store: Vec::new(),
            num_definition: 0,
            max_definition: 0,
            free_symbols: Vec::new(),
            original_symbols: Vec::new(),
        }
    }

    /// Define a new symbol.
    pub fn define(&mut self, name: &str) -> Symbol {
        let scope = if self.parent.is_none() && !self.block {
            SymbolScope::Global
        } else {
            SymbolScope::Local
        };

        let index = self.next_index();
        let symbol = Symbol {
            name: name.to_string(),
            scope,
            index,
            local_assigned: false,
        };

        self.store.push(symbol.clone());
        self.num_definition += 1;
        self.update_max_defs();
        symbol
    }

    /// Define a builtin function symbol.
    pub fn define_builtin(&mut self, index: usize, name: &str) -> Symbol {
        let symbol = Symbol {
            name: name.to_string(),
            scope: SymbolScope::Builtin,
            index,
            local_assigned: false,
        };
        self.store.push(symbol.clone());
        symbol
    }

    /// Define a free variable (closure capture).
    fn define_free(&mut self, original: &Symbol) -> Symbol {
        self.original_symbols.push(original.clone());
        let symbol = Symbol {
            name: original.name.clone(),
            scope: SymbolScope::Free,
            index: self.free_symbols.len(),
            local_assigned: original.local_assigned,
        };
        self.free_symbols.push(symbol.clone());
        self.store.push(symbol.clone());
        symbol
    }

    /// Resolve a symbol by name.
    pub fn resolve(&mut self, name: &str, recur: bool) -> Option<Symbol> {
        // Check local store
        for sym in self.store.iter().rev() {
            if sym.name == name {
                if sym.scope == SymbolScope::Local && !recur && !sym.local_assigned {
                    continue;
                }
                return Some(sym.clone());
            }
        }

        // Check parent scope
        if let Some(parent) = &mut self.parent {
            if let Some(sym) = parent.resolve(name, true) {
                if sym.scope == SymbolScope::Global || sym.scope == SymbolScope::Builtin {
                    return Some(sym);
                }

                // If we're in a block scope, just pass through
                if self.block {
                    return Some(sym);
                }

                // Define as free variable
                let free_sym = self.define_free(&sym);
                return Some(free_sym);
            }
        }

        None
    }

    /// Mark a symbol as locally assigned.
    pub fn set_local_assigned(&mut self, name: &str) {
        for sym in self.store.iter_mut().rev() {
            if sym.name == name {
                sym.local_assigned = true;
                return;
            }
        }
    }

    /// Fork creates a child scope.
    pub fn fork(self, block: bool) -> SymbolTable {
        SymbolTable::new_with_parent(self, block)
    }

    /// Merge a child scope back into parent.
    pub fn parent_take(self) -> Option<SymbolTable> {
        let max_def = self.max_definition;
        let num_def = self.num_definition;
        self.parent.map(|p| {
            let mut parent = *p;
            parent.update_max_defs_from(max_def + num_def);
            parent
        })
    }

    fn next_index(&self) -> usize {
        self.next_index_base() + self.num_definition
    }

    fn next_index_base(&self) -> usize {
        if self.block {
            if let Some(parent) = &self.parent {
                return parent.next_index();
            }
        }
        0
    }

    fn update_max_defs(&mut self) {
        let current = self.num_definition;
        if current > self.max_definition {
            self.max_definition = current;
        }
    }

    fn update_max_defs_from(&mut self, child_max: usize) {
        if child_max > self.max_definition + self.num_definition {
            // Propagate
        }
        let total = self.next_index();
        if child_max > total && child_max - total > self.max_definition {
            // Update based on child
        }
    }

    pub fn max_symbols(&self) -> usize {
        self.max_definition + self.num_definition
    }
}
