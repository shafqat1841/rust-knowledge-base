
// ============================================
// 7. MaybeUninit
// ============================================

use std::mem::MaybeUninit;

fn maybe_uninit_example() {
    let mut value = MaybeUninit::<i32>::uninit();

    value.write(100);

    let initialized_value = unsafe {
        value.assume_init()
    };

    println!("Initialized value: {initialized_value}");
}

// ============================================
// Main
// ============================================

fn main() {
    maybe_uninit_example();
}
