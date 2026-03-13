use std::rc::Rc;
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;
use crate::builtins::format_string;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("printf".into(), Object::BuiltinFunction(BuiltinFunc { name: "printf", func: fmt_printf })),
        ("println".into(), Object::BuiltinFunction(BuiltinFunc { name: "println", func: fmt_println })),
        ("sprintf".into(), Object::BuiltinFunction(BuiltinFunc { name: "sprintf", func: fmt_sprintf })),
        ("print".into(), Object::BuiltinFunction(BuiltinFunc { name: "print", func: fmt_print })),
    ]
}

fn fmt_printf(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::WrongNumArguments { expected: 1, got: 0 });
    }
    if let Object::String(fmt) = &args[0] {
        let result = format_string(fmt, &args[1..]);
        print!("{}", result);
    }
    Ok(Object::Undefined)
}

fn fmt_println(args: &mut [Object]) -> Result<Object, RuntimeError> {
    let strs: Vec<String> = args.iter().map(|a| a.string_value()).collect();
    println!("{}", strs.join(" "));
    Ok(Object::Undefined)
}

fn fmt_sprintf(args: &mut [Object]) -> Result<Object, RuntimeError> {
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

fn fmt_print(args: &mut [Object]) -> Result<Object, RuntimeError> {
    let strs: Vec<String> = args.iter().map(|a| a.string_value()).collect();
    print!("{}", strs.join(" "));
    Ok(Object::Undefined)
}
