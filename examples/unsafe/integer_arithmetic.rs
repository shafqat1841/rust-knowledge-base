// ============================================
// 4. integer arithmetic
// ============================================

pub fn integer_arithmetic() {
    let numbers = [10_i32, 20, 30, 40, 50];

    let ptr = numbers.as_ptr();

    let address = ptr.addr();

    // Move forward by 1 i32 (4 bytes).
    let new_address = address + 4;

    // Convert the integer address back into a pointer.
    let new_ptr = std::ptr::with_exposed_provenance::<i32>(new_address);

    unsafe {
        println!("{}", *new_ptr); // 20
    }
}

// ============================================
// Main
// ============================================

fn main() {
    integer_arithmetic();
}
