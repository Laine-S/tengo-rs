use std::rc::Rc;
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("contains".into(), Object::BuiltinFunction(BuiltinFunc { name: "contains", func: text_contains })),
        ("count".into(), Object::BuiltinFunction(BuiltinFunc { name: "count", func: text_count })),
        ("has_prefix".into(), Object::BuiltinFunction(BuiltinFunc { name: "has_prefix", func: text_has_prefix })),
        ("has_suffix".into(), Object::BuiltinFunction(BuiltinFunc { name: "has_suffix", func: text_has_suffix })),
        ("index".into(), Object::BuiltinFunction(BuiltinFunc { name: "index", func: text_index })),
        ("last_index".into(), Object::BuiltinFunction(BuiltinFunc { name: "last_index", func: text_last_index })),
        ("join".into(), Object::BuiltinFunction(BuiltinFunc { name: "join", func: text_join })),
        ("repeat".into(), Object::BuiltinFunction(BuiltinFunc { name: "repeat", func: text_repeat })),
        ("replace".into(), Object::BuiltinFunction(BuiltinFunc { name: "replace", func: text_replace })),
        ("split".into(), Object::BuiltinFunction(BuiltinFunc { name: "split", func: text_split })),
        ("to_lower".into(), Object::BuiltinFunction(BuiltinFunc { name: "to_lower", func: text_to_lower })),
        ("to_upper".into(), Object::BuiltinFunction(BuiltinFunc { name: "to_upper", func: text_to_upper })),
        ("trim".into(), Object::BuiltinFunction(BuiltinFunc { name: "trim", func: text_trim })),
        ("trim_left".into(), Object::BuiltinFunction(BuiltinFunc { name: "trim_left", func: text_trim_left })),
        ("trim_right".into(), Object::BuiltinFunction(BuiltinFunc { name: "trim_right", func: text_trim_right })),
        ("trim_prefix".into(), Object::BuiltinFunction(BuiltinFunc { name: "trim_prefix", func: text_trim_prefix })),
        ("trim_suffix".into(), Object::BuiltinFunction(BuiltinFunc { name: "trim_suffix", func: text_trim_suffix })),
        ("trim_space".into(), Object::BuiltinFunction(BuiltinFunc { name: "trim_space", func: text_trim_space })),
        ("title".into(), Object::BuiltinFunction(BuiltinFunc { name: "title", func: text_title })),
        ("re_match".into(), Object::BuiltinFunction(BuiltinFunc { name: "re_match", func: text_re_match })),
        ("re_find".into(), Object::BuiltinFunction(BuiltinFunc { name: "re_find", func: text_re_find })),
        ("re_replace".into(), Object::BuiltinFunction(BuiltinFunc { name: "re_replace", func: text_re_replace })),
        ("re_split".into(), Object::BuiltinFunction(BuiltinFunc { name: "re_split", func: text_re_split })),
        ("re_compile".into(), Object::BuiltinFunction(BuiltinFunc { name: "re_compile", func: text_re_compile })),
        ("compare".into(), Object::BuiltinFunction(BuiltinFunc { name: "compare", func: text_compare })),
        ("format_bool".into(), Object::BuiltinFunction(BuiltinFunc { name: "format_bool", func: text_format_bool })),
        ("format_float".into(), Object::BuiltinFunction(BuiltinFunc { name: "format_float", func: text_format_float })),
        ("format_int".into(), Object::BuiltinFunction(BuiltinFunc { name: "format_int", func: text_format_int })),
        ("parse_bool".into(), Object::BuiltinFunction(BuiltinFunc { name: "parse_bool", func: text_parse_bool })),
        ("parse_float".into(), Object::BuiltinFunction(BuiltinFunc { name: "parse_float", func: text_parse_float })),
        ("parse_int".into(), Object::BuiltinFunction(BuiltinFunc { name: "parse_int", func: text_parse_int })),
        ("substr".into(), Object::BuiltinFunction(BuiltinFunc { name: "substr", func: text_substr })),
        ("pad_left".into(), Object::BuiltinFunction(BuiltinFunc { name: "pad_left", func: text_pad_left })),
        ("pad_right".into(), Object::BuiltinFunction(BuiltinFunc { name: "pad_right", func: text_pad_right })),
    ]
}

fn get_str(obj: &Object) -> Result<String, RuntimeError> {
    match obj {
        Object::String(s) => Ok(s.to_string()),
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "".into(), expected: "string".into(), found: obj.type_name().into(),
        }),
    }
}

fn text_contains(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let substr = get_str(&args[1])?;
    Ok(Object::Bool(s.contains(&substr)))
}

fn text_count(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let substr = get_str(&args[1])?;
    Ok(Object::Int(s.matches(&substr).count() as i64))
}

fn text_has_prefix(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    Ok(Object::Bool(get_str(&args[0])?.starts_with(&get_str(&args[1])?)))
}

fn text_has_suffix(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    Ok(Object::Bool(get_str(&args[0])?.ends_with(&get_str(&args[1])?)))
}

fn text_index(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let substr = get_str(&args[1])?;
    Ok(Object::Int(s.find(&substr).map_or(-1, |i| i as i64)))
}

fn text_last_index(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let substr = get_str(&args[1])?;
    Ok(Object::Int(s.rfind(&substr).map_or(-1, |i| i as i64)))
}

fn text_join(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let arr = match &args[0] {
        Object::Array(a) => a,
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "array".into(), found: args[0].type_name().into(),
        }),
    };
    let sep = get_str(&args[1])?;
    let strs: Vec<String> = arr.iter().map(|o| o.string_value()).collect();
    Ok(Object::String(Rc::from(strs.join(&sep).as_str())))
}

fn text_repeat(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let count = match &args[1] { Object::Int(v) => *v as usize, _ => 0 };
    Ok(Object::String(Rc::from(s.repeat(count).as_str())))
}

fn text_replace(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 3 || args.len() > 4 { return Err(RuntimeError::WrongNumArguments { expected: 3, got: args.len() }); }
    let s = get_str(&args[0])?;
    let old = get_str(&args[1])?;
    let new = get_str(&args[2])?;
    let n = if args.len() == 4 { match &args[3] { Object::Int(v) => *v, _ => -1 } } else { -1 };
    let result = if n < 0 { s.replace(&old, &new) } else { s.replacen(&old, &new, n as usize) };
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_split(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 || args.len() > 3 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let sep = get_str(&args[1])?;
    let n = if args.len() == 3 { match &args[2] { Object::Int(v) => *v, _ => -1 } } else { -1 };
    let parts: Vec<Object> = if n < 0 {
        s.split(&sep).map(|p| Object::String(Rc::from(p))).collect()
    } else {
        s.splitn(n as usize, &sep).map(|p| Object::String(Rc::from(p))).collect()
    };
    Ok(Object::Array(Rc::new(parts)))
}

fn text_to_lower(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::String(Rc::from(get_str(&args[0])?.to_lowercase().as_str())))
}

fn text_to_upper(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::String(Rc::from(get_str(&args[0])?.to_uppercase().as_str())))
}

fn text_trim(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let cutset = get_str(&args[1])?;
    let chars: Vec<char> = cutset.chars().collect();
    let result = s.trim_matches(|c: char| chars.contains(&c)).to_string();
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_trim_left(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let cutset = get_str(&args[1])?;
    let chars: Vec<char> = cutset.chars().collect();
    let result = s.trim_start_matches(|c: char| chars.contains(&c)).to_string();
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_trim_right(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let cutset = get_str(&args[1])?;
    let chars: Vec<char> = cutset.chars().collect();
    let result = s.trim_end_matches(|c: char| chars.contains(&c)).to_string();
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_trim_prefix(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let prefix = get_str(&args[1])?;
    let result = s.strip_prefix(&*prefix).unwrap_or(&s).to_string();
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_trim_suffix(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let suffix = get_str(&args[1])?;
    let result = s.strip_suffix(&*suffix).unwrap_or(&s).to_string();
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_trim_space(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::String(Rc::from(get_str(&args[0])?.trim())))
}

fn text_title(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let s = get_str(&args[0])?;
    let result: String = s.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().to_string() + &chars.as_str().to_lowercase(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_re_match(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let pattern = get_str(&args[0])?;
    let text = get_str(&args[1])?;
    match regex::Regex::new(&pattern) {
        Ok(re) => Ok(Object::Bool(re.is_match(&text))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn text_re_find(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let pattern = get_str(&args[0])?;
    let text = get_str(&args[1])?;
    let count = if args.len() > 2 { match &args[2] { Object::Int(v) => *v, _ => -1 } } else { -1 };
    match regex::Regex::new(&pattern) {
        Ok(re) => {
            let matches: Vec<Object> = re.find_iter(&text)
                .take(if count < 0 { usize::MAX } else { count as usize })
                .map(|m| {
                    let mut result = std::collections::HashMap::new();
                    result.insert("text".to_string(), Object::String(Rc::from(m.as_str())));
                    result.insert("begin".to_string(), Object::Int(m.start() as i64));
                    result.insert("end".to_string(), Object::Int(m.end() as i64));
                    Object::ImmutableMap(Rc::new(result))
                })
                .collect();
            if matches.is_empty() {
                Ok(Object::Undefined)
            } else {
                Ok(Object::Array(Rc::new(matches)))
            }
        }
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn text_re_replace(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 3 { return Err(RuntimeError::WrongNumArguments { expected: 3, got: args.len() }); }
    let pattern = get_str(&args[0])?;
    let text = get_str(&args[1])?;
    let repl = get_str(&args[2])?;
    match regex::Regex::new(&pattern) {
        Ok(re) => {
            let result = re.replace_all(&text, repl.as_str()).to_string();
            Ok(Object::String(Rc::from(result.as_str())))
        }
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn text_re_split(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let pattern = get_str(&args[0])?;
    let text = get_str(&args[1])?;
    let count = if args.len() > 2 { match &args[2] { Object::Int(v) => *v, _ => -1 } } else { -1 };
    match regex::Regex::new(&pattern) {
        Ok(re) => {
            let parts: Vec<Object> = if count < 0 {
                re.split(&text).map(|s| Object::String(Rc::from(s))).collect()
            } else {
                re.splitn(&text, count as usize).map(|s| Object::String(Rc::from(s))).collect()
            };
            Ok(Object::Array(Rc::new(parts)))
        }
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn text_re_compile(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let pattern = get_str(&args[0])?;
    match regex::Regex::new(&pattern) {
        Ok(_) => Ok(Object::Undefined), // Returns compiled regex object (simplified)
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn text_compare(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let a = get_str(&args[0])?;
    let b = get_str(&args[1])?;
    Ok(Object::Int(match a.cmp(&b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }))
}

fn text_format_bool(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    match &args[0] { Object::Bool(v) => Ok(Object::String(Rc::from(if *v { "true" } else { "false" }))), _ => Ok(Object::Undefined) }
}

fn text_format_float(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 3 { return Err(RuntimeError::WrongNumArguments { expected: 3, got: args.len() }); }
    let f = match &args[0] { Object::Float(v) => *v, Object::Int(v) => *v as f64, _ => 0.0 };
    let _fmt = match &args[1] { Object::Char(c) => *c, _ => 'f' };
    let prec = match &args[2] { Object::Int(v) => *v as usize, _ => 6 };
    Ok(Object::String(Rc::from(format!("{:.prec$}", f, prec = prec).as_str())))
}

fn text_format_int(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let v = match &args[0] { Object::Int(v) => *v, _ => 0 };
    let base = match &args[1] { Object::Int(v) => *v, _ => 10 };
    let result = match base {
        2 => format!("{:b}", v),
        8 => format!("{:o}", v),
        16 => format!("{:x}", v),
        _ => v.to_string(),
    };
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_parse_bool(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let s = get_str(&args[0])?;
    match s.as_str() {
        "true" | "1" | "t" | "TRUE" | "True" => Ok(Object::Bool(true)),
        "false" | "0" | "f" | "FALSE" | "False" => Ok(Object::Bool(false)),
        _ => Ok(Object::Error(Box::new(Object::String(Rc::from("invalid bool"))))),
    }
}

fn text_parse_float(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let s = get_str(&args[0])?;
    match s.parse::<f64>() {
        Ok(v) => Ok(Object::Float(v)),
        Err(_) => Ok(Object::Error(Box::new(Object::String(Rc::from("invalid float"))))),
    }
}

fn text_parse_int(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 1 || args.len() > 2 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let s = get_str(&args[0])?;
    let base = if args.len() == 2 { match &args[1] { Object::Int(v) => *v as u32, _ => 10 } } else { 10 };
    match i64::from_str_radix(&s, base) {
        Ok(v) => Ok(Object::Int(v)),
        Err(_) => Ok(Object::Error(Box::new(Object::String(Rc::from("invalid int"))))),
    }
}

fn text_substr(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 2 || args.len() > 3 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let s = get_str(&args[0])?;
    let start = match &args[1] { Object::Int(v) => *v as usize, _ => 0 };
    let chars: Vec<char> = s.chars().collect();
    let end = if args.len() == 3 { match &args[2] { Object::Int(v) => (*v as usize).min(chars.len()), _ => chars.len() } } else { chars.len() };
    let start = start.min(chars.len());
    let result: String = chars[start..end].iter().collect();
    Ok(Object::String(Rc::from(result.as_str())))
}

fn text_pad_left(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 3 { return Err(RuntimeError::WrongNumArguments { expected: 3, got: args.len() }); }
    let s = get_str(&args[0])?;
    let width = match &args[1] { Object::Int(v) => *v as usize, _ => 0 };
    let pad = get_str(&args[2])?;
    let pad_char = pad.chars().next().unwrap_or(' ');
    let len = s.chars().count();
    if len >= width { return Ok(Object::String(Rc::from(s.as_str()))); }
    let padding: String = std::iter::repeat(pad_char).take(width - len).collect();
    Ok(Object::String(Rc::from(format!("{}{}", padding, s).as_str())))
}

fn text_pad_right(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 3 { return Err(RuntimeError::WrongNumArguments { expected: 3, got: args.len() }); }
    let s = get_str(&args[0])?;
    let width = match &args[1] { Object::Int(v) => *v as usize, _ => 0 };
    let pad = get_str(&args[2])?;
    let pad_char = pad.chars().next().unwrap_or(' ');
    let len = s.chars().count();
    if len >= width { return Ok(Object::String(Rc::from(s.as_str()))); }
    let padding: String = std::iter::repeat(pad_char).take(width - len).collect();
    Ok(Object::String(Rc::from(format!("{}{}", s, padding).as_str())))
}
