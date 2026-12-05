
// ============================================
// 1. Raw Pointer Dereferencing
// ============================================

fn raw_pointer_example() {
    let mut value = 100;

    let ptr: *mut i32 = &mut value;

    unsafe {
        *ptr = 200;
        println!("Raw pointer value: {}", *ptr);
    }

    println!("Original variable: {value}");
}

// ============================================
// Main
// ============================================

fn main() {
    raw_pointer_example();
}
