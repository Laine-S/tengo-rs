use std::fmt;

/// Position in source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pos(pub usize);

impl Pos {
    pub const NO_POS: Pos = Pos(0);

    pub fn is_valid(&self) -> bool {
        self.0 != 0
    }
}

/// Source file position with file, line, column.
#[derive(Debug, Clone)]
pub struct SourceFilePos {
    pub filename: String,
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl SourceFilePos {
    pub fn is_valid(&self) -> bool {
        self.line > 0
    }
}

impl fmt::Display for SourceFilePos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.filename.is_empty() {
            write!(f, "{}:", self.filename)?;
        }
        if self.is_valid() {
            write!(f, "{}:{}", self.line, self.column)
        } else {
            write!(f, "-")
        }
    }
}

/// A source file for position tracking.
#[derive(Debug, Clone)]
pub struct SourceFile {
    pub name: String,
    pub base: usize,
    pub size: usize,
    pub lines: Vec<usize>,
}

impl SourceFile {
    pub fn new(name: String, base: usize, size: usize) -> Self {
        Self {
            name,
            base,
            size,
            lines: vec![0],
        }
    }

    pub fn add_line(&mut self, offset: usize) {
        if let Some(&last) = self.lines.last() {
            if offset > last {
                self.lines.push(offset);
            }
        }
    }

    pub fn line_start(&self, line: usize) -> Pos {
        if line < 1 || line > self.lines.len() {
            return Pos::NO_POS;
        }
        Pos(self.base + self.lines[line - 1])
    }

    pub fn file_set_pos(&self, offset: usize) -> Pos {
        Pos(self.base + offset)
    }

    pub fn position(&self, p: Pos) -> SourceFilePos {
        if p.0 < self.base || p.0 > self.base + self.size {
            return SourceFilePos {
                filename: self.name.clone(),
                offset: 0,
                line: 0,
                column: 0,
            };
        }
        let offset = p.0 - self.base;
        let (line, col) = self.unpack(offset);
        SourceFilePos {
            filename: self.name.clone(),
            offset,
            line,
            column: col,
        }
    }

    fn unpack(&self, offset: usize) -> (usize, usize) {
        // Binary search for the line
        let mut lo = 0usize;
        let mut hi = self.lines.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.lines[mid] <= offset {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let line = lo; // 1-based
        let col = offset - self.lines[line - 1] + 1;
        (line, col)
    }
}

/// Collection of source files.
#[derive(Debug, Clone, Default)]
pub struct SourceFileSet {
    pub base: usize,
    pub files: Vec<SourceFile>,
}

impl SourceFileSet {
    pub fn new() -> Self {
        Self {
            base: 1,
            files: Vec::new(),
        }
    }

    pub fn add_file(&mut self, name: String, size: usize) -> usize {
        let base = self.base;
        let file = SourceFile::new(name, base, size);
        self.files.push(file);
        self.base += size + 1;
        self.files.len() - 1
    }

    pub fn file(&self, index: usize) -> &SourceFile {
        &self.files[index]
    }

    pub fn file_mut(&mut self, index: usize) -> &mut SourceFile {
        &mut self.files[index]
    }

    pub fn position(&self, p: Pos) -> SourceFilePos {
        for file in self.files.iter().rev() {
            if p.0 >= file.base {
                return file.position(p);
            }
        }
        SourceFilePos {
            filename: String::new(),
            offset: 0,
            line: 0,
            column: 0,
        }
    }
}

/// Runtime error types.
#[derive(Debug, Clone)]
pub enum TengoError {
    Parse(ParseError),
    Compile(CompileError),
    Runtime(RuntimeError),
}

impl fmt::Display for TengoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TengoError::Parse(e) => write!(f, "Parse Error: {}", e),
            TengoError::Compile(e) => write!(f, "Compile Error: {}", e),
            TengoError::Runtime(e) => write!(f, "Runtime Error: {}", e),
        }
    }
}

impl std::error::Error for TengoError {}

#[derive(Debug, Clone)]
pub struct ParseError {
    pub pos: SourceFilePos,
    pub msg: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.pos, self.msg)
    }
}

#[derive(Debug, Clone)]
pub struct CompileError {
    pub pos: SourceFilePos,
    pub msg: String,
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.pos, self.msg)
    }
}

#[derive(Debug, Clone)]
pub enum RuntimeError {
    StackOverflow,
    ObjectAllocLimit,
    IndexOutOfBounds,
    InvalidIndexType(String),
    InvalidIndexValueType,
    InvalidIndexOnError,
    InvalidOperator,
    WrongNumArguments { expected: usize, got: usize },
    BytesLimit,
    StringLimit,
    NotIndexable(String),
    NotIndexAssignable(String),
    NotImplemented,
    InvalidRangeStep,
    InvalidArgumentType { name: String, expected: String, found: String },
    NotCallable(String),
    Custom(String),
    TypeConversion(String),
    DivisionByZero,
    InvalidSelector,
    CyclicImport(String),
    ModuleNotFound(String),
    Aborted,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuntimeError::StackOverflow => write!(f, "stack overflow"),
            RuntimeError::ObjectAllocLimit => write!(f, "object allocation limit exceeded"),
            RuntimeError::IndexOutOfBounds => write!(f, "index out of bounds"),
            RuntimeError::InvalidIndexType(t) => write!(f, "invalid index type: {}", t),
            RuntimeError::InvalidIndexValueType => write!(f, "invalid index value type"),
            RuntimeError::InvalidIndexOnError => write!(f, "invalid index on error"),
            RuntimeError::InvalidOperator => write!(f, "invalid operator"),
            RuntimeError::WrongNumArguments { expected, got } => {
                write!(f, "wrong number of arguments: want={}, got={}", expected, got)
            }
            RuntimeError::BytesLimit => write!(f, "exceeding bytes size limit"),
            RuntimeError::StringLimit => write!(f, "exceeding string size limit"),
            RuntimeError::NotIndexable(t) => write!(f, "not indexable: {}", t),
            RuntimeError::NotIndexAssignable(t) => write!(f, "not index-assignable: {}", t),
            RuntimeError::NotImplemented => write!(f, "not implemented"),
            RuntimeError::InvalidRangeStep => write!(f, "range step must be > 0"),
            RuntimeError::InvalidArgumentType { name, expected, found } => {
                write!(f, "invalid type for argument '{}': expected {}, found {}", name, expected, found)
            }
            RuntimeError::NotCallable(t) => write!(f, "not callable: {}", t),
            RuntimeError::Custom(msg) => write!(f, "{}", msg),
            RuntimeError::TypeConversion(msg) => write!(f, "type conversion error: {}", msg),
            RuntimeError::DivisionByZero => write!(f, "division by zero"),
            RuntimeError::InvalidSelector => write!(f, "invalid selector"),
            RuntimeError::CyclicImport(name) => write!(f, "cyclic module import: {}", name),
            RuntimeError::ModuleNotFound(name) => write!(f, "module not found: {}", name),
            RuntimeError::Aborted => write!(f, "execution aborted"),
        }
    }
}

impl std::error::Error for RuntimeError {}

/// Convert RuntimeError to TengoError.
impl From<RuntimeError> for TengoError {
    fn from(e: RuntimeError) -> Self {
        TengoError::Runtime(e)
    }
}

impl From<ParseError> for TengoError {
    fn from(e: ParseError) -> Self {
        TengoError::Parse(e)
    }
}

impl From<CompileError> for TengoError {
    fn from(e: CompileError) -> Self {
        TengoError::Compile(e)
    }
}
