use std::rc::Rc;
use rand::Rng;
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("seed".into(), Object::BuiltinFunction(BuiltinFunc { name: "seed", func: rand_seed })),
        ("int".into(), Object::BuiltinFunction(BuiltinFunc { name: "int", func: rand_int })),
        ("float".into(), Object::BuiltinFunction(BuiltinFunc { name: "float", func: rand_float })),
        ("intn".into(), Object::BuiltinFunction(BuiltinFunc { name: "intn", func: rand_intn })),
        ("read".into(), Object::BuiltinFunction(BuiltinFunc { name: "read", func: rand_read })),
    ]
}

fn rand_seed(_args: &mut [Object]) -> Result<Object, RuntimeError> {
    // In Rust, rand doesn't need explicit seeding for thread_rng
    Ok(Object::Undefined)
}

fn rand_int(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    let mut rng = rand::thread_rng();
    Ok(Object::Int(rng.gen::<i64>()))
}

fn rand_float(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    let mut rng = rand::thread_rng();
    Ok(Object::Float(rng.gen::<f64>()))
}

fn rand_intn(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let n = match &args[0] { Object::Int(v) => *v, _ => return Err(RuntimeError::InvalidArgumentType {
        name: "first".into(), expected: "int".into(), found: args[0].type_name().into(),
    })};
    if n <= 0 { return Ok(Object::Int(0)); }
    let mut rng = rand::thread_rng();
    Ok(Object::Int(rng.gen_range(0..n)))
}

fn rand_read(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let n = match &args[0] { Object::Int(v) => *v as usize, _ => return Err(RuntimeError::InvalidArgumentType {
        name: "first".into(), expected: "int".into(), found: args[0].type_name().into(),
    })};
    let mut buf = vec![0u8; n];
    rand::thread_rng().fill(&mut buf[..]);
    Ok(Object::Bytes(Rc::new(buf)))
}
