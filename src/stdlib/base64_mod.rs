use std::rc::Rc;
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("encode".into(), Object::BuiltinFunction(BuiltinFunc { name: "encode", func: b64_encode })),
        ("decode".into(), Object::BuiltinFunction(BuiltinFunc { name: "decode", func: b64_decode })),
        ("raw_encode".into(), Object::BuiltinFunction(BuiltinFunc { name: "raw_encode", func: b64_raw_encode })),
        ("raw_decode".into(), Object::BuiltinFunction(BuiltinFunc { name: "raw_decode", func: b64_raw_decode })),
        ("url_encode".into(), Object::BuiltinFunction(BuiltinFunc { name: "url_encode", func: b64_url_encode })),
        ("url_decode".into(), Object::BuiltinFunction(BuiltinFunc { name: "url_decode", func: b64_url_decode })),
        ("raw_url_encode".into(), Object::BuiltinFunction(BuiltinFunc { name: "raw_url_encode", func: b64_raw_url_encode })),
        ("raw_url_decode".into(), Object::BuiltinFunction(BuiltinFunc { name: "raw_url_decode", func: b64_raw_url_decode })),
    ]
}

fn get_bytes(obj: &Object) -> Result<Vec<u8>, RuntimeError> {
    match obj {
        Object::Bytes(b) => Ok(b.to_vec()),
        Object::String(s) => Ok(s.as_bytes().to_vec()),
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "bytes/string".into(), found: obj.type_name().into(),
        }),
    }
}

fn b64_encode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = get_bytes(&args[0])?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
    Ok(Object::String(Rc::from(encoded.as_str())))
}

fn b64_decode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = match &args[0] {
        Object::String(s) => s.to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string".into(), found: args[0].type_name().into(),
        }),
    };
    match base64::engine::general_purpose::STANDARD.decode(&data) {
        Ok(decoded) => Ok(Object::Bytes(Rc::new(decoded))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn b64_raw_encode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = get_bytes(&args[0])?;
    let encoded = base64::engine::general_purpose::STANDARD_NO_PAD.encode(&data);
    Ok(Object::String(Rc::from(encoded.as_str())))
}

fn b64_raw_decode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(Object::Undefined) };
    match base64::engine::general_purpose::STANDARD_NO_PAD.decode(&data) {
        Ok(decoded) => Ok(Object::Bytes(Rc::new(decoded))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn b64_url_encode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = get_bytes(&args[0])?;
    let encoded = base64::engine::general_purpose::URL_SAFE.encode(&data);
    Ok(Object::String(Rc::from(encoded.as_str())))
}

fn b64_url_decode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(Object::Undefined) };
    match base64::engine::general_purpose::URL_SAFE.decode(&data) {
        Ok(decoded) => Ok(Object::Bytes(Rc::new(decoded))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn b64_raw_url_encode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = get_bytes(&args[0])?;
    let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&data);
    Ok(Object::String(Rc::from(encoded.as_str())))
}

fn b64_raw_url_decode(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    use base64::Engine;
    let data = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(Object::Undefined) };
    match base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(&data) {
        Ok(decoded) => Ok(Object::Bytes(Rc::new(decoded))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}
