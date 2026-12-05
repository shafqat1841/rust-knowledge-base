
// ============================================
// 8. pointer arithmetic
// ============================================


fn pointer_arithmetic() {
    let data = [10, 20, 30, 40];
    let ptr: *const i32 = data.as_ptr();

    unsafe {
        println!("second address: {:?}", ptr);
        println!("second: {:?}",*ptr);
        assert_eq!(*ptr, 10);

        // Moves forward by 1 * size_of::<i32>() bytes
        let second = ptr.add(1);
        println!("second address: {:?}",second);
        println!("second: {:?}",*second);
        assert_eq!(*second, 20);

        // Moves forward by 2 * size_of::<i32>() bytes
        let third = second.add(1);
        println!("third address: {:?}",third);
        println!("third: {:?}",*third);
        assert_eq!(*third, 30);

          // Moves forward by 2 * size_of::<i32>() bytes
        let forth = third.add(1);
        println!("forth address: {:?}",forth);
        println!("forth: {:?}",*forth);
        assert_eq!(*forth, 40);
        
        // Moves backward by 1 * size_of::<i32>() bytes
        let second = third.offset(-1);
        println!("second address: {:?}", second);
        println!("second: {:?}", *second);
        assert_eq!(*second, 20);
    }
}

// ============================================
// Main
// ============================================

fn main() {
    pointer_arithmetic();
}
