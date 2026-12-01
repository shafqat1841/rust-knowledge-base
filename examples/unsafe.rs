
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
// 3. get_unchecked()
// ============================================

fn get_unchecked_example() {
    let numbers = vec![10, 20, 30];

    let value = unsafe {
        numbers.get_unchecked(1)
    };

    println!("Unchecked vector value: {value}");
}

// ============================================
// 4. Atomic Static Variable
// ============================================

use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn atomic_example() {
    COUNTER.fetch_add(1, Ordering::Relaxed);

    println!(
        "Atomic counter: {}",
        COUNTER.load(Ordering::Relaxed)
    );
}

// ============================================
// 5. Unsafe Trait
// ============================================

unsafe trait MyTrait {
    fn get_value(&self) -> i32;
}

struct MyStruct {
    value: i32,
}

// SAFETY: This implementation satisfies
// the safety requirements of MyTrait.
unsafe impl MyTrait for MyStruct {
    fn get_value(&self) -> i32 {
        self.value
    }
}

fn unsafe_trait_example() {
    let instance = MyStruct { value: 500 };

    println!(
        "Unsafe trait value: {}",
        instance.get_value()
    );
}

// ============================================
// 6. Union
// ============================================

union Number {
    integer: u32,
    float: f32,
}

fn union_example() {
    let number = Number {
        integer: 1065353216,
    };

    let value = unsafe {
        number.float
    };

    println!("Union float value: {value}");
}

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
    raw_pointer_example();
    unsafe_function_example();
    get_unchecked_example();
    atomic_example();
    unsafe_trait_example();
    union_example();
    maybe_uninit_example();
}
