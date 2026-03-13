use std::rc::Rc;
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("encode".into(), Object::BuiltinFunction(BuiltinFunc { name: "encode", func: hex_encode })),
        ("decode".into(), Object::BuiltinFunction(BuiltinFunc { name: "decode", func: hex_decode })),
    ]
}

fn hex_encode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let data = match &args[0] {
        Object::Bytes(b) => b.to_vec(),
        Object::String(s) => s.as_bytes().to_vec(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "bytes/string".into(), found: args[0].type_name().into(),
        }),
    };
    Ok(Object::String(Rc::from(hex::encode(&data).as_str())))
}

fn hex_decode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let data = match &args[0] {
        Object::String(s) => s.to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string".into(), found: args[0].type_name().into(),
        }),
    };
    match hex::decode(&data) {
        Ok(decoded) => Ok(Object::Bytes(Rc::new(decoded))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}
