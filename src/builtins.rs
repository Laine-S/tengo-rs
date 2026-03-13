use std::rc::Rc;

use crate::error::RuntimeError;
use crate::object::{Object, BuiltinFunc, MAX_BYTES_LEN};

/// Get a builtin function by index.
pub fn get_builtin(index: usize) -> Object {
    Object::BuiltinFunction(BUILTINS[index].clone())
}

/// Get all builtin function names and indices.
pub fn builtin_names() -> Vec<(&'static str, usize)> {
    BUILTINS.iter().enumerate().map(|(i, b)| (b.name, i)).collect()
}

pub fn num_builtins() -> usize {
    BUILTINS.len()
}

lazy_static::lazy_static! {
    static ref BUILTINS: Vec<BuiltinFunc> = vec![
        BuiltinFunc { name: "len", func: builtin_len },
        BuiltinFunc { name: "copy", func: builtin_copy },
        BuiltinFunc { name: "append", func: builtin_append },
        BuiltinFunc { name: "delete", func: builtin_delete },
        BuiltinFunc { name: "splice", func: builtin_splice },
        BuiltinFunc { name: "string", func: builtin_string },
        BuiltinFunc { name: "int", func: builtin_int },
        BuiltinFunc { name: "bool", func: builtin_bool },
        BuiltinFunc { name: "float", func: builtin_float },
        BuiltinFunc { name: "char", func: builtin_char },
        BuiltinFunc { name: "bytes", func: builtin_bytes },
        BuiltinFunc { name: "type_name", func: builtin_type_name },
        BuiltinFunc { name: "format", func: builtin_format },
        BuiltinFunc { name: "range", func: builtin_range },
        BuiltinFunc { name: "error", func: builtin_error },
        BuiltinFunc { name: "is_int", func: builtin_is_int },
        BuiltinFunc { name: "is_float", func: builtin_is_float },
        BuiltinFunc { name: "is_string", func: builtin_is_string },
        BuiltinFunc { name: "is_bool", func: builtin_is_bool },
        BuiltinFunc { name: "is_char", func: builtin_is_char },
        BuiltinFunc { name: "is_bytes", func: builtin_is_bytes },
        BuiltinFunc { name: "is_array", func: builtin_is_array },
        BuiltinFunc { name: "is_immutable_array", func: builtin_is_immutable_array },
        BuiltinFunc { name: "is_map", func: builtin_is_map },
        BuiltinFunc { name: "is_immutable_map", func: builtin_is_immutable_map },
        BuiltinFunc { name: "is_iterable", func: builtin_is_iterable },
        BuiltinFunc { name: "is_time", func: builtin_is_time },
        BuiltinFunc { name: "is_error", func: builtin_is_error },
        BuiltinFunc { name: "is_undefined", func: builtin_is_undefined },
        BuiltinFunc { name: "is_function", func: builtin_is_function },
        BuiltinFunc { name: "is_callable", func: builtin_is_callable },
        BuiltinFunc { name: "printf", func: builtin_printf },
        BuiltinFunc { name: "println", func: builtin_println },
        BuiltinFunc { name: "sprintf", func: builtin_sprintf },
    ];
}

fn builtin_len(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    match &args[0] {
        Object::String(s) => Ok(Object::Int(s.chars().count() as i64)),
        Object::Array(a) | Object::ImmutableArray(a) => Ok(Object::Int(a.len() as i64)),
        Object::Map(m) | Object::ImmutableMap(m) => Ok(Object::Int(m.len() as i64)),
        Object::Bytes(b) => Ok(Object::Int(b.len() as i64)),
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "first".into(),
            expected: "array/string/bytes/map".into(),
            found: args[0].type_name().into(),
        }),
    }
}

fn builtin_copy(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    Ok(args[0].copy_object())
}

fn builtin_append(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: 0 });
    }
    // Take ownership of the first argument (the array) to avoid cloning
    let first = std::mem::replace(&mut args[0], Object::Undefined);
    match first {
        Object::Array(arr) => {
            // Try to unwrap the Rc — if refcount == 1, we get the Vec with zero copy
            match Rc::try_unwrap(arr) {
                Ok(mut vec) => {
                    // We own the Vec! Push elements in-place, O(1) amortized.
                    for item in &args[1..] {
                        vec.push(item.clone());
                    }
                    Ok(Object::Array(Rc::new(vec)))
                }
                Err(arc) => {
                    // Shared reference, must clone
                    let mut new_arr = Vec::with_capacity(arc.len() + args.len() - 1);
                    new_arr.extend(arc.iter().cloned());
                    for item in &args[1..] {
                        new_arr.push(item.clone());
                    }
                    Ok(Object::Array(Rc::new(new_arr)))
                }
            }
        }
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "first".into(),
            expected: "array".into(),
            found: first.type_name().into(),
        }),
    }
}

fn builtin_delete(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() });
    }
    match (&args[0], &args[1]) {
        (Object::Map(m), Object::String(key)) => {
            let mut new_map = (**m).clone();
            new_map.remove(key.as_ref());
            Ok(Object::Map(Rc::new(new_map)))
        }
        _ => Ok(Object::Undefined),
    }
}

fn builtin_splice(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() });
    }
    match &args[0] {
        Object::Array(arr) => {
            let index = match &args[1] {
                Object::Int(v) => *v as usize,
                _ => return Err(RuntimeError::InvalidArgumentType {
                    name: "second".into(), expected: "int".into(), found: args[1].type_name().into(),
                }),
            };
            let delete_count = if args.len() > 2 {
                match &args[2] {
                    Object::Int(v) => *v as usize,
                    _ => arr.len(),
                }
            } else {
                arr.len() - index
            };

            let mut new_arr = (**arr).clone();
            let index = index.min(new_arr.len());
            let end = (index + delete_count).min(new_arr.len());
            let deleted: Vec<Object> = new_arr.drain(index..end).collect();

            // Insert new items
            for (i, item) in args[3..].iter().enumerate() {
                new_arr.insert(index + i, item.clone());
            }

            Ok(Object::Array(Rc::new(deleted)))
        }
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "array".into(), found: args[0].type_name().into(),
        }),
    }
}

fn builtin_string(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    match &args[0] {
        // Bytes → UTF-8 string conversion (matching Go tengo behavior)
        Object::Bytes(b) => {
            Ok(Object::String(Rc::from(String::from_utf8_lossy(b).as_ref())))
        }
        other => {
            let s = other.string_value();
            Ok(Object::String(Rc::from(s.as_str())))
        }
    }
}

fn builtin_int(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    match &args[0] {
        Object::Int(v) => Ok(Object::Int(*v)),
        Object::Float(v) => Ok(Object::Int(*v as i64)),
        Object::String(s) => {
            match s.parse::<i64>() {
                Ok(v) => Ok(Object::Int(v)),
                Err(_) => {
                    if args.len() == 2 {
                        Ok(args[1].clone())
                    } else {
                        Ok(Object::Undefined)
                    }
                }
            }
        }
        Object::Bool(v) => Ok(Object::Int(if *v { 1 } else { 0 })),
        Object::Char(c) => Ok(Object::Int(*c as i64)),
        _ => {
            if args.len() == 2 {
                Ok(args[1].clone())
            } else {
                Ok(Object::Undefined)
            }
        }
    }
}

fn builtin_bool(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    Ok(Object::Bool(!args[0].is_falsy()))
}

fn builtin_float(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    match &args[0] {
        Object::Float(v) => Ok(Object::Float(*v)),
        Object::Int(v) => Ok(Object::Float(*v as f64)),
        Object::String(s) => {
            match s.parse::<f64>() {
                Ok(v) => Ok(Object::Float(v)),
                Err(_) => {
                    if args.len() == 2 { Ok(args[1].clone()) } else { Ok(Object::Undefined) }
                }
            }
        }
        Object::Bool(v) => Ok(Object::Float(if *v { 1.0 } else { 0.0 })),
        _ => {
            if args.len() == 2 { Ok(args[1].clone()) } else { Ok(Object::Undefined) }
        }
    }
}

fn builtin_char(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    match &args[0] {
        Object::Char(c) => Ok(Object::Char(*c)),
        Object::Int(v) => Ok(Object::Char(char::from_u32(*v as u32).unwrap_or('\0'))),
        Object::String(s) => {
            if let Some(c) = s.chars().next() {
                Ok(Object::Char(c))
            } else if args.len() == 2 {
                Ok(args[1].clone())
            } else {
                Ok(Object::Undefined)
            }
        }
        _ => {
            if args.len() == 2 { Ok(args[1].clone()) } else { Ok(Object::Undefined) }
        }
    }
}

fn builtin_bytes(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    match &args[0] {
        Object::Bytes(b) => Ok(Object::Bytes(b.clone())),
        Object::String(s) => Ok(Object::Bytes(Rc::new(s.as_bytes().to_vec()))),
        Object::Int(n) => {
            let size = *n as usize;
            if size > MAX_BYTES_LEN {
                return Err(RuntimeError::BytesLimit);
            }
            Ok(Object::Bytes(Rc::new(vec![0u8; size])))
        }
        Object::Array(arr) => {
            let bytes: Vec<u8> = arr.iter().filter_map(|o| {
                if let Object::Int(v) = o { Some(*v as u8) } else { None }
            }).collect();
            Ok(Object::Bytes(Rc::new(bytes)))
        }
        _ => {
            if args.len() == 2 { Ok(args[1].clone()) } else { Ok(Object::Undefined) }
        }
    }
}

fn builtin_type_name(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    Ok(Object::String(Rc::from(args[0].type_name())))
}

fn builtin_format(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: 0 });
    }
    let fmt_str = match &args[0] {
        Object::String(s) => s.to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string".into(), found: args[0].type_name().into(),
        }),
    };
    let result = format_string(&fmt_str, &args[1..]);
    Ok(Object::String(Rc::from(result.as_str())))
}

fn builtin_range(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() || args.len() > 3 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    // range(stop) or range(start, stop) or range(start, stop, step)
    let (start, stop) = if args.len() == 1 {
        let stop = match &args[0] {
            Object::Int(v) => *v,
            _ => return Err(RuntimeError::InvalidArgumentType {
                name: "first".into(), expected: "int".into(), found: args[0].type_name().into(),
            }),
        };
        (0i64, stop)
    } else {
        let start = match &args[0] {
            Object::Int(v) => *v,
            _ => return Err(RuntimeError::InvalidArgumentType {
                name: "first".into(), expected: "int".into(), found: args[0].type_name().into(),
            }),
        };
        let stop = match &args[1] {
            Object::Int(v) => *v,
            _ => return Err(RuntimeError::InvalidArgumentType {
                name: "second".into(), expected: "int".into(), found: args[1].type_name().into(),
            }),
        };
        (start, stop)
    };
    let step = if args.len() == 3 {
        match &args[2] {
            Object::Int(v) => {
                if *v <= 0 { return Err(RuntimeError::InvalidRangeStep); }
                *v
            }
            _ => return Err(RuntimeError::InvalidArgumentType {
                name: "third".into(), expected: "int".into(), found: args[2].type_name().into(),
            }),
        }
    } else {
        1
    };

    let mut result = Vec::new();
    if start < stop {
        let mut i = start;
        while i < stop {
            result.push(Object::Int(i));
            i += step;
        }
    } else {
        let mut i = start;
        while i > stop {
            result.push(Object::Int(i));
            i -= step;
        }
    }
    Ok(Object::Array(Rc::new(result)))
}

fn builtin_error(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    Ok(Object::Error(Box::new(args[0].clone())))
}

// Type checking builtins
fn builtin_is_int(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Int(_))))
}

fn builtin_is_float(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Float(_))))
}

fn builtin_is_string(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::String(_))))
}

fn builtin_is_bool(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Bool(_))))
}

fn builtin_is_char(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Char(_))))
}

fn builtin_is_bytes(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Bytes(_))))
}

fn builtin_is_array(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Array(_) | Object::ImmutableArray(_))))
}

fn builtin_is_immutable_array(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::ImmutableArray(_))))
}

fn builtin_is_map(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Map(_) | Object::ImmutableMap(_))))
}

fn builtin_is_immutable_map(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::ImmutableMap(_))))
}

fn builtin_is_iterable(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(args[0].can_iterate()))
}

fn builtin_is_time(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Time(_))))
}

fn builtin_is_error(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Error(_))))
}

fn builtin_is_undefined(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::Undefined)))
}

fn builtin_is_function(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(matches!(args[0], Object::CompiledFunction(_))))
}

fn builtin_is_callable(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(args[0].can_call()))
}

fn builtin_printf(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: 0 });
    }
    if let Object::String(fmt) = &args[0] {
        let result = format_string(fmt, &args[1..]);
        print!("{}", result);
    }
    Ok(Object::Undefined)
}

fn builtin_println(args: &mut [Object]) -> Result<Object, RuntimeError> {
    let strs: Vec<String> = args.iter().map(|a| a.string_value()).collect();
    println!("{}", strs.join(" "));
    Ok(Object::Undefined)
}

fn builtin_sprintf(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: 0 });
    }
    if let Object::String(fmt) = &args[0] {
        let result = format_string(fmt, &args[1..]);
        Ok(Object::String(Rc::from(result.as_str())))
    } else {
        Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string".into(), found: args[0].type_name().into(),
        })
    }
}

/// Simple printf-style formatting.
pub fn format_string(fmt: &str, args: &[Object]) -> String {
    let mut result = String::new();
    let mut arg_idx = 0;
    let mut chars = fmt.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '%' {
            if let Some(&next) = chars.peek() {
                match next {
                    '%' => {
                        chars.next();
                        result.push('%');
                    }
                    'd' | 'i' => {
                        chars.next();
                        if arg_idx < args.len() {
                            match &args[arg_idx] {
                                Object::Int(v) => result.push_str(&v.to_string()),
                                Object::Float(v) => result.push_str(&(*v as i64).to_string()),
                                _ => result.push_str(&args[arg_idx].string_value()),
                            }
                            arg_idx += 1;
                        }
                    }
                    'f' | 'e' | 'g' => {
                        chars.next();
                        if arg_idx < args.len() {
                            match &args[arg_idx] {
                                Object::Float(v) => result.push_str(&format!("{}", v)),
                                Object::Int(v) => result.push_str(&format!("{}.000000", v)),
                                _ => result.push_str(&args[arg_idx].string_value()),
                            }
                            arg_idx += 1;
                        }
                    }
                    's' => {
                        chars.next();
                        if arg_idx < args.len() {
                            result.push_str(&args[arg_idx].string_value());
                            arg_idx += 1;
                        }
                    }
                    'v' => {
                        chars.next();
                        if arg_idx < args.len() {
                            result.push_str(&args[arg_idx].string_value());
                            arg_idx += 1;
                        }
                    }
                    'q' => {
                        chars.next();
                        if arg_idx < args.len() {
                            result.push('"');
                            result.push_str(&args[arg_idx].string_value());
                            result.push('"');
                            arg_idx += 1;
                        }
                    }
                    'x' => {
                        chars.next();
                        if arg_idx < args.len() {
                            match &args[arg_idx] {
                                Object::Int(v) => result.push_str(&format!("{:x}", v)),
                                Object::Bytes(b) => result.push_str(&hex::encode(&**b)),
                                _ => result.push_str(&args[arg_idx].string_value()),
                            }
                            arg_idx += 1;
                        }
                    }
                    'o' => {
                        chars.next();
                        if arg_idx < args.len() {
                            match &args[arg_idx] {
                                Object::Int(v) => result.push_str(&format!("{:o}", v)),
                                _ => result.push_str(&args[arg_idx].string_value()),
                            }
                            arg_idx += 1;
                        }
                    }
                    'b' => {
                        chars.next();
                        if arg_idx < args.len() {
                            match &args[arg_idx] {
                                Object::Int(v) => result.push_str(&format!("{:b}", v)),
                                _ => result.push_str(&args[arg_idx].string_value()),
                            }
                            arg_idx += 1;
                        }
                    }
                    _ => {
                        // Skip width/precision specifiers
                        let mut spec = String::new();
                        while let Some(&c) = chars.peek() {
                            if c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == ' ' || c == '#' {
                                spec.push(c);
                                chars.next();
                            } else {
                                break;
                            }
                        }
                        if let Some(&_verb) = chars.peek() {
                            chars.next();
                            if arg_idx < args.len() {
                                result.push_str(&args[arg_idx].string_value());
                                arg_idx += 1;
                            }
                        }
                    }
                }
            } else {
                result.push('%');
            }
        } else {
            result.push(ch);
        }
    }
    result
}
