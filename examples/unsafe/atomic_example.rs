// ============================================
// 4. Atomic Static Variable
// ============================================

use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

pub fn atomic_example() {
    COUNTER.fetch_add(1, Ordering::Relaxed);

    println!(
        "Atomic counter: {}",
        COUNTER.load(Ordering::Relaxed)
    );
}

// ============================================
// Main
// ============================================

fn main() {
    atomic_example();
}
