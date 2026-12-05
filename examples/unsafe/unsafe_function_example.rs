// ============================================
// 2. Unsafe Function
// ============================================

unsafe fn read_pointer(ptr: *const i32) -> i32 {
    unsafe {
        *ptr
    }
}

fn unsafe_function_example() {
    let value = 300;

    let ptr = &value as *const i32;

    let result = unsafe {
        read_pointer(ptr)
    };

    println!("Unsafe function result: {result}");
}

// ============================================
// Main
// ============================================

fn main() {
    unsafe_function_example();
}