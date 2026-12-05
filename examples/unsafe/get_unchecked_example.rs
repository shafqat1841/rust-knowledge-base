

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
// Main
// ============================================

fn main() {
    get_unchecked_example();
}
