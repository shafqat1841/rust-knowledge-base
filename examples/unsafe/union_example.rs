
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
// Main
// ============================================

fn main() {
    union_example();
}
