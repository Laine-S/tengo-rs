use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::compiler::Bytecode;
use crate::error::RuntimeError;
use crate::object::{Object, CompiledFunc, ObjectPtrInner};
use crate::opcode::Opcode;
use crate::token::Token;

pub const STACK_SIZE: usize = 2048;
pub const GLOBALS_SIZE: usize = 1024;
pub const MAX_FRAMES: usize = 1024;

/// VM call frame.
#[derive(Clone)]
struct Frame {
    func: Rc<CompiledFunc>,
    ip: usize,
    base_pointer: usize,
    free_vars: Vec<Object>,
}

impl Frame {
    fn new(func: Rc<CompiledFunc>, base_pointer: usize, free_vars: Vec<Object>) -> Self {
        Frame {
            func,
            ip: 0,
            base_pointer,
            free_vars,
        }
    }
}

/// The Tengo virtual machine.
pub struct VM {
    constants: Vec<Object>,
    stack: Vec<Object>,
    sp: usize,
    globals: Vec<Object>,
    frames: Vec<Frame>,
    frame_index: usize,
    allocs: i64,
    max_allocs: i64,
    abort: Arc<AtomicBool>,
}

impl VM {
    pub fn new(bytecode: &Bytecode, globals: Vec<Object>, max_allocs: i64) -> Self {
        let mut stack = Vec::with_capacity(STACK_SIZE);
        stack.resize(STACK_SIZE, Object::Undefined);

        let mut globals_vec = globals;
        globals_vec.resize(GLOBALS_SIZE, Object::Undefined);

        let main_frame = Frame::new(
            bytecode.main_function.clone(),
            0,
            Vec::new(),
        );

        VM {
            constants: bytecode.constants.clone(),
            stack,
            sp: 0,
            globals: globals_vec,
            frames: vec![main_frame],
            frame_index: 0,
            allocs: max_allocs,
            max_allocs,
            abort: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn abort_handle(&self) -> Arc<AtomicBool> {
        self.abort.clone()
    }

    pub fn abort(&self) {
        self.abort.store(true, Ordering::Relaxed);
    }

    pub fn globals(&self) -> &[Object] {
        &self.globals
    }

    pub fn globals_mut(&mut self) -> &mut Vec<Object> {
        &mut self.globals
    }

    pub fn run(&mut self) -> Result<(), RuntimeError> {
        // Outer loop: re-reads func/instructions only when frame changes (Call/Return).
        // Inner loop: dispatches opcodes without re-reading the instruction reference.
        // This avoids repeated Rc clones on every opcode in tight loops.
        let mut abort_counter: u32 = 0;

        'outer: loop {
            // Clone the Rc (cheap refcount increment), not the Vec<u8> bytecode.
            let cur_func = self.frames[self.frame_index].func.clone();
            let ins = &cur_func.instructions;

            loop {
                // Periodic abort check (every 256 opcodes instead of every opcode)
                abort_counter = abort_counter.wrapping_add(1);
                if abort_counter & 0xFF == 0 {
                    if self.abort.load(Ordering::Relaxed) {
                        return Err(RuntimeError::Aborted);
                    }
                }

                let ip = self.frames[self.frame_index].ip;
                if ip >= ins.len() {
                    // If we're in the main frame and past the end, we're done
                    if self.frame_index == 0 {
                        return Ok(());
                    }
                    // Otherwise treat as implicit return
                    let bp = self.frames[self.frame_index].base_pointer;
                    self.sp = bp.saturating_sub(1);
                    self.frames.pop();
                    self.frame_index -= 1;
                    self.push(Object::Undefined)?;
                    continue 'outer;
                }

                let opcode_byte = ins[ip];
                let opcode = match Opcode::from_byte(opcode_byte) {
                    Some(op) => op,
                    None => {
                        self.frames[self.frame_index].ip = ip + 1;
                        continue;
                    }
                };

                match opcode {
                    Opcode::Constant => {
                        // 2-byte operand: constant index
                        let const_idx = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        self.frames[self.frame_index].ip = ip + 3;
                        let obj = self.constants[const_idx].clone();
                        self.push(obj)?;
                    }

                    Opcode::Pop => {
                        self.frames[self.frame_index].ip = ip + 1;
                        self.pop();
                    }

                    Opcode::True => {
                        self.frames[self.frame_index].ip = ip + 1;
                        self.push(Object::Bool(true))?;
                    }

                    Opcode::False => {
                        self.frames[self.frame_index].ip = ip + 1;
                        self.push(Object::Bool(false))?;
                    }

                    Opcode::Null => {
                        self.frames[self.frame_index].ip = ip + 1;
                        self.push(Object::Undefined)?;
                    }

                    Opcode::BinaryOp => {
                        // 1-byte operand: token byte
                        let tok_byte = ins[ip + 1];
                        self.frames[self.frame_index].ip = ip + 2;
                        let tok = byte_to_token(tok_byte);
                        let rhs = self.pop();
                        let lhs = self.pop();
                        let result = lhs.binary_op(tok, &rhs)?;
                        if self.max_allocs >= 0 {
                            self.allocs -= 1;
                            if self.allocs < 0 {
                                return Err(RuntimeError::ObjectAllocLimit);
                            }
                        }
                        self.push(result)?;
                    }

                    Opcode::Equal => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let rhs = self.pop();
                        let lhs = self.pop();
                        self.push(Object::Bool(lhs.equals(&rhs)))?;
                    }

                    Opcode::NotEqual => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let rhs = self.pop();
                        let lhs = self.pop();
                        self.push(Object::Bool(!lhs.equals(&rhs)))?;
                    }

                    Opcode::Minus => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let operand = self.pop();
                        match operand {
                            Object::Int(v) => self.push(Object::Int(-v))?,
                            Object::Float(v) => self.push(Object::Float(-v))?,
                            _ => return Err(RuntimeError::InvalidOperator),
                        }
                    }

                    Opcode::LNot => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let operand = self.pop();
                        self.push(Object::Bool(operand.is_falsy()))?;
                    }

                    Opcode::BComplement => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let operand = self.pop();
                        match operand {
                            Object::Int(v) => self.push(Object::Int(!v))?,
                            _ => return Err(RuntimeError::InvalidOperator),
                        }
                    }

                    Opcode::Jump => {
                        // 4-byte operand: jump target
                        let target = ((ins[ip + 1] as usize) << 24)
                            | ((ins[ip + 2] as usize) << 16)
                            | ((ins[ip + 3] as usize) << 8)
                            | (ins[ip + 4] as usize);
                        self.frames[self.frame_index].ip = target;
                    }

                    Opcode::JumpFalsy => {
                        let target = ((ins[ip + 1] as usize) << 24)
                            | ((ins[ip + 2] as usize) << 16)
                            | ((ins[ip + 3] as usize) << 8)
                            | (ins[ip + 4] as usize);
                        let condition = self.pop();
                        if condition.is_falsy() {
                            self.frames[self.frame_index].ip = target;
                        } else {
                            self.frames[self.frame_index].ip = ip + 5;
                        }
                    }

                    Opcode::AndJump => {
                        let target = ((ins[ip + 1] as usize) << 24)
                            | ((ins[ip + 2] as usize) << 16)
                            | ((ins[ip + 3] as usize) << 8)
                            | (ins[ip + 4] as usize);
                        let val = &self.stack[self.sp - 1];
                        if val.is_falsy() {
                            self.frames[self.frame_index].ip = target;
                        } else {
                            self.pop();
                            self.frames[self.frame_index].ip = ip + 5;
                        }
                    }

                    Opcode::OrJump => {
                        let target = ((ins[ip + 1] as usize) << 24)
                            | ((ins[ip + 2] as usize) << 16)
                            | ((ins[ip + 3] as usize) << 8)
                            | (ins[ip + 4] as usize);
                        let val = &self.stack[self.sp - 1];
                        if !val.is_falsy() {
                            self.frames[self.frame_index].ip = target;
                        } else {
                            self.pop();
                            self.frames[self.frame_index].ip = ip + 5;
                        }
                    }

                    Opcode::GetGlobal => {
                        // 2-byte operand: global index
                        let idx = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        self.frames[self.frame_index].ip = ip + 3;
                        let val = self.globals[idx].clone();
                        self.push(val)?;
                    }

                    Opcode::SetGlobal => {
                        let idx = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        self.frames[self.frame_index].ip = ip + 3;
                        let val = self.pop();
                        self.globals[idx] = val;
                    }

                    Opcode::GetLocal => {
                        // 1-byte operand: local index
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let bp = self.frames[self.frame_index].base_pointer;
                        let val = self.stack[bp + idx].clone();
                        let val = match val {
                            Object::ObjectPtr(ptr) => ptr.get(),
                            other => other,
                        };
                        self.push(val)?;
                    }

                    Opcode::SetLocal => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let val = self.pop();
                        let bp = self.frames[self.frame_index].base_pointer;
                        match &self.stack[bp + idx] {
                            Object::ObjectPtr(ptr) => {
                                ptr.set(val);
                            }
                            _ => {
                                self.stack[bp + idx] = val;
                            }
                        }
                    }

                    Opcode::DefineLocal => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let val = self.pop();
                        let bp = self.frames[self.frame_index].base_pointer;
                        if bp + idx >= self.sp {
                            self.sp = bp + idx + 1;
                        }
                        self.stack[bp + idx] = val;
                    }

                    Opcode::GetFree => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let val = self.frames[self.frame_index].free_vars[idx].clone();
                        let val = match val {
                            Object::ObjectPtr(ptr) => ptr.get(),
                            other => other,
                        };
                        self.push(val)?;
                    }

                    Opcode::SetFree => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let val = self.pop();
                        match &self.frames[self.frame_index].free_vars[idx] {
                            Object::ObjectPtr(ptr) => {
                                ptr.set(val);
                            }
                            _ => {
                                self.frames[self.frame_index].free_vars[idx] = val;
                            }
                        }
                    }

                    Opcode::GetFreePtr => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let val = self.frames[self.frame_index].free_vars[idx].clone();
                        self.push(val)?;
                    }

                    Opcode::GetLocalPtr => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let bp = self.frames[self.frame_index].base_pointer;
                        let val = self.stack[bp + idx].clone();
                        let ptr = match val {
                            Object::ObjectPtr(_) => val,
                            other => Object::ObjectPtr(ObjectPtrInner::new(other)),
                        };
                        self.stack[bp + idx] = ptr.clone();
                        self.push(ptr)?;
                    }

                    Opcode::GetBuiltin => {
                        let idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let builtin = crate::builtins::get_builtin(idx);
                        self.push(builtin)?;
                    }

                    Opcode::Array => {
                        let count = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        self.frames[self.frame_index].ip = ip + 3;
                        let start = self.sp - count;
                        let mut arr = Vec::with_capacity(count);
                        for i in start..self.sp {
                            arr.push(std::mem::replace(&mut self.stack[i], Object::Undefined));
                        }
                        self.sp -= count;
                        if self.max_allocs >= 0 {
                            self.allocs -= 1;
                            if self.allocs < 0 {
                                return Err(RuntimeError::ObjectAllocLimit);
                            }
                        }
                        self.push(Object::Array(Rc::new(arr)))?;
                    }

                    Opcode::Map => {
                        let count = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        self.frames[self.frame_index].ip = ip + 3;
                        let mut map = HashMap::with_capacity(count / 2);
                        let start = self.sp - count;
                        let mut i = start;
                        while i < self.sp {
                            let key = std::mem::replace(&mut self.stack[i], Object::Undefined);
                            let val = std::mem::replace(&mut self.stack[i + 1], Object::Undefined);
                            if let Object::String(k) = key {
                                map.insert(k.to_string(), val);
                            }
                            i += 2;
                        }
                        self.sp -= count;
                        if self.max_allocs >= 0 {
                            self.allocs -= 1;
                            if self.allocs < 0 {
                                return Err(RuntimeError::ObjectAllocLimit);
                            }
                        }
                        self.push(Object::Map(Rc::new(map)))?;
                    }

                    Opcode::Error => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let val = self.pop();
                        self.push(Object::Error(Box::new(val)))?;
                    }

                    Opcode::Immutable => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let val = self.pop();
                        self.push(val.immutable())?;
                    }

                    Opcode::Index => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let index = self.pop();
                        let left = self.pop();
                        let result = left.index_get(&index)?;
                        self.push(result)?;
                    }

                    Opcode::SliceIndex => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let high_obj = self.pop();
                        let low_obj = self.pop();
                        let left = self.pop();

                        let low = match &low_obj {
                            Object::Undefined => None,
                            Object::Int(v) => Some(*v),
                            _ => return Err(RuntimeError::InvalidIndexType(low_obj.type_name().to_string())),
                        };
                        let high = match &high_obj {
                            Object::Undefined => None,
                            Object::Int(v) => Some(*v),
                            _ => return Err(RuntimeError::InvalidIndexType(high_obj.type_name().to_string())),
                        };

                        let result = left.slice(low, high)?;
                        self.push(result)?;
                    }

                    Opcode::Call => {
                        // 2 x 1-byte operands: num_args, spread
                        let num_args = ins[ip + 1] as usize;
                        let spread = ins[ip + 2] != 0;
                        self.frames[self.frame_index].ip = ip + 3;

                        let callee_idx = self.sp - num_args - 1;
                        let callee = self.stack[callee_idx].clone();

                        match callee {
                            Object::CompiledFunction(func) => {
                                let mut actual_args = num_args;

                                // Handle spread
                                if spread && num_args > 0 {
                                    let last_arg = self.stack[self.sp - 1].clone();
                                    if let Object::Array(arr) = last_arg {
                                        self.sp -= 1;
                                        actual_args -= 1;
                                        for elem in arr.iter() {
                                            self.push(elem.clone())?;
                                            actual_args += 1;
                                        }
                                    }
                                }

                                // Handle variadic parameters
                                if func.var_args && actual_args >= func.num_params {
                                    let extra = actual_args - func.num_params + 1;
                                    let start = self.sp - extra;
                                    let var_arr: Vec<Object> = self.stack[start..self.sp].to_vec();
                                    self.sp = start;
                                    self.push(Object::Array(Rc::new(var_arr)))?;
                                    actual_args = func.num_params;
                                }

                                // Tail call optimization: if the callee is the same function
                                // as the current frame, and the next instruction is Return or
                                // Pop+Return, reuse the current frame instead of pushing a new one.
                                let is_tail_call = Rc::ptr_eq(&func, &self.frames[self.frame_index].func) && {
                                    let next_ip = ip + 3; // ip after Call instruction
                                    if next_ip < ins.len() {
                                        let next_op = ins[next_ip];
                                        next_op == Opcode::Return as u8
                                        || (next_op == Opcode::Pop as u8
                                            && next_ip + 1 < ins.len()
                                            && ins[next_ip + 1] == Opcode::Return as u8)
                                    } else {
                                        false
                                    }
                                };

                                if is_tail_call {
                                    // Reuse current frame: copy new args over the current parameters
                                    let bp = self.frames[self.frame_index].base_pointer;
                                    for p in 0..actual_args {
                                        self.stack[bp + p] = self.stack[self.sp - actual_args + p].clone();
                                    }
                                    // Clear remaining locals
                                    for p in actual_args..func.num_locals {
                                        self.stack[bp + p] = Object::Undefined;
                                    }
                                    self.sp = bp + func.num_locals;
                                    // Reset IP to beginning of function
                                    self.frames[self.frame_index].ip = 0;
                                    continue 'outer;
                                }

                                // Push frame (normal non-tail call)
                                if self.frame_index >= MAX_FRAMES - 1 {
                                    return Err(RuntimeError::StackOverflow);
                                }

                                let bp = self.sp - actual_args;
                                let new_sp = bp + func.num_locals;
                                while self.sp < new_sp {
                                    self.stack[self.sp] = Object::Undefined;
                                    self.sp += 1;
                                }

                                let new_frame = Frame::new(func.clone(), bp, func.free.clone());
                                self.frames.push(new_frame);
                                self.frame_index += 1;
                                // Break inner loop to re-read func/instructions for new frame
                                continue 'outer;
                            }
                            Object::BuiltinFunction(builtin) => {
                                let args_start = self.sp - num_args;
                                // Pass the stack slice directly to builtins (mutable for in-place ops like append)
                                let result = (builtin.func)(&mut self.stack[args_start..self.sp])?;
                                self.sp = callee_idx;
                                self.push(result)?;
                            }
                            Object::UserFunction(user_func) => {
                                let args_start = self.sp - num_args;
                                let args: Vec<Object> = self.stack[args_start..self.sp].to_vec();
                                self.sp = callee_idx;
                                let result = (user_func.func)(&args)?;
                                self.push(result)?;
                            }
                            _ => {
                                return Err(RuntimeError::NotCallable(callee.type_name().to_string()));
                            }
                        }
                    }

                    Opcode::Return => {
                        let has_return_value = ins[ip + 1] != 0;

                        let return_val = if has_return_value {
                            self.pop()
                        } else {
                            Object::Undefined
                        };

                        let bp = self.frames[self.frame_index].base_pointer;
                        self.sp = bp.saturating_sub(1);

                        self.frames.pop();
                        self.frame_index -= 1;

                        self.push(return_val)?;
                        // Break inner loop to re-read func/instructions for parent frame
                        continue 'outer;
                    }

                    Opcode::Closure => {
                        // 2-byte + 1-byte operands
                        let const_idx = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        let num_free = ins[ip + 3] as usize;
                        self.frames[self.frame_index].ip = ip + 4;

                        let func = match &self.constants[const_idx] {
                            Object::CompiledFunction(f) => f.clone(),
                            _ => return Err(RuntimeError::Custom("not a function".into())),
                        };

                        let mut free = Vec::with_capacity(num_free);
                        for i in 0..num_free {
                            free.push(self.stack[self.sp - num_free + i].clone());
                        }
                        self.sp -= num_free;

                        let mut new_func = (*func).clone();
                        new_func.free = free.clone();

                        let closure_func = Rc::new(new_func);
                        self.push(Object::CompiledFunction(closure_func))?;
                    }

                    Opcode::IteratorInit => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let iterable = self.pop();
                        let iterator = create_iterator(iterable)?;
                        self.push(iterator)?;
                    }

                    Opcode::IteratorNext => {
                        let local_idx = ins[ip + 1] as usize;
                        self.frames[self.frame_index].ip = ip + 2;
                        let bp = self.frames[self.frame_index].base_pointer;
                        // Take the iterator out of its slot (avoids clone, keeps refcount at 1)
                        let mut iter = std::mem::replace(&mut self.stack[bp + local_idx], Object::Undefined);
                        let has_more = advance_iterator_mut(&mut iter);
                        self.stack[bp + local_idx] = iter;
                        self.push(Object::Bool(has_more))?;
                    }

                    Opcode::IteratorKey => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let iter = self.pop();
                        let key = iterator_key(&iter);
                        self.push(key)?;
                    }

                    Opcode::IteratorValue => {
                        self.frames[self.frame_index].ip = ip + 1;
                        let iter = self.pop();
                        let val = iterator_value(&iter);
                        self.push(val)?;
                    }

                    Opcode::SetSelGlobal => {
                        // 2-byte + 1-byte operands
                        let global_idx = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        let num_sels = ins[ip + 3] as usize;
                        self.frames[self.frame_index].ip = ip + 4;
                        self.set_selector_global(global_idx, num_sels)?;
                    }

                    Opcode::SetSelLocal => {
                        // 2 x 1-byte operands
                        let local_idx = ins[ip + 1] as usize;
                        let num_sels = ins[ip + 2] as usize;
                        self.frames[self.frame_index].ip = ip + 3;
                        self.set_selector_local(local_idx, num_sels)?;
                    }

                    Opcode::SetSelFree => {
                        let free_idx = ins[ip + 1] as usize;
                        let num_sels = ins[ip + 2] as usize;
                        self.frames[self.frame_index].ip = ip + 3;
                        self.set_selector_free(free_idx, num_sels)?;
                    }

                    Opcode::AppendLocal => {
                        // 2 x 1-byte operands: local_idx, num_items
                        let idx = ins[ip + 1] as usize;
                        let num_items = ins[ip + 2] as usize;
                        self.frames[self.frame_index].ip = ip + 3;
                        let bp = self.frames[self.frame_index].base_pointer;

                        // Take the array out of its local slot (refcount becomes 1)
                        let mut arr_obj = std::mem::replace(&mut self.stack[bp + idx], Object::Undefined);

                        // Handle ObjectPtr (closure-captured variable)
                        let is_ptr = matches!(&arr_obj, Object::ObjectPtr(_));
                        if is_ptr {
                            if let Object::ObjectPtr(ptr) = &arr_obj {
                                let mut inner = ptr.get();
                                if let Object::Array(ref mut arc) = inner {
                                    let vec = Rc::make_mut(arc);
                                    let items_start = self.sp - num_items;
                                    for i in items_start..self.sp {
                                        vec.push(std::mem::replace(&mut self.stack[i], Object::Undefined));
                                    }
                                    self.sp = items_start;
                                }
                                ptr.set(inner);
                                self.stack[bp + idx] = arr_obj;
                            }
                        } else if let Object::Array(ref mut arc) = arr_obj {
                            // Direct local: refcount == 1, mutate in place with zero allocation
                            let vec = Rc::make_mut(arc);
                            let items_start = self.sp - num_items;
                            for i in items_start..self.sp {
                                vec.push(std::mem::replace(&mut self.stack[i], Object::Undefined));
                            }
                            self.sp = items_start;
                            self.stack[bp + idx] = arr_obj;
                        } else {
                            // Not an array — fall back: put it back and skip items
                            self.stack[bp + idx] = arr_obj;
                            self.sp -= num_items;
                        }
                    }

                    Opcode::AppendGlobal => {
                        // 2-byte + 1-byte operands: global_idx, num_items
                        let global_idx = ((ins[ip + 1] as usize) << 8) | (ins[ip + 2] as usize);
                        let num_items = ins[ip + 3] as usize;
                        self.frames[self.frame_index].ip = ip + 4;

                        // Take the array out of the global slot (refcount becomes 1)
                        let mut arr_obj = std::mem::replace(&mut self.globals[global_idx], Object::Undefined);

                        if let Object::Array(ref mut arc) = arr_obj {
                            // refcount == 1, mutate in place
                            let vec = Rc::make_mut(arc);
                            let items_start = self.sp - num_items;
                            for i in items_start..self.sp {
                                vec.push(std::mem::replace(&mut self.stack[i], Object::Undefined));
                            }
                            self.sp = items_start;
                        } else {
                            // Not an array — skip items
                            self.sp -= num_items;
                        }
                        self.globals[global_idx] = arr_obj;
                    }

                    Opcode::Suspend => {
                        return Ok(());
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn push(&mut self, obj: Object) -> Result<(), RuntimeError> {
        if self.sp >= STACK_SIZE {
            return Err(RuntimeError::StackOverflow);
        }
        self.stack[self.sp] = obj;
        self.sp += 1;
        Ok(())
    }

    #[inline(always)]
    fn pop(&mut self) -> Object {
        if self.sp == 0 {
            return Object::Undefined;
        }
        self.sp -= 1;
        std::mem::replace(&mut self.stack[self.sp], Object::Undefined)
    }

    fn set_selector_global(&mut self, global_idx: usize, num_sels: usize) -> Result<(), RuntimeError> {
        if num_sels == 1 {
            let selector = self.pop();
            let value = self.pop();
            // Take the target out (refcount stays 1), mutate in place, put it back
            let mut target = std::mem::replace(&mut self.globals[global_idx], Object::Undefined);
            target.index_set_mut(&selector, value)?;
            self.globals[global_idx] = target;
        } else {
            let mut selectors = Vec::with_capacity(num_sels);
            for _ in 0..num_sels {
                selectors.push(self.pop());
            }
            let value = self.pop();
            selectors.reverse();
            let target = std::mem::replace(&mut self.globals[global_idx], Object::Undefined);
            let result = self.nested_index_set(target, &selectors, value)?;
            self.globals[global_idx] = result;
        }
        Ok(())
    }

    fn set_selector_local(&mut self, local_idx: usize, num_sels: usize) -> Result<(), RuntimeError> {
        let bp = self.frames[self.frame_index].base_pointer;
        if num_sels == 1 {
            let selector = self.pop();
            let value = self.pop();
            let mut target = std::mem::replace(&mut self.stack[bp + local_idx], Object::Undefined);
            target.index_set_mut(&selector, value)?;
            self.stack[bp + local_idx] = target;
        } else {
            let mut selectors = Vec::with_capacity(num_sels);
            for _ in 0..num_sels {
                selectors.push(self.pop());
            }
            let value = self.pop();
            selectors.reverse();
            let target = std::mem::replace(&mut self.stack[bp + local_idx], Object::Undefined);
            let result = self.nested_index_set(target, &selectors, value)?;
            self.stack[bp + local_idx] = result;
        }
        Ok(())
    }

    fn set_selector_free(&mut self, free_idx: usize, num_sels: usize) -> Result<(), RuntimeError> {
        let mut selectors = Vec::with_capacity(num_sels);
        for _ in 0..num_sels {
            selectors.push(self.pop());
        }
        let value = self.pop();
        selectors.reverse();

        let free_var = self.frames[self.frame_index].free_vars[free_idx].clone();
        match &free_var {
            Object::ObjectPtr(ptr) => {
                if selectors.len() == 1 {
                    let mut target = ptr.get();
                    target.index_set_mut(&selectors[0], value)?;
                    ptr.set(target);
                } else {
                    let target = ptr.get();
                    let result = self.nested_index_set(target, &selectors, value)?;
                    ptr.set(result);
                }
            }
            _ => {
                let result = self.nested_index_set(free_var, &selectors, value)?;
                self.frames[self.frame_index].free_vars[free_idx] = result;
            }
        }
        Ok(())
    }

    /// Navigate through nested selectors and set the value.
    fn nested_index_set(&self, target: Object, selectors: &[Object], value: Object) -> Result<Object, RuntimeError> {
        if selectors.len() == 1 {
            target.index_set(&selectors[0], value)
        } else if selectors.len() == 2 {
            let intermediate = target.index_get(&selectors[0])?;
            let new_intermediate = intermediate.index_set(&selectors[1], value)?;
            target.index_set(&selectors[0], new_intermediate)
        } else {
            Err(RuntimeError::Custom("too many selector levels".to_string()))
        }
    }

    pub fn stack_top(&self) -> Option<&Object> {
        if self.sp > 0 {
            Some(&self.stack[self.sp - 1])
        } else {
            None
        }
    }
}

// =========== Iterator support ===========

/// Internal iterator representation stored as a Map object.
fn create_iterator(obj: Object) -> Result<Object, RuntimeError> {
    match obj {
        Object::Array(arr) => {
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("array")));
            state.insert("_index".to_string(), Object::Int(-1));
            state.insert("_data".to_string(), Object::Array(arr));
            Ok(Object::Map(Rc::new(state)))
        }
        Object::ImmutableArray(arr) => {
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("array")));
            state.insert("_index".to_string(), Object::Int(-1));
            state.insert("_data".to_string(), Object::ImmutableArray(arr));
            Ok(Object::Map(Rc::new(state)))
        }
        Object::Map(m) => {
            let mut keys: Vec<String> = m.keys().cloned().collect();
            keys.sort();
            let key_objects: Vec<Object> = keys.iter().map(|k| Object::String(Rc::from(k.as_str()))).collect();
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("map")));
            state.insert("_index".to_string(), Object::Int(-1));
            state.insert("_data".to_string(), Object::Map(m));
            state.insert("_keys".to_string(), Object::Array(Rc::new(key_objects)));
            Ok(Object::Map(Rc::new(state)))
        }
        Object::ImmutableMap(m) => {
            let mut keys: Vec<String> = m.keys().cloned().collect();
            keys.sort();
            let key_objects: Vec<Object> = keys.iter().map(|k| Object::String(Rc::from(k.as_str()))).collect();
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("map")));
            state.insert("_index".to_string(), Object::Int(-1));
            state.insert("_data".to_string(), Object::ImmutableMap(m));
            state.insert("_keys".to_string(), Object::Array(Rc::new(key_objects)));
            Ok(Object::Map(Rc::new(state)))
        }
        Object::String(s) => {
            let chars: Vec<Object> = s.chars().map(|c| Object::Char(c)).collect();
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("string")));
            state.insert("_index".to_string(), Object::Int(-1));
            state.insert("_data".to_string(), Object::Array(Rc::new(chars)));
            Ok(Object::Map(Rc::new(state)))
        }
        Object::Bytes(b) => {
            let items: Vec<Object> = b.iter().map(|&byte| Object::Int(byte as i64)).collect();
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("bytes")));
            state.insert("_index".to_string(), Object::Int(-1));
            state.insert("_data".to_string(), Object::Array(Rc::new(items)));
            Ok(Object::Map(Rc::new(state)))
        }
        Object::Undefined => {
            let mut state = HashMap::new();
            state.insert("_type".to_string(), Object::String(Rc::from("empty")));
            state.insert("_index".to_string(), Object::Int(-1));
            Ok(Object::Map(Rc::new(state)))
        }
        _ => Err(RuntimeError::Custom(format!("{} is not iterable", obj.type_name()))),
    }
}

/// Advance iterator in place using Rc::make_mut (zero-copy when refcount == 1).
/// (Previously Arc::make_mut, switched to Rc for single-threaded VM)
fn advance_iterator_mut(iter: &mut Object) -> bool {
    if let Object::Map(m) = iter {
        let idx = match Rc::as_ref(m).get("_index") {
            Some(Object::Int(i)) => *i,
            _ => return false,
        };
        let new_idx = idx + 1;

        let data_len = match Rc::as_ref(m).get("_data") {
            Some(Object::Array(arr)) | Some(Object::ImmutableArray(arr)) => arr.len() as i64,
            Some(Object::Map(map)) | Some(Object::ImmutableMap(map)) => {
                match Rc::as_ref(m).get("_keys") {
                    Some(Object::Array(keys)) => keys.len() as i64,
                    _ => map.len() as i64,
                }
            }
            _ => 0,
        };

        if new_idx >= data_len {
            return false;
        }

        // Mutate in place — Rc::make_mut only clones if refcount > 1
        Rc::make_mut(m).insert("_index".to_string(), Object::Int(new_idx));
        true
    } else {
        false
    }
}

fn iterator_key(iter: &Object) -> Object {
    if let Object::Map(m) = iter {
        let idx = match m.get("_index") {
            Some(Object::Int(i)) => *i,
            _ => return Object::Undefined,
        };
        let iter_type = match m.get("_type") {
            Some(Object::String(s)) => s.as_ref(),
            _ => return Object::Undefined,
        };
        match iter_type {
            "map" => {
                if let Some(Object::Array(keys)) = m.get("_keys") {
                    keys.get(idx as usize).cloned().unwrap_or(Object::Undefined)
                } else {
                    Object::Int(idx)
                }
            }
            _ => Object::Int(idx),
        }
    } else {
        Object::Undefined
    }
}

fn iterator_value(iter: &Object) -> Object {
    if let Object::Map(m) = iter {
        let idx = match m.get("_index") {
            Some(Object::Int(i)) => *i,
            _ => return Object::Undefined,
        };
        let iter_type = match m.get("_type") {
            Some(Object::String(s)) => s.as_ref(),
            _ => return Object::Undefined,
        };
        match iter_type {
            "map" => {
                if let Some(Object::Array(keys)) = m.get("_keys") {
                    if let Some(Object::String(key)) = keys.get(idx as usize) {
                        if let Some(data) = m.get("_data") {
                            return data.index_get(&Object::String(key.clone())).unwrap_or(Object::Undefined);
                        }
                    }
                }
                Object::Undefined
            }
            "array" | "string" | "bytes" => {
                if let Some(Object::Array(arr)) = m.get("_data") {
                    arr.get(idx as usize).cloned().unwrap_or(Object::Undefined)
                } else if let Some(Object::ImmutableArray(arr)) = m.get("_data") {
                    arr.get(idx as usize).cloned().unwrap_or(Object::Undefined)
                } else {
                    Object::Undefined
                }
            }
            _ => Object::Undefined,
        }
    } else {
        Object::Undefined
    }
}

/// Convert a token byte back to Token enum for BinaryOp dispatch.
#[inline(always)]
fn byte_to_token(b: u8) -> Token {
    unsafe { std::mem::transmute(b) }
}
