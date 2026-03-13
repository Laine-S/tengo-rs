pub mod fmt;
pub mod json;
pub mod math;
pub mod text;
pub mod times;
pub mod os;
pub mod rand_mod;
pub mod base64_mod;
pub mod hex_mod;

use std::collections::HashMap;
use std::rc::Rc;

use crate::object::Object;

/// Get all stdlib module names.
pub fn all_module_names() -> Vec<&'static str> {
    vec!["fmt", "json", "math", "text", "times", "os", "rand", "base64", "hex"]
}

/// Get a module map with the specified modules.
pub fn get_module_map(names: &[&str]) -> HashMap<String, Object> {
    let mut modules = HashMap::new();
    for &name in names {
        if let Some(module) = get_module(name) {
            modules.insert(name.to_string(), module);
        }
    }
    modules
}

/// Get all modules.
pub fn get_all_modules() -> HashMap<String, Object> {
    get_module_map(&all_module_names())
}

fn get_module(name: &str) -> Option<Object> {
    let attrs = match name {
        "fmt" => fmt::module(),
        "json" => json::module(),
        "math" => math::module(),
        "text" => text::module(),
        "times" => times::module(),
        "os" => os::module(),
        "rand" => rand_mod::module(),
        "base64" => base64_mod::module(),
        "hex" => hex_mod::module(),
        _ => return None,
    };
    let map: HashMap<String, Object> = attrs.into_iter().collect();
    Some(Object::ImmutableMap(Rc::new(map)))
}
