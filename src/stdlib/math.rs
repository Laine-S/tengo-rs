use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("e".into(), Object::Float(std::f64::consts::E)),
        ("pi".into(), Object::Float(std::f64::consts::PI)),
        ("phi".into(), Object::Float(1.618033988749895)),
        ("sqrt2".into(), Object::Float(std::f64::consts::SQRT_2)),
        ("sqrtE".into(), Object::Float(std::f64::consts::E.sqrt())),
        ("sqrtPi".into(), Object::Float(std::f64::consts::PI.sqrt())),
        ("sqrtPhi".into(), Object::Float(1.618033988749895_f64.sqrt())),
        ("ln2".into(), Object::Float(std::f64::consts::LN_2)),
        ("log2E".into(), Object::Float(std::f64::consts::LOG2_E)),
        ("ln10".into(), Object::Float(std::f64::consts::LN_10)),
        ("log10E".into(), Object::Float(std::f64::consts::LOG10_E)),
        ("maxFloat".into(), Object::Float(f64::MAX)),
        ("smallestNonzeroFloat".into(), Object::Float(f64::MIN_POSITIVE)),
        ("maxInt".into(), Object::Int(i64::MAX)),
        ("minInt".into(), Object::Int(i64::MIN)),
        ("abs".into(), Object::BuiltinFunction(BuiltinFunc { name: "abs", func: math_abs })),
        ("acos".into(), Object::BuiltinFunction(BuiltinFunc { name: "acos", func: math_acos })),
        ("asin".into(), Object::BuiltinFunction(BuiltinFunc { name: "asin", func: math_asin })),
        ("atan".into(), Object::BuiltinFunction(BuiltinFunc { name: "atan", func: math_atan })),
        ("atan2".into(), Object::BuiltinFunction(BuiltinFunc { name: "atan2", func: math_atan2 })),
        ("ceil".into(), Object::BuiltinFunction(BuiltinFunc { name: "ceil", func: math_ceil })),
        ("cos".into(), Object::BuiltinFunction(BuiltinFunc { name: "cos", func: math_cos })),
        ("exp".into(), Object::BuiltinFunction(BuiltinFunc { name: "exp", func: math_exp })),
        ("floor".into(), Object::BuiltinFunction(BuiltinFunc { name: "floor", func: math_floor })),
        ("log".into(), Object::BuiltinFunction(BuiltinFunc { name: "log", func: math_log })),
        ("log2".into(), Object::BuiltinFunction(BuiltinFunc { name: "log2", func: math_log2 })),
        ("log10".into(), Object::BuiltinFunction(BuiltinFunc { name: "log10", func: math_log10 })),
        ("max".into(), Object::BuiltinFunction(BuiltinFunc { name: "max", func: math_max })),
        ("min".into(), Object::BuiltinFunction(BuiltinFunc { name: "min", func: math_min })),
        ("pow".into(), Object::BuiltinFunction(BuiltinFunc { name: "pow", func: math_pow })),
        ("remainder".into(), Object::BuiltinFunction(BuiltinFunc { name: "remainder", func: math_remainder })),
        ("sin".into(), Object::BuiltinFunction(BuiltinFunc { name: "sin", func: math_sin })),
        ("sqrt".into(), Object::BuiltinFunction(BuiltinFunc { name: "sqrt", func: math_sqrt })),
        ("tan".into(), Object::BuiltinFunction(BuiltinFunc { name: "tan", func: math_tan })),
        ("isNaN".into(), Object::BuiltinFunction(BuiltinFunc { name: "isNaN", func: math_is_nan })),
        ("isInf".into(), Object::BuiltinFunction(BuiltinFunc { name: "isInf", func: math_is_inf })),
    ]
}

fn to_float(obj: &Object) -> Result<f64, RuntimeError> {
    match obj {
        Object::Float(v) => Ok(*v),
        Object::Int(v) => Ok(*v as f64),
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "".into(), expected: "float/int".into(), found: obj.type_name().into(),
        }),
    }
}

fn math_abs(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.abs()))
}

fn math_acos(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.acos()))
}

fn math_asin(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.asin()))
}

fn math_atan(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.atan()))
}

fn math_atan2(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.atan2(to_float(&args[1])?)))
}

fn math_ceil(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.ceil()))
}

fn math_cos(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.cos()))
}

fn math_exp(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.exp()))
}

fn math_floor(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.floor()))
}

fn math_log(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.ln()))
}

fn math_log2(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.log2()))
}

fn math_log10(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.log10()))
}

fn math_max(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let a = to_float(&args[0])?;
    let b = to_float(&args[1])?;
    Ok(Object::Float(a.max(b)))
}

fn math_min(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let a = to_float(&args[0])?;
    let b = to_float(&args[1])?;
    Ok(Object::Float(a.min(b)))
}

fn math_pow(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.powf(to_float(&args[1])?)))
}

fn math_remainder(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])? % to_float(&args[1])?))
}

fn math_sin(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.sin()))
}

fn math_sqrt(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.sqrt()))
}

fn math_tan(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Float(to_float(&args[0])?.tan()))
}

fn math_is_nan(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Bool(to_float(&args[0])?.is_nan()))
}

fn math_is_inf(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let sign = if args.len() > 1 {
        match &args[1] { Object::Int(v) => *v as i32, _ => 0 }
    } else { 0 };
    let v = to_float(&args[0])?;
    Ok(Object::Bool(match sign {
        s if s > 0 => v == f64::INFINITY,
        s if s < 0 => v == f64::NEG_INFINITY,
        _ => v.is_infinite(),
    }))
}
