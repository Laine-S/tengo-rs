use std::mem;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

use tengo_rs::object::{Object, CompiledFunc, BuiltinFunc, ObjectPtrInner};

#[test]
fn test_memory_layout() {
    println!("\n========== MEMORY LAYOUT ANALYSIS ==========\n");

    // 1. Size of Object enum
    let obj_size = mem::size_of::<Object>();
    println!("1. std::mem::size_of::<Object>() = {} bytes", obj_size);

    // 2. Size of Rc<Vec<Object>>
    let rc_vec_obj_size = mem::size_of::<Rc<Vec<Object>>>();
    println!("2. std::mem::size_of::<Rc<Vec<Object>>>() = {} bytes", rc_vec_obj_size);

    // 3. Size of Rc<str>
    let rc_str_size = mem::size_of::<Rc<str>>();
    println!("3. std::mem::size_of::<Rc<str>>() = {} bytes", rc_str_size);

    // 4. Size of Rc<HashMap<String, Object>>
    let rc_hashmap_size = mem::size_of::<Rc<HashMap<String, Object>>>();
    println!("4. std::mem::size_of::<Rc<HashMap<String, Object>>>() = {} bytes", rc_hashmap_size);

    // 5. Size of ObjectPtrInner
    let objptr_inner_size = mem::size_of::<ObjectPtrInner>();
    println!("5. std::mem::size_of::<ObjectPtrInner>() = {} bytes", objptr_inner_size);

    // 6. Size of BuiltinFunc
    let builtin_func_size = mem::size_of::<BuiltinFunc>();
    println!("6. std::mem::size_of::<BuiltinFunc>() = {} bytes", builtin_func_size);

    // 7. Size of CompiledFunc
    let compiled_func_size = mem::size_of::<CompiledFunc>();
    println!("7. std::mem::size_of::<CompiledFunc>() = {} bytes", compiled_func_size);

    println!("\n========== ADDITIONAL ANALYSIS ==========\n");

    // Alignment info
    println!("Object alignment: {} bytes", mem::align_of::<Object>());
    println!("Rc<Vec<Object>> alignment: {} bytes", mem::align_of::<Rc<Vec<Object>>>());
    println!("Rc<str> alignment: {} bytes", mem::align_of::<Rc<str>>());
    println!("BuiltinFunc alignment: {} bytes", mem::align_of::<BuiltinFunc>());
    println!("CompiledFunc alignment: {} bytes", mem::align_of::<CompiledFunc>());
    println!("ObjectPtrInner alignment: {} bytes", mem::align_of::<ObjectPtrInner>());

    println!("\n========== OBJECT VARIANT SIZES ==========\n");

    println!("Object::Int(0) size: {} bytes", mem::size_of_val(&Object::Int(0)));
    println!("Object::Float(0.0) size: {} bytes", mem::size_of_val(&Object::Float(0.0)));
    println!("Object::Bool(true) size: {} bytes", mem::size_of_val(&Object::Bool(true)));
    println!("Object::Char('a') size: {} bytes", mem::size_of_val(&Object::Char('a')));
    println!("Object::Undefined size: {} bytes", mem::size_of_val(&Object::Undefined));

    println!("\n========== SUMMARY ==========\n");
    println!("The Object enum is {} bytes (fully sized variant)", obj_size);
    println!("All Rc pointers are {} bytes (thin pointers)", mem::size_of::<Rc<Object>>());
}
