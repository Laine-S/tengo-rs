use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::error::RuntimeError;
use crate::token::Token;

pub const MAX_STRING_LEN: usize = 2_147_483_647; // 2GB
pub const MAX_BYTES_LEN: usize = 2_147_483_647;

/// Object represents a runtime value in Tengo.
/// Using an enum (tagged union) for maximum performance - no vtable, no heap for small types.
#[derive(Clone)]
pub enum Object {
    Int(i64),
    Float(f64),
    String(Rc<str>),
    Bool(bool),
    Char(char),
    Bytes(Rc<Vec<u8>>),
    Array(Rc<Vec<Object>>),
    ImmutableArray(Rc<Vec<Object>>),
    Map(Rc<HashMap<String, Object>>),
    ImmutableMap(Rc<HashMap<String, Object>>),
    Error(Box<Object>),
    Time(chrono::DateTime<chrono::Utc>),
    Undefined,
    CompiledFunction(Rc<CompiledFunc>),
    BuiltinFunction(BuiltinFunc),
    UserFunction(UserFunc),
    /// Pointer for closures - points to a slot in an array.
    ObjectPtr(ObjectPtrInner),
}

impl fmt::Debug for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Object({})", self.type_name())
    }
}

/// A compiled function's bytecode and metadata.
#[derive(Debug, Clone)]
pub struct CompiledFunc {
    pub instructions: Vec<u8>,
    pub num_locals: usize,
    pub num_params: usize,
    pub var_args: bool,
    pub source_map: HashMap<usize, usize>, // instruction offset -> source position
    pub free: Vec<Object>,
}

impl CompiledFunc {
    pub fn source_pos(&self, ip: usize) -> usize {
        self.source_map.get(&ip).copied().unwrap_or(0)
    }
}

/// Built-in function type.
#[derive(Clone)]
pub struct BuiltinFunc {
    pub name: &'static str,
    pub func: fn(args: &mut [Object]) -> Result<Object, RuntimeError>,
}

impl fmt::Debug for BuiltinFunc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "builtin:{}", self.name)
    }
}

/// User-defined callable function (Go-interop style).
#[derive(Clone)]
pub struct UserFunc {
    pub name: String,
    pub func: Rc<dyn Fn(&[Object]) -> Result<Object, RuntimeError>>,
}

impl fmt::Debug for UserFunc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "user:{}", self.name)
    }
}

/// Object pointer for closures (free variable capture).
/// Uses Rc<RefCell<>> for shared mutable state (single-threaded VM, no lock overhead).
#[derive(Clone)]
pub struct ObjectPtrInner {
    pub value: Rc<RefCell<Object>>,
}

impl fmt::Debug for ObjectPtrInner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ObjectPtr({:?})", self.get())
    }
}

impl ObjectPtrInner {
    pub fn new(val: Object) -> Self {
        ObjectPtrInner {
            value: Rc::new(RefCell::new(val)),
        }
    }

    pub fn get(&self) -> Object {
        self.value.borrow().clone()
    }

    pub fn set(&self, val: Object) {
        *self.value.borrow_mut() = val;
    }
}

impl Object {
    pub fn type_name(&self) -> &'static str {
        match self {
            Object::Int(_) => "int",
            Object::Float(_) => "float",
            Object::String(_) => "string",
            Object::Bool(_) => "bool",
            Object::Char(_) => "char",
            Object::Bytes(_) => "bytes",
            Object::Array(_) => "array",
            Object::ImmutableArray(_) => "immutable-array",
            Object::Map(_) => "map",
            Object::ImmutableMap(_) => "immutable-map",
            Object::Error(_) => "error",
            Object::Time(_) => "time",
            Object::Undefined => "undefined",
            Object::CompiledFunction(_) => "compiled-function",
            Object::BuiltinFunction(_) => "builtin-function",
            Object::UserFunction(_) => "user-function",
            Object::ObjectPtr(_) => "object-ptr",
        }
    }

    pub fn string_value(&self) -> String {
        match self {
            Object::Int(v) => v.to_string(),
            Object::Float(v) => {
                if v.is_nan() {
                    "NaN".to_string()
                } else if v.is_infinite() {
                    if *v > 0.0 { "+Inf".to_string() } else { "-Inf".to_string() }
                } else {
                    format!("{}", v)
                }
            }
            Object::String(s) => s.to_string(),
            Object::Bool(v) => v.to_string(),
            Object::Char(c) => c.to_string(),
            Object::Bytes(b) => format!("{:?}", &**b),
            Object::Array(arr) => {
                let items: Vec<String> = arr.iter().map(|o| o.string_value()).collect();
                format!("[{}]", items.join(", "))
            }
            Object::ImmutableArray(arr) => {
                let items: Vec<String> = arr.iter().map(|o| o.string_value()).collect();
                format!("[{}]", items.join(", "))
            }
            Object::Map(m) => {
                let items: Vec<String> = m.iter()
                    .map(|(k, v)| format!("{}: {}", k, v.string_value()))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Object::ImmutableMap(m) => {
                let items: Vec<String> = m.iter()
                    .map(|(k, v)| format!("{}: {}", k, v.string_value()))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Object::Error(e) => format!("error: {}", e.string_value()),
            Object::Time(t) => t.to_rfc3339(),
            Object::Undefined => "undefined".to_string(),
            Object::CompiledFunction(_) => "<compiled-function>".to_string(),
            Object::BuiltinFunction(f) => format!("<builtin-function:{}>", f.name),
            Object::UserFunction(f) => format!("<user-function:{}>", f.name),
            Object::ObjectPtr(p) => p.get().string_value(),
        }
    }

    pub fn is_falsy(&self) -> bool {
        match self {
            Object::Int(v) => *v == 0,
            Object::Float(v) => v.is_nan() || *v == 0.0,
            Object::String(s) => s.is_empty(),
            Object::Bool(v) => !v,
            Object::Char(c) => *c == '\0',
            Object::Bytes(b) => b.is_empty(),
            Object::Array(a) => a.is_empty(),
            Object::ImmutableArray(a) => a.is_empty(),
            Object::Map(m) => m.is_empty(),
            Object::ImmutableMap(m) => m.is_empty(),
            Object::Error(_) => true,
            Object::Undefined => true,
            _ => false,
        }
    }

    pub fn equals(&self, other: &Object) -> bool {
        match (self, other) {
            (Object::Int(a), Object::Int(b)) => a == b,
            (Object::Float(a), Object::Float(b)) => a == b,
            (Object::Int(a), Object::Float(b)) => (*a as f64) == *b,
            (Object::Float(a), Object::Int(b)) => *a == (*b as f64),
            (Object::String(a), Object::String(b)) => a == b,
            (Object::Bool(a), Object::Bool(b)) => a == b,
            (Object::Char(a), Object::Char(b)) => a == b,
            (Object::Bytes(a), Object::Bytes(b)) => a == b,
            (Object::Array(a), Object::Array(b)) => {
                if a.len() != b.len() { return false; }
                a.iter().zip(b.iter()).all(|(x, y)| x.equals(y))
            }
            (Object::ImmutableArray(a), Object::ImmutableArray(b)) => {
                if a.len() != b.len() { return false; }
                a.iter().zip(b.iter()).all(|(x, y)| x.equals(y))
            }
            (Object::Map(a), Object::Map(b)) => {
                if a.len() != b.len() { return false; }
                a.iter().all(|(k, v)| b.get(k).map_or(false, |bv| v.equals(bv)))
            }
            (Object::ImmutableMap(a), Object::ImmutableMap(b)) => {
                if a.len() != b.len() { return false; }
                a.iter().all(|(k, v)| b.get(k).map_or(false, |bv| v.equals(bv)))
            }
            (Object::Error(a), Object::Error(b)) => a.equals(b),
            (Object::Time(a), Object::Time(b)) => a == b,
            (Object::Undefined, Object::Undefined) => true,
            _ => false,
        }
    }

    pub fn copy_object(&self) -> Object {
        match self {
            Object::Array(arr) => Object::Array(Rc::new(arr.iter().map(|o| o.copy_object()).collect())),
            Object::ImmutableArray(arr) => Object::Array(Rc::new(arr.iter().map(|o| o.copy_object()).collect())),
            Object::Map(m) => {
                let new_map: HashMap<String, Object> = m.iter()
                    .map(|(k, v)| (k.clone(), v.copy_object()))
                    .collect();
                Object::Map(Rc::new(new_map))
            }
            Object::ImmutableMap(m) => {
                let new_map: HashMap<String, Object> = m.iter()
                    .map(|(k, v)| (k.clone(), v.copy_object()))
                    .collect();
                Object::Map(Rc::new(new_map))
            }
            Object::Error(e) => Object::Error(Box::new(e.copy_object())),
            other => other.clone(),
        }
    }

    pub fn can_call(&self) -> bool {
        matches!(self, Object::CompiledFunction(_) | Object::BuiltinFunction(_) | Object::UserFunction(_))
    }

    pub fn can_iterate(&self) -> bool {
        matches!(self,
            Object::Array(_) | Object::ImmutableArray(_) |
            Object::Map(_) | Object::ImmutableMap(_) |
            Object::String(_) | Object::Bytes(_) | Object::Undefined
        )
    }

    /// Perform a binary operation with another object.
    pub fn binary_op(&self, op: Token, rhs: &Object) -> Result<Object, RuntimeError> {
        match (self, rhs) {
            // Int operations
            (Object::Int(a), Object::Int(b)) => int_binary_op(*a, op, *b),
            (Object::Int(a), Object::Float(b)) => float_binary_op(*a as f64, op, *b),
            (Object::Float(a), Object::Int(b)) => float_binary_op(*a, op, *b as f64),
            (Object::Float(a), Object::Float(b)) => float_binary_op(*a, op, *b),

            // Int + Char
            (Object::Int(a), Object::Char(b)) => {
                match op {
                    Token::Add => Ok(Object::Char(char::from_u32((*a as u32).wrapping_add(*b as u32)).unwrap_or('\0'))),
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }
            (Object::Char(a), Object::Int(b)) => {
                match op {
                    Token::Add => Ok(Object::Char(char::from_u32((*a as u32).wrapping_add(*b as u32)).unwrap_or('\0'))),
                    Token::Sub => Ok(Object::Char(char::from_u32((*a as u32).wrapping_sub(*b as u32)).unwrap_or('\0'))),
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }
            // Char + Char
            (Object::Char(a), Object::Char(b)) => {
                match op {
                    Token::Sub => Ok(Object::Int(*a as i64 - *b as i64)),
                    Token::Less => Ok(Object::Bool(*a < *b)),
                    Token::Greater => Ok(Object::Bool(*a > *b)),
                    Token::LessEq => Ok(Object::Bool(*a <= *b)),
                    Token::GreaterEq => Ok(Object::Bool(*a >= *b)),
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }

            // String operations
            (Object::String(a), Object::String(b)) => {
                match op {
                    Token::Add => {
                        let mut result = String::with_capacity(a.len() + b.len());
                        result.push_str(a);
                        result.push_str(b);
                        if result.len() > MAX_STRING_LEN {
                            return Err(RuntimeError::StringLimit);
                        }
                        Ok(Object::String(Rc::from(result.as_str())))
                    }
                    Token::Less => Ok(Object::Bool(a < b)),
                    Token::Greater => Ok(Object::Bool(a > b)),
                    Token::LessEq => Ok(Object::Bool(a <= b)),
                    Token::GreaterEq => Ok(Object::Bool(a >= b)),
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }

            // Bytes operations
            (Object::Bytes(a), Object::Bytes(b)) => {
                match op {
                    Token::Add => {
                        let mut result = Vec::with_capacity(a.len() + b.len());
                        result.extend_from_slice(a);
                        result.extend_from_slice(b);
                        if result.len() > MAX_BYTES_LEN {
                            return Err(RuntimeError::BytesLimit);
                        }
                        Ok(Object::Bytes(Rc::new(result)))
                    }
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }

            // Array concat
            (Object::Array(a), Object::Array(b)) => {
                match op {
                    Token::Add => {
                        let mut result = Vec::with_capacity(a.len() + b.len());
                        result.extend(a.iter().cloned());
                        result.extend(b.iter().cloned());
                        Ok(Object::Array(Rc::new(result)))
                    }
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }

            // Time operations
            (Object::Time(a), Object::Time(b)) => {
                match op {
                    Token::Sub => {
                        let duration = a.signed_duration_since(*b);
                        Ok(Object::Int(duration.num_nanoseconds().unwrap_or(0)))
                    }
                    Token::Less => Ok(Object::Bool(a < b)),
                    Token::Greater => Ok(Object::Bool(a > b)),
                    Token::LessEq => Ok(Object::Bool(a <= b)),
                    Token::GreaterEq => Ok(Object::Bool(a >= b)),
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }
            (Object::Time(a), Object::Int(b)) => {
                match op {
                    Token::Add => {
                        let duration = chrono::Duration::nanoseconds(*b);
                        Ok(Object::Time(*a + duration))
                    }
                    Token::Sub => {
                        let duration = chrono::Duration::nanoseconds(*b);
                        Ok(Object::Time(*a - duration))
                    }
                    _ => Err(RuntimeError::InvalidOperator),
                }
            }

            _ => Err(RuntimeError::InvalidOperator),
        }
    }

    /// Index get operation: obj[index]
    pub fn index_get(&self, index: &Object) -> Result<Object, RuntimeError> {
        match self {
            Object::Array(arr) | Object::ImmutableArray(arr) => {
                if let Object::Int(idx) = index {
                    let i = *idx;
                    if i < 0 || i as usize >= arr.len() {
                        Ok(Object::Undefined)
                    } else {
                        Ok(arr[i as usize].clone())
                    }
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::Map(m) | Object::ImmutableMap(m) => {
                if let Object::String(key) = index {
                    Ok(m.get(key.as_ref()).cloned().unwrap_or(Object::Undefined))
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::String(s) => {
                if let Object::Int(idx) = index {
                    let chars: Vec<char> = s.chars().collect();
                    let i = *idx;
                    if i < 0 || i as usize >= chars.len() {
                        Ok(Object::Undefined)
                    } else {
                        Ok(Object::Char(chars[i as usize]))
                    }
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::Bytes(b) => {
                if let Object::Int(idx) = index {
                    let i = *idx;
                    if i < 0 || i as usize >= b.len() {
                        Ok(Object::Undefined)
                    } else {
                        Ok(Object::Int(b[i as usize] as i64))
                    }
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::Error(e) => {
                if let Object::String(key) = index {
                    if key.as_ref() == "value" {
                        Ok(*e.clone())
                    } else {
                        Err(RuntimeError::InvalidIndexOnError)
                    }
                } else {
                    Err(RuntimeError::InvalidIndexOnError)
                }
            }
            _ => Err(RuntimeError::NotIndexable(self.type_name().to_string())),
        }
    }

    /// Index set operation: obj[index] = value
    pub fn index_set(&self, index: &Object, value: Object) -> Result<Object, RuntimeError> {
        match self {
            Object::Array(arr) => {
                if let Object::Int(idx) = index {
                    let i = *idx as usize;
                    let mut new_arr = (**arr).clone();
                    if i >= new_arr.len() {
                        return Err(RuntimeError::IndexOutOfBounds);
                    }
                    new_arr[i] = value;
                    Ok(Object::Array(Rc::new(new_arr)))
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::Map(m) => {
                if let Object::String(key) = index {
                    let mut new_map = (**m).clone();
                    new_map.insert(key.to_string(), value);
                    Ok(Object::Map(Rc::new(new_map)))
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::ImmutableArray(_) | Object::ImmutableMap(_) => {
                Err(RuntimeError::NotIndexAssignable(self.type_name().to_string()))
            }
            _ => Err(RuntimeError::NotIndexAssignable(self.type_name().to_string())),
        }
    }

    /// In-place index set operation using Rc::make_mut for copy-on-write.
    /// If the Rc refcount is 1 (common case), mutates in place with zero allocation.
    pub fn index_set_mut(&mut self, index: &Object, value: Object) -> Result<(), RuntimeError> {
        match self {
            Object::Array(arr) => {
                if let Object::Int(idx) = index {
                    let i = *idx as usize;
                    let arr_mut = Rc::make_mut(arr);
                    if i >= arr_mut.len() {
                        return Err(RuntimeError::IndexOutOfBounds);
                    }
                    arr_mut[i] = value;
                    Ok(())
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::Map(m) => {
                if let Object::String(key) = index {
                    Rc::make_mut(m).insert(key.to_string(), value);
                    Ok(())
                } else {
                    Err(RuntimeError::InvalidIndexType(index.type_name().to_string()))
                }
            }
            Object::ImmutableArray(_) | Object::ImmutableMap(_) => {
                Err(RuntimeError::NotIndexAssignable(self.type_name().to_string()))
            }
            _ => Err(RuntimeError::NotIndexAssignable(self.type_name().to_string())),
        }
    }

    /// Make object immutable.
    pub fn immutable(self) -> Object {
        match self {
            Object::Array(a) => Object::ImmutableArray(a),
            Object::Map(m) => Object::ImmutableMap(m),
            other => other,
        }
    }

    /// Slice operation for arrays, strings, and bytes.
    pub fn slice(&self, low: Option<i64>, high: Option<i64>) -> Result<Object, RuntimeError> {
        match self {
            Object::Array(arr) | Object::ImmutableArray(arr) => {
                let len = arr.len() as i64;
                let low = low.unwrap_or(0).max(0) as usize;
                let high = high.unwrap_or(len).min(len).max(0) as usize;
                let low = low.min(arr.len());
                let high = high.min(arr.len());
                if low > high {
                    Ok(Object::Array(Rc::new(Vec::new())))
                } else {
                    Ok(Object::Array(Rc::new(arr[low..high].to_vec())))
                }
            }
            Object::String(s) => {
                let chars: Vec<char> = s.chars().collect();
                let len = chars.len() as i64;
                let low = low.unwrap_or(0).max(0) as usize;
                let high = high.unwrap_or(len).min(len).max(0) as usize;
                let low = low.min(chars.len());
                let high = high.min(chars.len());
                if low > high {
                    Ok(Object::String(Rc::from("")))
                } else {
                    let result: String = chars[low..high].iter().collect();
                    Ok(Object::String(Rc::from(result.as_str())))
                }
            }
            Object::Bytes(b) => {
                let len = b.len() as i64;
                let low = low.unwrap_or(0).max(0) as usize;
                let high = high.unwrap_or(len).min(len).max(0) as usize;
                let low = low.min(b.len());
                let high = high.min(b.len());
                if low > high {
                    Ok(Object::Bytes(Rc::new(Vec::new())))
                } else {
                    Ok(Object::Bytes(Rc::new(b[low..high].to_vec())))
                }
            }
            _ => Err(RuntimeError::NotIndexable(self.type_name().to_string())),
        }
    }
}

fn int_binary_op(a: i64, op: Token, b: i64) -> Result<Object, RuntimeError> {
    match op {
        Token::Add => Ok(Object::Int(a.wrapping_add(b))),
        Token::Sub => Ok(Object::Int(a.wrapping_sub(b))),
        Token::Mul => Ok(Object::Int(a.wrapping_mul(b))),
        Token::Quo => {
            if b == 0 {
                return Err(RuntimeError::DivisionByZero);
            }
            Ok(Object::Int(a / b))
        }
        Token::Rem => {
            if b == 0 {
                return Err(RuntimeError::DivisionByZero);
            }
            Ok(Object::Int(a % b))
        }
        Token::And => Ok(Object::Int(a & b)),
        Token::Or => Ok(Object::Int(a | b)),
        Token::Xor => Ok(Object::Int(a ^ b)),
        Token::AndNot => Ok(Object::Int(a & !b)),
        Token::Shl => Ok(Object::Int(a.wrapping_shl(b as u32))),
        Token::Shr => Ok(Object::Int(a.wrapping_shr(b as u32))),
        Token::Less => Ok(Object::Bool(a < b)),
        Token::Greater => Ok(Object::Bool(a > b)),
        Token::LessEq => Ok(Object::Bool(a <= b)),
        Token::GreaterEq => Ok(Object::Bool(a >= b)),
        _ => Err(RuntimeError::InvalidOperator),
    }
}

fn float_binary_op(a: f64, op: Token, b: f64) -> Result<Object, RuntimeError> {
    match op {
        Token::Add => Ok(Object::Float(a + b)),
        Token::Sub => Ok(Object::Float(a - b)),
        Token::Mul => Ok(Object::Float(a * b)),
        Token::Quo => Ok(Object::Float(a / b)),
        Token::Less => Ok(Object::Bool(a < b)),
        Token::Greater => Ok(Object::Bool(a > b)),
        Token::LessEq => Ok(Object::Bool(a <= b)),
        Token::GreaterEq => Ok(Object::Bool(a >= b)),
        _ => Err(RuntimeError::InvalidOperator),
    }
}

/// Convert a Rust value to a Tengo Object.
pub fn from_interface(v: serde_json::Value) -> Object {
    match v {
        serde_json::Value::Null => Object::Undefined,
        serde_json::Value::Bool(b) => Object::Bool(b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Object::Int(i)
            } else if let Some(f) = n.as_f64() {
                Object::Float(f)
            } else {
                Object::Undefined
            }
        }
        serde_json::Value::String(s) => Object::String(Rc::from(s.as_str())),
        serde_json::Value::Array(arr) => {
            Object::Array(Rc::new(arr.into_iter().map(from_interface).collect()))
        }
        serde_json::Value::Object(map) => {
            let m: HashMap<String, Object> = map.into_iter()
                .map(|(k, v)| (k, from_interface(v)))
                .collect();
            Object::Map(Rc::new(m))
        }
    }
}

/// Convert a Tengo Object to a JSON value.
pub fn to_interface(obj: &Object) -> serde_json::Value {
    match obj {
        Object::Int(v) => serde_json::Value::Number(serde_json::Number::from(*v)),
        Object::Float(v) => {
            serde_json::Number::from_f64(*v)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null)
        }
        Object::String(s) => serde_json::Value::String(s.to_string()),
        Object::Bool(b) => serde_json::Value::Bool(*b),
        Object::Char(c) => serde_json::Value::String(c.to_string()),
        Object::Bytes(b) => {
            let arr: Vec<serde_json::Value> = b.iter().map(|&byte| serde_json::Value::Number(serde_json::Number::from(byte))).collect();
            serde_json::Value::Array(arr)
        }
        Object::Array(arr) | Object::ImmutableArray(arr) => {
            serde_json::Value::Array(arr.iter().map(to_interface).collect())
        }
        Object::Map(m) | Object::ImmutableMap(m) => {
            let map: serde_json::Map<String, serde_json::Value> = m.iter()
                .map(|(k, v)| (k.clone(), to_interface(v)))
                .collect();
            serde_json::Value::Object(map)
        }
        Object::Error(e) => to_interface(e),
        Object::Time(t) => serde_json::Value::String(t.to_rfc3339()),
        Object::Undefined => serde_json::Value::Null,
        _ => serde_json::Value::Null,
    }
}

/// Count objects recursively.
pub fn count_objects(obj: &Object) -> usize {
    match obj {
        Object::Array(arr) | Object::ImmutableArray(arr) => {
            1 + arr.iter().map(count_objects).sum::<usize>()
        }
        Object::Map(m) | Object::ImmutableMap(m) => {
            1 + m.values().map(count_objects).sum::<usize>()
        }
        Object::Error(e) => 1 + count_objects(e),
        Object::CompiledFunction(f) => {
            1 + f.free.iter().map(count_objects).sum::<usize>()
        }
        _ => 1,
    }
}
