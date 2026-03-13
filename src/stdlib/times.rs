use std::rc::Rc;
use chrono::{Utc, TimeZone, Datelike, Timelike, Duration};
use crate::object::{Object, BuiltinFunc};
use crate::error::RuntimeError;

pub fn module() -> Vec<(String, Object)> {
    vec![
        ("now".into(), Object::BuiltinFunction(BuiltinFunc { name: "now", func: times_now })),
        ("sleep".into(), Object::BuiltinFunction(BuiltinFunc { name: "sleep", func: times_sleep })),
        ("since".into(), Object::BuiltinFunction(BuiltinFunc { name: "since", func: times_since })),
        ("until".into(), Object::BuiltinFunction(BuiltinFunc { name: "until", func: times_until })),
        ("parse".into(), Object::BuiltinFunction(BuiltinFunc { name: "parse", func: times_parse })),
        ("unix".into(), Object::BuiltinFunction(BuiltinFunc { name: "unix", func: times_unix })),
        ("add".into(), Object::BuiltinFunction(BuiltinFunc { name: "add", func: times_add })),
        ("sub".into(), Object::BuiltinFunction(BuiltinFunc { name: "sub", func: times_sub })),
        ("add_date".into(), Object::BuiltinFunction(BuiltinFunc { name: "add_date", func: times_add_date })),
        ("format".into(), Object::BuiltinFunction(BuiltinFunc { name: "format", func: times_format })),
        ("year".into(), Object::BuiltinFunction(BuiltinFunc { name: "year", func: times_year })),
        ("month".into(), Object::BuiltinFunction(BuiltinFunc { name: "month", func: times_month })),
        ("day".into(), Object::BuiltinFunction(BuiltinFunc { name: "day", func: times_day })),
        ("hour".into(), Object::BuiltinFunction(BuiltinFunc { name: "hour", func: times_hour })),
        ("minute".into(), Object::BuiltinFunction(BuiltinFunc { name: "minute", func: times_minute })),
        ("second".into(), Object::BuiltinFunction(BuiltinFunc { name: "second", func: times_second })),
        ("weekday".into(), Object::BuiltinFunction(BuiltinFunc { name: "weekday", func: times_weekday })),
        ("is_zero".into(), Object::BuiltinFunction(BuiltinFunc { name: "is_zero", func: times_is_zero })),
        ("to_local".into(), Object::BuiltinFunction(BuiltinFunc { name: "to_local", func: times_to_local })),
        ("to_utc".into(), Object::BuiltinFunction(BuiltinFunc { name: "to_utc", func: times_to_utc })),
        // Duration constants (in nanoseconds)
        ("nanosecond".into(), Object::Int(1)),
        ("microsecond".into(), Object::Int(1_000)),
        ("millisecond".into(), Object::Int(1_000_000)),
        ("second_d".into(), Object::Int(1_000_000_000)),
        ("minute_d".into(), Object::Int(60_000_000_000)),
        ("hour_d".into(), Object::Int(3_600_000_000_000)),
        // Layout constants
        ("ans_ic".into(), Object::String(Rc::from("Mon Jan _2 15:04:05 2006"))),
        ("unix_date".into(), Object::String(Rc::from("Mon Jan _2 15:04:05 MST 2006"))),
        ("ruby_date".into(), Object::String(Rc::from("Mon Jan 02 15:04:05 -0700 2006"))),
        ("rfc822".into(), Object::String(Rc::from("02 Jan 06 15:04 MST"))),
        ("rfc850".into(), Object::String(Rc::from("Monday, 02-Jan-06 15:04:05 MST"))),
        ("rfc1123".into(), Object::String(Rc::from("Mon, 02 Jan 2006 15:04:05 MST"))),
        ("rfc3339".into(), Object::String(Rc::from("2006-01-02T15:04:05Z07:00"))),
        ("kitchen".into(), Object::String(Rc::from("3:04PM"))),
        ("stamp".into(), Object::String(Rc::from("Jan _2 15:04:05"))),
    ]
}

fn get_time(obj: &Object) -> Result<chrono::DateTime<Utc>, RuntimeError> {
    match obj {
        Object::Time(t) => Ok(*t),
        _ => Err(RuntimeError::InvalidArgumentType {
            name: "".into(), expected: "time".into(), found: obj.type_name().into(),
        }),
    }
}

fn times_now(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if !args.is_empty() { return Err(RuntimeError::WrongNumArguments { expected: 0, got: args.len() }); }
    Ok(Object::Time(Utc::now()))
}

fn times_sleep(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let duration = match &args[0] {
        Object::Int(ns) => std::time::Duration::from_nanos(*ns as u64),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "int".into(), found: args[0].type_name().into(),
        }),
    };
    std::thread::sleep(duration);
    Ok(Object::Undefined)
}

fn times_since(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let t = get_time(&args[0])?;
    let duration = Utc::now().signed_duration_since(t);
    Ok(Object::Int(duration.num_nanoseconds().unwrap_or(0)))
}

fn times_until(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let t = get_time(&args[0])?;
    let duration = t.signed_duration_since(Utc::now());
    Ok(Object::Int(duration.num_nanoseconds().unwrap_or(0)))
}

fn times_parse(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let s = match &args[0] {
        Object::String(s) => s.to_string(),
        _ => return Err(RuntimeError::InvalidArgumentType {
            name: "first".into(), expected: "string".into(), found: args[0].type_name().into(),
        }),
    };
    match chrono::DateTime::parse_from_rfc3339(&s) {
        Ok(dt) => Ok(Object::Time(dt.with_timezone(&Utc))),
        Err(e) => Ok(Object::Error(Box::new(Object::String(Rc::from(e.to_string().as_str()))))),
    }
}

fn times_unix(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() < 1 || args.len() > 2 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let sec = match &args[0] { Object::Int(v) => *v, _ => 0 };
    let nsec = if args.len() == 2 { match &args[1] { Object::Int(v) => *v, _ => 0 } } else { 0 };
    let dt = Utc.timestamp_opt(sec, nsec as u32).single()
        .unwrap_or_else(|| Utc::now());
    Ok(Object::Time(dt))
}

fn times_add(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let t = get_time(&args[0])?;
    let dur = match &args[1] { Object::Int(ns) => Duration::nanoseconds(*ns), _ => Duration::zero() };
    Ok(Object::Time(t + dur))
}

fn times_sub(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let t1 = get_time(&args[0])?;
    let t2 = get_time(&args[1])?;
    Ok(Object::Int(t1.signed_duration_since(t2).num_nanoseconds().unwrap_or(0)))
}

fn times_add_date(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 4 { return Err(RuntimeError::WrongNumArguments { expected: 4, got: args.len() }); }
    let t = get_time(&args[0])?;
    let years = match &args[1] { Object::Int(v) => *v as i32, _ => 0 };
    let months = match &args[2] { Object::Int(v) => *v as i32, _ => 0 };
    let days = match &args[3] { Object::Int(v) => *v as i64, _ => 0 };
    let result = t.with_year(t.year() + years).unwrap_or(t)
        .with_month((t.month() as i32 + months).max(1) as u32).unwrap_or(t)
        + Duration::days(days);
    Ok(Object::Time(result))
}

fn times_format(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 2 { return Err(RuntimeError::WrongNumArguments { expected: 2, got: args.len() }); }
    let t = get_time(&args[0])?;
    let _layout = match &args[1] { Object::String(s) => s.to_string(), _ => String::new() };
    Ok(Object::String(Rc::from(t.to_rfc3339().as_str())))
}

fn times_year(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.year() as i64))
}

fn times_month(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.month() as i64))
}

fn times_day(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.day() as i64))
}

fn times_hour(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.hour() as i64))
}

fn times_minute(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.minute() as i64))
}

fn times_second(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.second() as i64))
}

fn times_weekday(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(Object::Int(get_time(&args[0])?.weekday().num_days_from_sunday() as i64))
}

fn times_is_zero(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    let t = get_time(&args[0])?;
    Ok(Object::Bool(t.timestamp() == 0 && t.timestamp_subsec_nanos() == 0))
}

fn times_to_local(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(args[0].clone()) // Simplified - return as-is since we use UTC internally
}

fn times_to_utc(args: &mut [Object]) -> Result<Object, RuntimeError> {
    if args.len() != 1 { return Err(RuntimeError::WrongNumArguments { expected: 1, got: args.len() }); }
    Ok(args[0].clone())
}
