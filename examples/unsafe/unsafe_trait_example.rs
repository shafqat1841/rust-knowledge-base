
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
// Main
// ============================================

fn main() {
    unsafe_trait_example();
}
