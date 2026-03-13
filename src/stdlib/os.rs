use std::rc::Rc;
use std::collections::HashMap;
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("args".into(), Object::BuiltinFunction(BuiltinFunc { name: "args", func: os_args })),
        ("chdir".into(), Object::BuiltinFunction(BuiltinFunc { name: "chdir", func: os_chdir })),
        ("create".into(), Object::BuiltinFunction(BuiltinFunc { name: "create", func: os_create })),
        ("environ".into(), Object::BuiltinFunction(BuiltinFunc { name: "environ", func: os_environ })),
        ("exec".into(), Object::BuiltinFunction(BuiltinFunc { name: "exec", func: os_exec })),
        ("exit".into(), Object::BuiltinFunction(BuiltinFunc { name: "exit", func: os_exit })),
        ("getenv".into(), Object::BuiltinFunction(BuiltinFunc { name: "getenv", func: os_getenv })),
        ("getwd".into(), Object::BuiltinFunction(BuiltinFunc { name: "getwd", func: os_getwd })),
        ("mkdir".into(), Object::BuiltinFunction(BuiltinFunc { name: "mkdir", func: os_mkdir })),
        ("mkdir_all".into(), Object::BuiltinFunction(BuiltinFunc { name: "mkdir_all", func: os_mkdir_all })),
        ("open".into(), Object::BuiltinFunction(BuiltinFunc { name: "open", func: os_open })),
        ("open_file".into(), Object::BuiltinFunction(BuiltinFunc { name: "open_file", func: os_open_file })),
        ("read_file".into(), Object::BuiltinFunction(BuiltinFunc { name: "read_file", func: os_read_file })),
        ("remove".into(), Object::BuiltinFunction(BuiltinFunc { name: "remove", func: os_remove })),
        ("remove_all".into(), Object::BuiltinFunction(BuiltinFunc { name: "remove_all", func: os_remove_all })),
        ("rename".into(), Object::BuiltinFunction(BuiltinFunc { name: "rename", func: os_rename })),
        ("setenv".into(), Object::BuiltinFunction(BuiltinFunc { name: "setenv", func: os_setenv })),
        ("stat".into(), Object::BuiltinFunction(BuiltinFunc { name: "stat", func: os_stat })),
        ("temp_dir".into(), Object::BuiltinFunction(BuiltinFunc { name: "temp_dir", func: os_temp_dir })),
        ("write_file".into(), Object::BuiltinFunction(BuiltinFunc { name: "write_file", func: os_write_file })),
        // OS constants
        ("o_rdonly".into(), Object::Int(0)),
        ("o_wronly".into(), Object::Int(1)),
        ("o_rdwr".into(), Object::Int(2)),
        ("o_append".into(), Object::Int(1024)),
        ("o_create".into(), Object::Int(64)),
        ("o_excl".into(), Object::Int(128)),
        ("o_sync".into(), Object::Int(1052672)),
        ("o_trunc".into(), Object::Int(512)),
        ("path_separator".into(), Object::Char(std::path::MAIN_SEPARATOR)),
        ("path_list_separator".into(), Object::Char(if cfg!(windows) { ';' } else { ':' })),
        ("dev_null".into(), Object::String(Rc::from(if cfg!(windows) { "NUL" } else { "/dev/null" }))),
    ]
}

fn os_args(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    let args_vec: Vec<Object> = std::env::args().map(|a| Object::String(Rc::from(a.as_str()))).collect();
    Ok(Object::Array(Rc::new(args_vec)))
}

fn os_chdir(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let dir = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::env::set_current_dir(&dir) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_create(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::File::create(&path) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_environ(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    let env: Vec<Object> = std::env::vars()
        .map(|(k, v)| Object::String(Rc::from(format!("{}={}", k, v).as_str())))
        .collect();
    Ok(Object::Array(Rc::new(env)))
}

fn os_exec(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 1, got: 0 }); }
    let cmd = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    let cmd_args: Vec<String> = args[1..].iter().filter_map(|a| {
        match a { Object::String(s) => Some(s.to_string()), _ => None }
    }).collect();

    match std::process::Command::new(&cmd).args(&cmd_args).output() {
        Ok(output) => {
            let mut result = HashMap::new();
            result.insert("output".to_string(), Object::Bytes(Rc::new(output.stdout)));
            result.insert("error".to_string(), Object::Bytes(Rc::new(output.stderr)));
            result.insert("status".to_string(), Object::Int(output.status.code().unwrap_or(-1) as i64));
            Ok(Object::ImmutableMap(Rc::new(result)))
        }
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_exit(args: &mut [Object]) -> Result<Object, RuntimeError> {
    let code = if args.len() == 1 { match &args[0] { Object::Int(v) => *v as i32, _ => 0 } } else { 0 };
    std::process::exit(code);
}

fn os_getenv(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let key = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(Object::String(Rc::from(""))) };
    Ok(Object::String(Rc::from(std::env::var(&key).unwrap_or_default().as_str())))
}

fn os_getwd(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    match std::env::current_dir() {
        Ok(p) => Ok(Object::String(Rc::from(p.to_string_lossy().as_ref()))),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_mkdir(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::create_dir(&path) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_mkdir_all(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::create_dir_all(&path) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_open(args: &mut [Object]) -> Result<Object, RuntimeError> {
    os_read_file(args)
}

fn os_open_file(args: &mut [Object]) -> Result<Object, RuntimeError> {
    os_read_file(args)
}

fn os_read_file(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::read(&path) {
        Ok(data) => Ok(Object::Bytes(Rc::new(data))),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_remove(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::remove_file(&path) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_remove_all(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::remove_dir_all(&path) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_rename(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let from = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    let to = match &args[1] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::rename(&from, &to) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_setenv(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let key = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    let val = match &args[1] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    std::env::set_var(&key, &val);
    Ok(Object::Undefined)
}

fn os_stat(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let path = match &args[0] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::metadata(&path) {
        Ok(meta) => {
            let mut result = HashMap::new();
            result.insert("name".to_string(), Object::String(Rc::from(path.as_str())));
            result.insert("size".to_string(), Object::Int(meta.len() as i64));
            result.insert("is_dir".to_string(), Object::Bool(meta.is_dir()));
            Ok(Object::ImmutableMap(Rc::new(result)))
        }
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn os_temp_dir(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    Ok(Object::String(Rc::from(std::env::temp_dir().to_string_lossy().as_ref())))
}

fn os_write_file(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let data = match &args[0] {
        Object::Bytes(b) => b.to_vec(),
        Object::String(s) => s.as_bytes().to_vec(),
        _ => return Ok(make_err("invalid argument")),
    };
    let path = match &args[1] { Object::String(s) => s.to_string(), _ => return Ok(make_err("invalid argument")) };
    match std::fs::write(&path, &data) {
        Ok(_) => Ok(Object::Undefined),
        Err(e) => Ok(make_err(&e.to_string())),
    }
}

fn make_err(msg: &str) -> Object {
    Object::Error(Box::new(Object::String(Rc::from(msg))))
}
