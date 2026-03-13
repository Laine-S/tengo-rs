/// Opcode represents a single byte operation code for the VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    Constant = 0,
    BComplement,
    Pop,
    True,
    False,
    Equal,
    NotEqual,
    Minus,
    LNot,
    JumpFalsy,
    AndJump,
    OrJump,
    Jump,
    Null,
    Array,
    Map,
    Error,
    Immutable,
    Index,
    SliceIndex,
    Call,
    Return,
    GetGlobal,
    SetGlobal,
    SetSelGlobal,
    GetLocal,
    SetLocal,
    DefineLocal,
    SetSelLocal,
    GetFreePtr,
    GetFree,
    SetFree,
    GetLocalPtr,
    SetSelFree,
    GetBuiltin,
    Closure,
    IteratorInit,
    IteratorNext,
    IteratorKey,
    IteratorValue,
    BinaryOp,
    Suspend,
    /// Optimized append for local variables: takes array from local slot,
    /// appends items in-place (Arc refcount=1), puts it back.
    AppendLocal,
    /// Optimized append for global variables.
    AppendGlobal,
}

impl Opcode {
    pub fn from_byte(b: u8) -> Option<Self> {
        if b <= Opcode::AppendGlobal as u8 {
            Some(unsafe { std::mem::transmute(b) })
        } else {
            None
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Opcode::Constant => "CONST",
            Opcode::Pop => "POP",
            Opcode::True => "TRUE",
            Opcode::False => "FALSE",
            Opcode::BComplement => "NEG",
            Opcode::Equal => "EQL",
            Opcode::NotEqual => "NEQ",
            Opcode::Minus => "NEG",
            Opcode::LNot => "NOT",
            Opcode::JumpFalsy => "JMPF",
            Opcode::AndJump => "ANDJMP",
            Opcode::OrJump => "ORJMP",
            Opcode::Jump => "JMP",
            Opcode::Null => "NULL",
            Opcode::GetGlobal => "GETG",
            Opcode::SetGlobal => "SETG",
            Opcode::SetSelGlobal => "SETSG",
            Opcode::Array => "ARR",
            Opcode::Map => "MAP",
            Opcode::Error => "ERROR",
            Opcode::Immutable => "IMMUT",
            Opcode::Index => "INDEX",
            Opcode::SliceIndex => "SLICE",
            Opcode::Call => "CALL",
            Opcode::Return => "RET",
            Opcode::GetLocal => "GETL",
            Opcode::SetLocal => "SETL",
            Opcode::DefineLocal => "DEFL",
            Opcode::SetSelLocal => "SETSL",
            Opcode::GetBuiltin => "BUILTIN",
            Opcode::Closure => "CLOSURE",
            Opcode::GetFreePtr => "GETFP",
            Opcode::GetFree => "GETF",
            Opcode::SetFree => "SETF",
            Opcode::GetLocalPtr => "GETLP",
            Opcode::SetSelFree => "SETSF",
            Opcode::IteratorInit => "ITER",
            Opcode::IteratorNext => "ITNXT",
            Opcode::IteratorKey => "ITKEY",
            Opcode::IteratorValue => "ITVAL",
            Opcode::BinaryOp => "BINARYOP",
            Opcode::Suspend => "SUSPEND",
            Opcode::AppendLocal => "APPENDL",
            Opcode::AppendGlobal => "APPENDG",
        }
    }

    /// Returns the operand widths for this opcode.
    pub fn operand_widths(&self) -> &'static [u8] {
        match self {
            Opcode::Constant => &[2],
            Opcode::Pop => &[],
            Opcode::True => &[],
            Opcode::False => &[],
            Opcode::BComplement => &[],
            Opcode::Equal => &[],
            Opcode::NotEqual => &[],
            Opcode::Minus => &[],
            Opcode::LNot => &[],
            Opcode::JumpFalsy => &[4],
            Opcode::AndJump => &[4],
            Opcode::OrJump => &[4],
            Opcode::Jump => &[4],
            Opcode::Null => &[],
            Opcode::GetGlobal => &[2],
            Opcode::SetGlobal => &[2],
            Opcode::SetSelGlobal => &[2, 1],
            Opcode::Array => &[2],
            Opcode::Map => &[2],
            Opcode::Error => &[],
            Opcode::Immutable => &[],
            Opcode::Index => &[],
            Opcode::SliceIndex => &[],
            Opcode::Call => &[1, 1],
            Opcode::Return => &[1],
            Opcode::GetLocal => &[1],
            Opcode::SetLocal => &[1],
            Opcode::DefineLocal => &[1],
            Opcode::SetSelLocal => &[1, 1],
            Opcode::GetBuiltin => &[1],
            Opcode::Closure => &[2, 1],
            Opcode::GetFreePtr => &[1],
            Opcode::GetFree => &[1],
            Opcode::SetFree => &[1],
            Opcode::GetLocalPtr => &[1],
            Opcode::SetSelFree => &[1, 1],
            Opcode::IteratorInit => &[],
            Opcode::IteratorNext => &[1],
            Opcode::IteratorKey => &[],
            Opcode::IteratorValue => &[],
            Opcode::BinaryOp => &[1],
            Opcode::Suspend => &[],
            Opcode::AppendLocal => &[1, 1],  // local_idx, num_items
            Opcode::AppendGlobal => &[2, 1], // global_idx, num_items
        }
    }
}

/// Make an instruction from an opcode and operands.
pub fn make_instruction(opcode: Opcode, operands: &[i32]) -> Vec<u8> {
    let widths = opcode.operand_widths();
    let total_len: usize = 1 + widths.iter().map(|&w| w as usize).sum::<usize>();
    let mut instruction = Vec::with_capacity(total_len);
    instruction.push(opcode as u8);

    for (i, &o) in operands.iter().enumerate() {
        if i >= widths.len() {
            break;
        }
        match widths[i] {
            1 => {
                instruction.push(o as u8);
            }
            2 => {
                let n = o as u16;
                instruction.push((n >> 8) as u8);
                instruction.push(n as u8);
            }
            4 => {
                let n = o as u32;
                instruction.push((n >> 24) as u8);
                instruction.push((n >> 16) as u8);
                instruction.push((n >> 8) as u8);
                instruction.push(n as u8);
            }
            _ => {}
        }
    }
    instruction
}

/// Read operands from bytecode at the given position.
/// Returns a fixed-size array to avoid heap allocation (hot path).
#[inline(always)]
pub fn read_operands(opcode: Opcode, ins: &[u8]) -> ([i32; 2], usize) {
    let widths = opcode.operand_widths();
    let mut operands = [0i32; 2];
    let mut offset = 0usize;

    for (i, &width) in widths.iter().enumerate() {
        operands[i] = match width {
            1 => {
                let v = ins[offset] as i32;
                offset += 1;
                v
            }
            2 => {
                let v = ((ins[offset] as i32) << 8) | (ins[offset + 1] as i32);
                offset += 2;
                v
            }
            4 => {
                let v = ((ins[offset] as i32) << 24)
                    | ((ins[offset + 1] as i32) << 16)
                    | ((ins[offset + 2] as i32) << 8)
                    | (ins[offset + 3] as i32);
                offset += 4;
                v
            }
            _ => 0,
        };
    }
    (operands, offset)
}

/// Format bytecode instructions as human-readable strings.
pub fn format_instructions(bytecode: &[u8], pos_offset: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytecode.len() {
        if let Some(opcode) = Opcode::from_byte(bytecode[i]) {
            let (operands, read) = read_operands(opcode, &bytecode[i + 1..]);
            let s = match opcode.operand_widths().len() {
                0 => format!("{:04} {:<7}", pos_offset + i, opcode.name()),
                1 => format!("{:04} {:<7} {:<5}", pos_offset + i, opcode.name(), operands[0]),
                2 => format!(
                    "{:04} {:<7} {:<5} {:<5}",
                    pos_offset + i,
                    opcode.name(),
                    operands[0],
                    operands[1]
                ),
                _ => format!("{:04} {:<7}", pos_offset + i, opcode.name()),
            };
            out.push(s);
            i += 1 + read;
        } else {
            i += 1;
        }
    }
    out
}
