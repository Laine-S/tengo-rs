use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::*;
use crate::error::{SourceFileSet, CompileError};
use crate::object::{Object, CompiledFunc};
use crate::opcode::{Opcode, make_instruction};
use crate::symbol_table::{Symbol, SymbolScope, SymbolTable};
use crate::token::Token;

/// Loop tracking for break/continue.
struct Loop {
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

/// Compilation scope (one per function).
struct CompilationScope {
    instructions: Vec<u8>,
    source_map: HashMap<usize, usize>,
}

pub struct Compiler {
    file_set: SourceFileSet,
    constants: Vec<Object>,
    symbol_table: SymbolTable,
    scopes: Vec<CompilationScope>,
    scope_index: usize,
    modules: HashMap<String, Object>,
    #[allow(dead_code)]
    compiled_modules: HashMap<String, Object>,
    loops: Vec<Loop>,
}

/// Bytecode output from compilation.
#[derive(Debug, Clone)]
pub struct Bytecode {
    pub file_set: SourceFileSet,
    pub main_function: Rc<CompiledFunc>,
    pub constants: Vec<Object>,
}

impl Compiler {
    pub fn new(
        file_set: SourceFileSet,
        symbol_table: SymbolTable,
        constants: Vec<Object>,
        modules: HashMap<String, Object>,
    ) -> Self {
        let main_scope = CompilationScope {
            instructions: Vec::new(),
            source_map: HashMap::new(),
        };
        Compiler {
            file_set,
            constants,
            symbol_table,
            scopes: vec![main_scope],
            scope_index: 0,
            modules,
            compiled_modules: HashMap::new(),
            loops: Vec::new(),
        }
    }

    pub fn bytecode(&self) -> Bytecode {
        let scope = &self.scopes[self.scope_index];
        let main_func = CompiledFunc {
            instructions: scope.instructions.clone(),
            num_locals: self.symbol_table.max_symbols(),
            num_params: 0,
            var_args: false,
            source_map: scope.source_map.clone(),
            free: Vec::new(),
        };
        Bytecode {
            file_set: self.file_set.clone(),
            main_function: Rc::new(main_func),
            constants: self.constants.clone(),
        }
    }

    pub fn compile(&mut self, node: &File) -> Result<(), CompileError> {
        for stmt in &node.stmts {
            self.compile_stmt(stmt)?;
        }
        self.emit(Opcode::Suspend, &[]);
        Ok(())
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), CompileError> {
        match stmt {
            Stmt::Expr(s) => {
                self.compile_expr(&s.expr)?;
                self.emit(Opcode::Pop, &[]);
            }
            Stmt::Assign(s) => {
                self.compile_assign(s)?;
            }
            Stmt::Block(s) => {
                self.compile_block_stmt(s)?;
            }
            Stmt::If(s) => {
                self.compile_if_stmt(s)?;
            }
            Stmt::For(s) => {
                self.compile_for_stmt(s)?;
            }
            Stmt::ForIn(s) => {
                self.compile_for_in_stmt(s)?;
            }
            Stmt::Return(s) => {
                if let Some(result) = &s.result {
                    self.compile_expr(result)?;
                    self.emit(Opcode::Return, &[1]);
                } else {
                    self.emit(Opcode::Return, &[0]);
                }
            }
            Stmt::Export(s) => {
                self.compile_expr(&s.result)?;
                self.emit(Opcode::Immutable, &[]);
                self.emit(Opcode::Suspend, &[]);
            }
            Stmt::Branch(s) => {
                match s.token {
                    Token::Break => {
                        let pos = self.emit(Opcode::Jump, &[0]);
                        if let Some(loop_ctx) = self.loops.last_mut() {
                            loop_ctx.breaks.push(pos);
                        }
                    }
                    Token::Continue => {
                        let pos = self.emit(Opcode::Jump, &[0]);
                        if let Some(loop_ctx) = self.loops.last_mut() {
                            loop_ctx.continues.push(pos);
                        }
                    }
                    _ => {}
                }
            }
            Stmt::IncDec(s) => {
                self.compile_inc_dec(s)?;
            }
            Stmt::Empty(_) => {}
            Stmt::Bad(_) => {}
        }
        Ok(())
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::IntLit(e) => {
                let obj = Object::Int(e.value);
                let idx = self.add_constant(obj);
                self.emit(Opcode::Constant, &[idx as i32]);
            }
            Expr::FloatLit(e) => {
                let obj = Object::Float(e.value);
                let idx = self.add_constant(obj);
                self.emit(Opcode::Constant, &[idx as i32]);
            }
            Expr::BoolLit(e) => {
                if e.value {
                    self.emit(Opcode::True, &[]);
                } else {
                    self.emit(Opcode::False, &[]);
                }
            }
            Expr::StringLit(e) => {
                let obj = Object::String(Rc::from(e.value.as_str()));
                let idx = self.add_constant(obj);
                self.emit(Opcode::Constant, &[idx as i32]);
            }
            Expr::CharLit(e) => {
                let obj = Object::Char(e.value);
                let idx = self.add_constant(obj);
                self.emit(Opcode::Constant, &[idx as i32]);
            }
            Expr::UndefinedLit(_) => {
                self.emit(Opcode::Null, &[]);
            }
            Expr::Ident(e) => {
                self.compile_ident(e)?;
            }
            Expr::UnaryExpr(e) => {
                self.compile_expr(&e.expr)?;
                match e.token {
                    Token::Not => { self.emit(Opcode::LNot, &[]); }
                    Token::Sub => { self.emit(Opcode::Minus, &[]); }
                    Token::Xor => { self.emit(Opcode::BComplement, &[]); }
                    Token::Add => {} // no-op
                    _ => {}
                }
            }
            Expr::BinaryExpr(e) => {
                if e.token == Token::LAnd || e.token == Token::LOr {
                    self.compile_logical(e)?;
                } else {
                    self.compile_expr(&e.lhs)?;
                    self.compile_expr(&e.rhs)?;

                    match e.token {
                        Token::Equal => { self.emit(Opcode::Equal, &[]); }
                        Token::NotEqual => { self.emit(Opcode::NotEqual, &[]); }
                        _ => {
                            self.emit(Opcode::BinaryOp, &[e.token as u8 as i32]);
                        }
                    }
                }
            }
            Expr::CondExpr(e) => {
                self.compile_expr(&e.cond)?;
                let jump_falsy = self.emit(Opcode::JumpFalsy, &[0]);
                self.compile_expr(&e.true_expr)?;
                let jump_end = self.emit(Opcode::Jump, &[0]);
                let after_true = self.current_instructions_len();
                self.change_operand(jump_falsy, after_true as i32);
                self.compile_expr(&e.false_expr)?;
                let after_false = self.current_instructions_len();
                self.change_operand(jump_end, after_false as i32);
            }
            Expr::ParenExpr(e) => {
                self.compile_expr(&e.expr)?;
            }
            Expr::CallExpr(e) => {
                self.compile_expr(&e.func)?;
                for arg in &e.args {
                    self.compile_expr(arg)?;
                }
                let spread = if e.ellipsis.is_valid() { 1 } else { 0 };
                self.emit(Opcode::Call, &[e.args.len() as i32, spread]);
            }
            Expr::IndexExpr(e) => {
                self.compile_expr(&e.expr)?;
                self.compile_expr(&e.index)?;
                self.emit(Opcode::Index, &[]);
            }
            Expr::SliceExpr(e) => {
                self.compile_expr(&e.expr)?;
                if let Some(low) = &e.low {
                    self.compile_expr(low)?;
                } else {
                    self.emit(Opcode::Null, &[]);
                }
                if let Some(high) = &e.high {
                    self.compile_expr(high)?;
                } else {
                    self.emit(Opcode::Null, &[]);
                }
                self.emit(Opcode::SliceIndex, &[]);
            }
            Expr::SelectorExpr(e) => {
                self.compile_expr(&e.expr)?;
                let key = Object::String(Rc::from(e.sel.name.as_str()));
                let idx = self.add_constant(key);
                self.emit(Opcode::Constant, &[idx as i32]);
                self.emit(Opcode::Index, &[]);
            }
            Expr::ArrayLit(e) => {
                for elem in &e.elements {
                    self.compile_expr(elem)?;
                }
                self.emit(Opcode::Array, &[e.elements.len() as i32]);
            }
            Expr::MapLit(e) => {
                for elem in &e.elements {
                    let key = Object::String(Rc::from(elem.key.as_str()));
                    let idx = self.add_constant(key);
                    self.emit(Opcode::Constant, &[idx as i32]);
                    self.compile_expr(&elem.value)?;
                }
                self.emit(Opcode::Map, &[(e.elements.len() * 2) as i32]);
            }
            Expr::FuncLit(e) => {
                self.compile_func_lit(e)?;
            }
            Expr::ErrorExpr(e) => {
                self.compile_expr(&e.expr)?;
                self.emit(Opcode::Error, &[]);
            }
            Expr::ImmutableExpr(e) => {
                self.compile_expr(&e.expr)?;
                self.emit(Opcode::Immutable, &[]);
            }
            Expr::ImportExpr(e) => {
                self.compile_import(e)?;
            }
            Expr::Bad(_) => {}
        }
        Ok(())
    }

    fn compile_ident(&mut self, ident: &Ident) -> Result<(), CompileError> {
        if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
            self.load_symbol(&sym);
            Ok(())
        } else {
            Err(CompileError {
                pos: self.file_set.position(ident.name_pos),
                msg: format!("unresolved reference '{}'", ident.name),
            })
        }
    }

    fn load_symbol(&mut self, sym: &Symbol) {
        match sym.scope {
            SymbolScope::Global => { self.emit(Opcode::GetGlobal, &[sym.index as i32]); }
            SymbolScope::Local => { self.emit(Opcode::GetLocal, &[sym.index as i32]); }
            SymbolScope::Builtin => { self.emit(Opcode::GetBuiltin, &[sym.index as i32]); }
            SymbolScope::Free => { self.emit(Opcode::GetFree, &[sym.index as i32]); }
        }
    }

    fn compile_logical(&mut self, expr: &BinaryExpr) -> Result<(), CompileError> {
        self.compile_expr(&expr.lhs)?;
        let opcode = if expr.token == Token::LAnd { Opcode::AndJump } else { Opcode::OrJump };
        let jump_pos = self.emit(opcode, &[0]);
        self.compile_expr(&expr.rhs)?;
        let after = self.current_instructions_len();
        self.change_operand(jump_pos, after as i32);
        Ok(())
    }

    /// Detect the pattern `x = append(x, items...)` where x is a local or global variable
    /// and `append` is the builtin function. Returns true if the optimization was applied.
    fn try_compile_append_optimization(&mut self, stmt: &AssignStmt) -> Result<bool, CompileError> {
        // Only plain assignment (not +=, :=, etc.)
        if stmt.token != Token::Assign || stmt.lhs.len() != 1 || stmt.rhs.len() != 1 {
            return Ok(false);
        }
        // LHS must be an identifier
        let lhs_ident = match &stmt.lhs[0] {
            Expr::Ident(id) => id,
            _ => return Ok(false),
        };
        // RHS must be a call to append(x, items...)
        let call = match &stmt.rhs[0] {
            Expr::CallExpr(c) => c,
            _ => return Ok(false),
        };
        // No spread
        if call.ellipsis.is_valid() {
            return Ok(false);
        }
        // Must have at least 2 args: append(arr, item1, ...)
        if call.args.len() < 2 {
            return Ok(false);
        }
        // func must be ident "append"
        let func_ident = match &*call.func {
            Expr::Ident(id) => id,
            _ => return Ok(false),
        };
        // First arg must be same ident as LHS
        let first_arg = match &call.args[0] {
            Expr::Ident(id) => id,
            _ => return Ok(false),
        };
        if func_ident.name != "append" || first_arg.name != lhs_ident.name {
            return Ok(false);
        }
        // Verify "append" resolves to a builtin
        let append_sym = match self.symbol_table.resolve("append", false) {
            Some(s) if s.scope == SymbolScope::Builtin => s,
            _ => return Ok(false),
        };
        let _ = append_sym; // used for builtin check above
        // Resolve the target variable
        let sym = match self.symbol_table.resolve(&lhs_ident.name, false) {
            Some(s) => s,
            None => return Ok(false),
        };
        // Only optimize for Local and Global scopes
        match sym.scope {
            SymbolScope::Local | SymbolScope::Global => {}
            _ => return Ok(false),
        }
        // Compile the items to append (args[1..])
        let num_items = call.args.len() - 1;
        for arg in &call.args[1..] {
            self.compile_expr(arg)?;
        }
        // Emit the appropriate AppendLocal/AppendGlobal opcode
        match sym.scope {
            SymbolScope::Local => {
                self.emit(Opcode::AppendLocal, &[sym.index as i32, num_items as i32]);
            }
            SymbolScope::Global => {
                self.emit(Opcode::AppendGlobal, &[sym.index as i32, num_items as i32]);
            }
            _ => unreachable!(),
        }
        Ok(true)
    }

    fn compile_assign(&mut self, stmt: &AssignStmt) -> Result<(), CompileError> {
        // Try the append optimization first (arr = append(arr, items...))
        if self.try_compile_append_optimization(stmt)? {
            return Ok(());
        }

        // Simple single assignment for now
        if stmt.lhs.len() == 1 && stmt.rhs.len() == 1 {
            let lhs = &stmt.lhs[0];

            // Handle define (:=) - define symbol FIRST so recursive references work
            if stmt.token == Token::Define {
                if let Expr::Ident(ident) = lhs {
                    // Define the symbol before compiling RHS (enables recursion)
                    let sym = self.symbol_table.define(&ident.name);
                    self.symbol_table.set_local_assigned(&ident.name);
                    // Compile RHS expression (can now reference this symbol)
                    self.compile_expr(&stmt.rhs[0])?;
                    // Store to the defined slot
                    match sym.scope {
                        SymbolScope::Global => { self.emit(Opcode::SetGlobal, &[sym.index as i32]); }
                        SymbolScope::Local => { self.emit(Opcode::DefineLocal, &[sym.index as i32]); }
                        _ => {}
                    }
                } else {
                    // Non-ident LHS for define (shouldn't happen in valid tengo)
                    self.compile_expr(&stmt.rhs[0])?;
                }
                return Ok(());
            }

            // Handle compound assignments (+=, -=, etc.)
            if let Some(base_op) = stmt.token.assign_op_base() {
                self.compile_expr(lhs)?;
                self.compile_expr(&stmt.rhs[0])?;
                self.emit(Opcode::BinaryOp, &[base_op as u8 as i32]);
            } else {
                self.compile_expr(&stmt.rhs[0])?;
            }

            // Store to LHS (for non-define assignments)
            match lhs {
                Expr::Ident(ident) => {
                    if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
                        self.symbol_table.set_local_assigned(&ident.name);
                        match sym.scope {
                            SymbolScope::Global => { self.emit(Opcode::SetGlobal, &[sym.index as i32]); }
                            SymbolScope::Local => { self.emit(Opcode::SetLocal, &[sym.index as i32]); }
                            SymbolScope::Free => { self.emit(Opcode::SetFree, &[sym.index as i32]); }
                            _ => {}
                        }
                    } else {
                        return Err(CompileError {
                            pos: self.file_set.position(ident.name_pos),
                            msg: format!("unresolved reference '{}'", ident.name),
                        });
                    }
                }
                Expr::SelectorExpr(sel) => {
                    self.compile_selector_assignment(sel)?;
                }
                Expr::IndexExpr(idx) => {
                    // Value is already on top of stack (from RHS compilation above).
                    // Push the index/key as the selector.
                    self.compile_expr(&idx.index)?;
                    // Resolve the target variable and emit the appropriate SetSel opcode.
                    match &*idx.expr {
                        Expr::Ident(ident) => {
                            if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
                                match sym.scope {
                                    SymbolScope::Global => { self.emit(Opcode::SetSelGlobal, &[sym.index as i32, 1]); }
                                    SymbolScope::Local => { self.emit(Opcode::SetSelLocal, &[sym.index as i32, 1]); }
                                    SymbolScope::Free => { self.emit(Opcode::SetSelFree, &[sym.index as i32, 1]); }
                                    _ => {}
                                }
                            } else {
                                return Err(CompileError {
                                    pos: self.file_set.position(ident.name_pos),
                                    msg: format!("unresolved reference '{}'", ident.name),
                                });
                            }
                        }
                        // Nested index: e.g. a[b][c] = v
                        Expr::IndexExpr(outer_idx) => {
                            // For nested index assignment like a[b][c] = v, we need to
                            // compile both selectors and use num_sels=2.
                            // Stack at this point: [value, inner_key]
                            // We also need outer_key, so compile it:
                            self.compile_expr(&outer_idx.index)?;
                            // Now stack: [value, inner_key, outer_key]
                            // Resolve the root variable
                            if let Expr::Ident(ident) = &*outer_idx.expr {
                                if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
                                    match sym.scope {
                                        SymbolScope::Global => { self.emit(Opcode::SetSelGlobal, &[sym.index as i32, 2]); }
                                        SymbolScope::Local => { self.emit(Opcode::SetSelLocal, &[sym.index as i32, 2]); }
                                        SymbolScope::Free => { self.emit(Opcode::SetSelFree, &[sym.index as i32, 2]); }
                                        _ => {}
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        } else {
            // Multi-value assignment
            for rhs in &stmt.rhs {
                self.compile_expr(rhs)?;
            }
            for (_i, lhs) in stmt.lhs.iter().enumerate().rev() {
                if let Expr::Ident(ident) = lhs {
                    if stmt.token == Token::Define {
                        let sym = self.symbol_table.define(&ident.name);
                        self.symbol_table.set_local_assigned(&ident.name);
                        match sym.scope {
                            SymbolScope::Global => { self.emit(Opcode::SetGlobal, &[sym.index as i32]); }
                            SymbolScope::Local => { self.emit(Opcode::DefineLocal, &[sym.index as i32]); }
                            _ => {}
                        }
                    } else if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
                        self.symbol_table.set_local_assigned(&ident.name);
                        match sym.scope {
                            SymbolScope::Global => { self.emit(Opcode::SetGlobal, &[sym.index as i32]); }
                            SymbolScope::Local => { self.emit(Opcode::SetLocal, &[sym.index as i32]); }
                            SymbolScope::Free => { self.emit(Opcode::SetFree, &[sym.index as i32]); }
                            _ => {}
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn compile_selector_assignment(&mut self, sel: &SelectorExpr) -> Result<(), CompileError> {
        // Compile the selector chain
        let key = Object::String(Rc::from(sel.sel.name.as_str()));
        let key_idx = self.add_constant(key);
        self.emit(Opcode::Constant, &[key_idx as i32]);

        match &*sel.expr {
            Expr::Ident(ident) => {
                if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
                    match sym.scope {
                        SymbolScope::Global => { self.emit(Opcode::SetSelGlobal, &[sym.index as i32, 1]); }
                        SymbolScope::Local => { self.emit(Opcode::SetSelLocal, &[sym.index as i32, 1]); }
                        SymbolScope::Free => { self.emit(Opcode::SetSelFree, &[sym.index as i32, 1]); }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn compile_inc_dec(&mut self, stmt: &IncDecStmt) -> Result<(), CompileError> {
        if let Expr::Ident(ident) = &stmt.expr {
            if let Some(sym) = self.symbol_table.resolve(&ident.name, false) {
                self.load_symbol(&sym);
                let one = Object::Int(1);
                let idx = self.add_constant(one);
                self.emit(Opcode::Constant, &[idx as i32]);
                match stmt.token {
                    Token::Inc => { self.emit(Opcode::BinaryOp, &[Token::Add as u8 as i32]); }
                    Token::Dec => { self.emit(Opcode::BinaryOp, &[Token::Sub as u8 as i32]); }
                    _ => {}
                }
                match sym.scope {
                    SymbolScope::Global => { self.emit(Opcode::SetGlobal, &[sym.index as i32]); }
                    SymbolScope::Local => { self.emit(Opcode::SetLocal, &[sym.index as i32]); }
                    SymbolScope::Free => { self.emit(Opcode::SetFree, &[sym.index as i32]); }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn compile_block_stmt(&mut self, block: &BlockStmt) -> Result<(), CompileError> {
        let parent_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        self.symbol_table = parent_table.fork(true);

        for stmt in &block.stmts {
            self.compile_stmt(stmt)?;
        }

        let child_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        if let Some(parent) = child_table.parent_take() {
            self.symbol_table = parent;
        }
        Ok(())
    }

    fn compile_if_stmt(&mut self, stmt: &IfStmt) -> Result<(), CompileError> {
        let parent_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        self.symbol_table = parent_table.fork(true);

        if let Some(init) = &stmt.init {
            self.compile_stmt(init)?;
        }

        self.compile_expr(&stmt.cond)?;
        let jump_falsy = self.emit(Opcode::JumpFalsy, &[0]);

        self.compile_stmt(&stmt.body)?;

        if let Some(else_stmt) = &stmt.else_stmt {
            let jump_end = self.emit(Opcode::Jump, &[0]);
            let after_body = self.current_instructions_len();
            self.change_operand(jump_falsy, after_body as i32);
            self.compile_stmt(else_stmt)?;
            let after_else = self.current_instructions_len();
            self.change_operand(jump_end, after_else as i32);
        } else {
            let after_body = self.current_instructions_len();
            self.change_operand(jump_falsy, after_body as i32);
        }

        let child_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        if let Some(parent) = child_table.parent_take() {
            self.symbol_table = parent;
        }
        Ok(())
    }

    fn compile_for_stmt(&mut self, stmt: &ForStmt) -> Result<(), CompileError> {
        let parent_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        self.symbol_table = parent_table.fork(true);

        if let Some(init) = &stmt.init {
            self.compile_stmt(init)?;
        }

        let pre_cond = self.current_instructions_len();

        let jump_falsy = if let Some(cond) = &stmt.cond {
            self.compile_expr(cond)?;
            Some(self.emit(Opcode::JumpFalsy, &[0]))
        } else {
            None
        };

        self.loops.push(Loop {
            breaks: Vec::new(),
            continues: Vec::new(),
        });

        self.compile_stmt(&stmt.body)?;

        let post_body = self.current_instructions_len();

        if let Some(post) = &stmt.post {
            self.compile_stmt(post)?;
        }

        self.emit(Opcode::Jump, &[pre_cond as i32]);

        let after_loop = self.current_instructions_len();

        if let Some(jf) = jump_falsy {
            self.change_operand(jf, after_loop as i32);
        }

        let loop_ctx = self.loops.pop().unwrap();
        for break_pos in loop_ctx.breaks {
            self.change_operand(break_pos, after_loop as i32);
        }
        for cont_pos in loop_ctx.continues {
            self.change_operand(cont_pos, post_body as i32);
        }

        let child_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        if let Some(parent) = child_table.parent_take() {
            self.symbol_table = parent;
        }
        Ok(())
    }

    fn compile_for_in_stmt(&mut self, stmt: &ForInStmt) -> Result<(), CompileError> {
        let parent_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        self.symbol_table = parent_table.fork(true);

        // Compile iterable and init iterator
        self.compile_expr(&stmt.iterable)?;
        self.emit(Opcode::IteratorInit, &[]);

        // Define iterator variable (hidden)
        let it_sym = self.symbol_table.define(":it");
        self.emit(Opcode::DefineLocal, &[it_sym.index as i32]);

        let pre_loop = self.current_instructions_len();

        // Advance iterator in-place and push has_more bool
        self.emit(Opcode::IteratorNext, &[it_sym.index as i32]);
        let jump_falsy = self.emit(Opcode::JumpFalsy, &[0]);

        // Get key
        self.emit(Opcode::GetLocal, &[it_sym.index as i32]);
        self.emit(Opcode::IteratorKey, &[]);
        let key_sym = self.symbol_table.define(&stmt.key.name);
        self.symbol_table.set_local_assigned(&stmt.key.name);
        self.emit(Opcode::DefineLocal, &[key_sym.index as i32]);

        // Get value if present
        if let Some(val_ident) = &stmt.value {
            self.emit(Opcode::GetLocal, &[it_sym.index as i32]);
            self.emit(Opcode::IteratorValue, &[]);
            let val_sym = self.symbol_table.define(&val_ident.name);
            self.symbol_table.set_local_assigned(&val_ident.name);
            self.emit(Opcode::DefineLocal, &[val_sym.index as i32]);
        }

        self.loops.push(Loop {
            breaks: Vec::new(),
            continues: Vec::new(),
        });

        self.compile_stmt(&stmt.body)?;

        let post_body = self.current_instructions_len();
        self.emit(Opcode::Jump, &[pre_loop as i32]);

        let after_loop = self.current_instructions_len();
        self.change_operand(jump_falsy, after_loop as i32);

        let loop_ctx = self.loops.pop().unwrap();
        for break_pos in loop_ctx.breaks {
            self.change_operand(break_pos, after_loop as i32);
        }
        for cont_pos in loop_ctx.continues {
            self.change_operand(cont_pos, post_body as i32);
        }

        let child_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        if let Some(parent) = child_table.parent_take() {
            self.symbol_table = parent;
        }
        Ok(())
    }

    fn compile_func_lit(&mut self, func: &FuncLit) -> Result<(), CompileError> {
        // Enter new scope
        self.enter_scope();

        // Define parameters
        let (num_params, var_args) = if let Some(params) = &func.params {
            for p in &params.list {
                let _sym = self.symbol_table.define(&p.name);
                self.symbol_table.set_local_assigned(&p.name);
            }
            (params.list.len(), params.var_args)
        } else {
            (0, false)
        };

        // Compile body
        if let Stmt::Block(block) = &*func.body {
            for stmt in &block.stmts {
                self.compile_stmt(stmt)?;
            }
        }

        // Ensure function returns
        if !self.last_instruction_is(Opcode::Return) {
            self.emit(Opcode::Return, &[0]);
        }

        // Collect free symbols and their originals BEFORE leaving scope
        let free_symbols = self.symbol_table.free_symbols.clone();
        let original_symbols = self.symbol_table.original_symbols.clone();
        let num_locals = self.symbol_table.max_symbols();
        let (instructions, source_map) = self.leave_scope();

        let compiled_func = CompiledFunc {
            instructions,
            num_locals,
            num_params,
            var_args,
            source_map,
            free: Vec::new(),
        };

        // Emit GetLocalPtr/GetFreePtr for free variables using original scope info
        for (i, _sym) in free_symbols.iter().enumerate() {
            if i < original_symbols.len() {
                let orig = &original_symbols[i];
                match orig.scope {
                    SymbolScope::Local => {
                        self.emit(Opcode::GetLocalPtr, &[orig.index as i32]);
                    }
                    SymbolScope::Free => {
                        self.emit(Opcode::GetFreePtr, &[orig.index as i32]);
                    }
                    _ => {
                        self.emit(Opcode::GetLocalPtr, &[orig.index as i32]);
                    }
                }
            }
        }

        let idx = self.add_constant(Object::CompiledFunction(Rc::new(compiled_func)));

        if free_symbols.is_empty() {
            self.emit(Opcode::Constant, &[idx as i32]);
        } else {
            self.emit(Opcode::Closure, &[idx as i32, free_symbols.len() as i32]);
        }

        Ok(())
    }

    fn compile_import(&mut self, expr: &ImportExpr) -> Result<(), CompileError> {
        // Check if module exists in builtin modules
        if let Some(module) = self.modules.get(&expr.module_name) {
            let idx = self.add_constant(module.clone());
            self.emit(Opcode::Constant, &[idx as i32]);
            return Ok(());
        }

        Err(CompileError {
            pos: self.file_set.position(expr.token_pos),
            msg: format!("module '{}' not found", expr.module_name),
        })
    }

    fn emit(&mut self, opcode: Opcode, operands: &[i32]) -> usize {
        let instruction = make_instruction(opcode, operands);
        let pos = self.scopes[self.scope_index].instructions.len();
        self.scopes[self.scope_index].instructions.extend_from_slice(&instruction);
        pos
    }

    fn add_constant(&mut self, obj: Object) -> usize {
        self.constants.push(obj);
        self.constants.len() - 1
    }

    fn current_instructions_len(&self) -> usize {
        self.scopes[self.scope_index].instructions.len()
    }

    fn change_operand(&mut self, op_pos: usize, operand: i32) {
        let instructions = &mut self.scopes[self.scope_index].instructions;
        let opcode = Opcode::from_byte(instructions[op_pos]).unwrap();
        let new_inst = make_instruction(opcode, &[operand]);
        for (i, &byte) in new_inst.iter().enumerate() {
            instructions[op_pos + i] = byte;
        }
    }

    fn last_instruction_is(&self, opcode: Opcode) -> bool {
        let instructions = &self.scopes[self.scope_index].instructions;
        if instructions.is_empty() {
            return false;
        }
        instructions.last().map_or(false, |&b| Opcode::from_byte(b) == Some(opcode))
            || {
                // Check the actual last opcode (not the last byte which may be an operand)
                let mut i = 0;
                let mut last_opcode = None;
                while i < instructions.len() {
                    if let Some(op) = Opcode::from_byte(instructions[i]) {
                        last_opcode = Some(op);
                        let widths = op.operand_widths();
                        i += 1 + widths.iter().map(|&w| w as usize).sum::<usize>();
                    } else {
                        i += 1;
                    }
                }
                last_opcode == Some(opcode)
            }
    }

    fn enter_scope(&mut self) {
        let parent_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        self.symbol_table = parent_table.fork(false);
        self.scopes.push(CompilationScope {
            instructions: Vec::new(),
            source_map: HashMap::new(),
        });
        self.scope_index += 1;
    }

    fn leave_scope(&mut self) -> (Vec<u8>, HashMap<usize, usize>) {
        let scope = self.scopes.pop().unwrap();
        self.scope_index -= 1;

        let child_table = std::mem::replace(&mut self.symbol_table, SymbolTable::new());
        if let Some(parent) = child_table.parent_take() {
            self.symbol_table = parent;
        }

        (scope.instructions, scope.source_map)
    }
}

