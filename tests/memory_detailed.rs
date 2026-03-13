use std::mem;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

use tengo_rs::object::{Object, CompiledFunc, BuiltinFunc, ObjectPtrInner};

#[test]
fn test_memory_detailed() {
    println!("\n========== DETAILED MEMORY LAYOUT ==========\n");

    println!("Object enum size:");
    println!("  - Total size: {} bytes\n", mem::size_of::<Object>());

    println!("CompiledFunc structure breakdown:");
    println!("  - instructions: Vec<u8> = {} bytes", mem::size_of::<Vec<u8>>());
    println!("  - num_locals: usize = {} bytes", mem::size_of::<usize>());
    println!("  - num_params: usize = {} bytes", mem::size_of::<usize>());
    println!("  - var_args: bool = {} bytes", mem::size_of::<bool>());
    println!("  - source_map: HashMap<usize, usize> = {} bytes", mem::size_of::<HashMap<usize, usize>>());
    println!("  - free: Vec<Object> = {} bytes", mem::size_of::<Vec<Object>>());
    println!("  - Total size: {} bytes\n", mem::size_of::<CompiledFunc>());

    println!("BuiltinFunc structure breakdown:");
    println!("  - name: &'static str = {} bytes", mem::size_of::<&'static str>());
    println!("  - func: fn pointer = {} bytes", mem::size_of::<fn(&mut [Object]) -> Result<Object, tengo_rs::error::RuntimeError>>());
    println!("  - Total size: {} bytes\n", mem::size_of::<BuiltinFunc>());

    println!("ObjectPtrInner structure breakdown:");
    println!("  - value: Rc<RefCell<Object>> = {} bytes", mem::size_of::<Rc<RefCell<Object>>>());
    println!("  - Total size: {} bytes\n", mem::size_of::<ObjectPtrInner>());

    println!("Rc pointer sizes:");
    println!("  - Rc<Vec<Object>> = {} bytes", mem::size_of::<Rc<Vec<Object>>>());
    println!("  - Rc<str> = {} bytes (wide pointer: ptr + metadata)", mem::size_of::<Rc<str>>());
    println!("  - Rc<HashMap<String, Object>> = {} bytes", mem::size_of::<Rc<HashMap<String, Object>>>());
    println!("  - Rc<RefCell<Object>> = {} bytes", mem::size_of::<Rc<RefCell<Object>>>());

    println!("\n========== OBJECT VARIANT MEMORY USAGE ==========\n");

    let int_obj = Object::Int(42);
    let float_obj = Object::Float(3.14);
    let string_obj = Object::String(Rc::from("hello"));
    let bool_obj = Object::Bool(true);
    let array_obj = Object::Array(Rc::new(vec![Object::Int(1)]));

    println!("Stack memory for each variant:");
    println!("  - Object::Int(42): {} bytes", mem::size_of_val(&int_obj));
    println!("  - Object::Float(3.14): {} bytes", mem::size_of_val(&float_obj));
    println!("  - Object::String(Rc<str>): {} bytes", mem::size_of_val(&string_obj));
    println!("  - Object::Bool(true): {} bytes", mem::size_of_val(&bool_obj));
    println!("  - Object::Array(Rc<Vec<Object>>): {} bytes", mem::size_of_val(&array_obj));

    println!("\n========== KEY INSIGHTS ==========\n");
    println!("1. All Object variants have the same stack size (enum sizing)");
    println!("2. Rc types are thin pointers (8 bytes) except Rc<str> (16 bytes)");
    println!("3. Rc avoids atomic overhead vs Arc for single-threaded VM");
    println!("4. Rc<RefCell> replaces Arc<Mutex> for lightweight closure capture");
}

#[test]
fn test_heap_sizes() {
    println!("\n========== RUNTIME HEAP ALLOCATION EXAMPLE ==========\n");

    let string_obj = Object::String(Rc::from("hello world"));
    let array_obj = Object::Array(Rc::new(vec![
        Object::Int(1),
        Object::Int(2),
        Object::Int(3),
    ]));

    println!("Object::String(\"hello world\"):");
    println!("  - Stack size: {} bytes", mem::size_of_val(&string_obj));
    println!("  - Heap: Rc<str> metadata + string data");

    println!("\nObject::Array(vec![Int(1), Int(2), Int(3)]):");
    println!("  - Stack size: {} bytes", mem::size_of_val(&array_obj));
    println!("  - Heap: Vec metadata + 3 * Object size");

    println!("\nNote: Rc enables cheap cloning and shared ownership");
    println!("Multiple references to the same data only increment Rc refcount");
}
