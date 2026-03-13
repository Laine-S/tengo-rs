use std::rc::Rc;
use crate::object::{Object, BuiltinFunc, from_interface, to_interface};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("decode".into(), Object::BuiltinFunction(BuiltinFunc { name: "decode", func: json_decode })),
        ("encode".into(), Object::BuiltinFunction(BuiltinFunc { name: "encode", func: json_encode })),
        ("indent".into(), Object::BuiltinFunction(BuiltinFunc { name: "indent", func: json_indent })),
        ("html_escape".into(), Object::BuiltinFunction(BuiltinFunc { name: "html_escape", func: json_html_escape })),
    ]
}

fn json_decode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    let data = match &args[0] {
        Object::String(s) => s.to_string(),
        Object::Bytes(b) => String::from_utf8_lossy(b).to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string/bytes".into(), found: args[0].type_name().into(),
        }),
    };
    match serde_json::from_str::<serde_json::Value>(&data) {
        Ok(v) => Ok(from_interface(v)),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn json_encode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    let val = to_interface(&args[0]);
    match serde_json::to_string(&val) {
        Ok(s) => Ok(Object::String(Rc::from(s.as_str()))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn json_indent(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 {
        return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() });
    }
    let data = match &args[0] {
        Object::String(s) => s.to_string(),
        Object::Bytes(b) => String::from_utf8_lossy(b).to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string/bytes".into(), found: args[0].type_name().into(),
        }),
    };
    let _prefix = match &args[1] {
        Object::String(s) => s.to_string(),
        _ => String::new(),
    };
    let _indent = if args.len() > 2 {
        match &args[2] {
            Object::String(s) => s.to_string(),
            _ => "  ".to_string(),
        }
    } else {
        "  ".to_string()
    };

    match serde_json::from_str::<serde_json::Value>(&data) {
        Ok(v) => {
            let formatted = serde_json::to_string_pretty(&v).unwrap_or(data);
            Ok(Object::Bytes(Rc::new(formatted.into_bytes())))
        }
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn json_html_escape(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() });
    }
    let data = match &args[0] {
        Object::String(s) => s.to_string(),
        Object::Bytes(b) => String::from_utf8_lossy(b).to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string/bytes".into(), found: args[0].type_name().into(),
        }),
    };
    let escaped = data
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e");
    Ok(Object::Bytes(Rc::new(escaped.into_bytes())))
}
