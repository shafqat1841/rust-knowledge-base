
# Unsafe Rust

Unsafe Rust is a superset of Rust that uses the `unsafe` keyword to bypass compile-time memory safety checks for low-level systems programming, performance optimizations, or interfacing with hardware and C code.

Contrary to common belief, `unsafe` does not turn off the borrow checker or disable standard type and ownership rules; it simply grants access to five specific operations that the compiler cannot formally verify.

The `unsafe` keyword in Rust allows programmers to perform certain operations that the compiler cannot independently guarantee are memory-safe.

Rust provides memory safety through its ownership system, borrowing rules, and type system. However, some low-level programming tasks require direct control over memory, pointers, and external code.

This is where `unsafe` becomes useful.

The important idea is that `unsafe` does not disable Rust's safety mechanisms. Instead, it allows programmers to perform additional operations while taking responsibility for guarantees that the compiler cannot verify.


## The Five "Unsafe Superpowers"

Inside an unsafe block or context, you are permitted to:
1. **Dereference a raw pointer**. You can read from or write to raw pointers (*const T and *mut T), which can be null, dangling, unaligned, or ignore aliasing rules.

2. **Call an unsafe function or method**. This includes other unsafe fn definitions in Rust as well as Foreign Function Interface (FFI) calls to external languages like C. (Note: Since Rust 2024, calling unsafe operations inside an unsafe fn requires an explicit inner unsafe {} block.)

3. **Access or modify a mutable static variable**. Because global mutable state (static mut) can cause data races across threads, reading or writing to it requires unsafe.

4. **Implement an unsafe trait**. A trait is unsafe when at least one of its methods has an invariant that the compiler cannot verify (such as Send or Sync).

5. **Access fields of a union**. Unions are primarily used to interface with C unions, and Rust cannot guarantee which field holds valid initialized data at any given time.

## 1. Purpose and Explanation

### What is `unsafe`?

`unsafe` is a Rust keyword that allows access to five additional capabilities:

1. Dereferencing raw pointers.
2. Calling unsafe functions or methods.
3. Accessing or modifying mutable static variables.
4. Implementing unsafe traits.
5. Accessing union fields.

These operations require additional safety guarantees that the compiler cannot always verify.

### What `unsafe` Does NOT Do

`unsafe` does not:

- Disable the borrow checker.
- Disable ownership rules.
- Automatically make pointers valid.
- Prevent runtime crashes.
- Guarantee that code is correct.
- Allow undefined behavior safely.

For example:

```rust
fn main() {
    let mut value = 10;

    let reference = &mut value;

    let another_reference = &mut value; // Compiler error
}
```

Even inside an unsafe block, Rust still enforces ordinary borrowing rules.

**Important:** `unsafe` provides additional low-level capabilities, not permission to ignore every Rust safety rule.

---

## 2. The Five Unsafe Capabilities

### 2.1 Dereferencing Raw Pointers

Rust provides two raw pointer types:

```rust
*const T
*mut T
```

| Type | Description |
|---|---|
| `*const T` | Raw pointer to T through which you cannot directly mutate the pointee |
| `*mut T` | Raw pointer to T that permits mutation when the required conditions are satisfied |

Unlike references, raw pointers can:

- Be null.
- Be dangling.
- Point to uninitialized memory.
- Be misaligned.
- Point to memory that has already been deallocated.

Creating raw pointers is safe, but dereferencing them requires an unsafe block.

#### Practical Example

```rust
fn main() {
    let mut value = 100;

    let ptr: *mut i32 = &mut value;

    unsafe {
        *ptr = 200;

        println!("{}", *ptr);
    }

    println!("{value}");
}
```

Output:

```text
200
200
```

Explanation:

```rust
let ptr: *mut i32 = &mut value;
```

Converts a mutable reference into a raw mutable pointer.

```rust
*ptr = 200;
```

Dereferences the pointer and modifies the original value.

```rust
println!("{}", *ptr);
```

Dereferences the pointer to read its value.

Both dereferencing operations require `unsafe`.

#### Important Details

Before dereferencing a raw pointer, you must ensure:

- The pointer is non-null.
- The pointer is properly aligned.
- The memory is valid for the intended access.
- The value is initialized when reading.
- The pointer remains valid for the duration of the operation.
- Aliasing and mutation requirements are satisfied.

Also, `*const T` does not guarantee that the underlying memory is immutable. It only prevents direct mutation through that pointer.

---

### 2.2 Calling Unsafe Functions or Methods

Rust allows developers to define functions that require callers to uphold specific safety requirements.

#### Function Signature

```rust
unsafe fn function_name(parameters) -> ReturnType {
    // Implementation
}
```

#### Practical Example: Vec::get_unchecked()

Normally, vector indexing performs bounds checking.

```rust
fn main() {
    let numbers = vec![10, 20, 30];

    let value = numbers.get(1);

    println!("{value:?}");
}
```

Output:

```text
Some(20)
```

Alternatively, Rust provides `get_unchecked()`.

#### Function Signature

```rust
pub unsafe fn get_unchecked(
    &self,
    index: usize
) -> &T
```

Example:

```rust
fn main() {
    let numbers = vec![10, 20, 30];

    let value = unsafe {
        numbers.get_unchecked(1)
    };

    println!("{value}");
}
```

Output:

```text
20
```

#### Why Is It Unsafe?

The caller must guarantee that the index is within the vector's bounds.

For example:

```rust
let numbers = vec![10, 20, 30];

let value = unsafe {
    numbers.get_unchecked(10)
};
```

This causes undefined behavior because the index is out of bounds.

Unlike `get()`, `get_unchecked()` does not return `None` for an invalid index.

#### Common Use Cases

- Low-level data structures.
- Performance-critical code.
- Situations where index validity has already been established.
- Implementing custom collection types.

**Important:** Modern Rust compilers can often eliminate bounds checks automatically. Using `get_unchecked()` does not guarantee better performance.

---

### 2.3 Accessing or Modifying Mutable Static Variables

Rust supports global variables through the `static` keyword.

Immutable static variable:

```rust
static NUMBER: i32 = 100;

fn main() {
    println!("{NUMBER}");
}
```

Mutable static variable:

```rust
static mut COUNTER: u32 = 0;
```

Accessing or modifying mutable static variables requires unsafe operations.

#### Practical Example

```rust
static mut COUNTER: u32 = 0;

fn main() {
    unsafe {
        COUNTER += 1;

        println!("{COUNTER}");
    }
}
```

#### Why Is It Unsafe?

Mutable static variables are globally accessible.

Multiple threads could potentially access and modify the same variable simultaneously.

Without proper synchronization, this can result in a data race and undefined behavior.

Modern Rust also restricts creating references to `static mut` variables because doing so can violate aliasing requirements.

#### Safer Alternative: Atomic Variables

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn main() {
    COUNTER.fetch_add(1, Ordering::Relaxed);

    println!("{}", COUNTER.load(Ordering::Relaxed));
}
```

Atomic variables provide safe concurrent access without introducing a data race.

Other alternatives include:

- `Mutex<T>`
- `RwLock<T>`
- `OnceLock<T>`

For most applications, prefer these safer alternatives over `static mut`.

---

### 2.4 Implementing Unsafe Traits

An unsafe trait is a trait that requires implementors to satisfy safety conditions that the compiler cannot verify.

#### Syntax

```rust
unsafe trait TraitName {
    // Trait methods
}
```

Implementing an unsafe trait requires:

```rust
unsafe impl TraitName for StructName {
    // Implementation
}
```

#### Practical Example

```rust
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
```

#### Why Is It Unsafe?

The compiler cannot verify whether the implementation satisfies all safety guarantees required by the trait.

The implementor must guarantee that the implementation follows the trait's safety contract.

The method itself does not necessarily need to be unsafe.

There are two different responsibilities:

- `unsafe trait`: Defines safety requirements for implementors.
- `unsafe impl`: Promises that those requirements are satisfied.

#### Real-World Examples: Send and Sync

Rust provides two important unsafe traits:

**Send**

A type can safely be transferred between threads.

**Sync**

A type can safely be shared between threads through shared references.

These traits are fundamental to Rust's concurrency guarantees.

Incorrectly implementing them can introduce data races and undefined behavior.

---

### 2.5 Accessing Union Fields

A union allows multiple fields to occupy the same memory location.

It is similar to a C union.

#### Syntax

```rust
union MyUnion {
    integer: u32,
    float: f32,
}
```

#### Practical Example

```rust
union Number {
    integer: u32,
    float: f32,
}

fn main() {
    let number = Number {
        integer: 1065353216,
    };

    let value = unsafe {
        number.float
    };

    println!("{value}");
}
```

Output:

```text
1
```

#### Explanation

The integer `1065353216` has the same 32-bit representation as the floating-point number `1.0`.

Both fields occupy the same memory.

When accessing:

```rust
number.float
```

we interpret those bits as an `f32`.

#### Why Is It Unsafe?

The compiler cannot determine whether the selected union field contains a valid value of the requested type.

The programmer must guarantee that reading the selected field is valid.

#### Common Use Cases

- C interoperability.
- Low-level memory manipulation.
- Hardware interfaces.
- Binary data representation.

---

## 3. Function and Method Signatures

The `unsafe` keyword can appear in several declarations.

| Declaration | Purpose |
|---|---|
| `unsafe fn foo()` | Defines an unsafe function |
| `unsafe fn foo(&self)` | Defines an unsafe method |
| `unsafe trait Foo` | Defines an unsafe trait |
| `unsafe impl Foo for Bar` | Implements an unsafe trait |
| `unsafe { ... }` | Performs operations requiring unsafe guarantees |
| `unsafe extern "C" { ... }` | Declares foreign functions or statics with explicit safety requirements |

### Creating a Custom Unsafe Function

Suppose we want to read an integer from a raw pointer.

```rust
/// Returns the value pointed to by `ptr`.
///
/// # Safety
///
/// `ptr` must:
/// - Be non-null.
/// - Be properly aligned.
/// - Point to a valid initialized i32.
/// - Be valid for reading during this operation.
unsafe fn read_pointer(ptr: *const i32) -> i32 {
    unsafe {
        *ptr
    }
}

fn main() {
    let value = 100;

    let ptr = &value as *const i32;

    let result = unsafe {
        read_pointer(ptr)
    };

    println!("{result}");
}
```

Output:

```text
100
```

### Why Are There Two Unsafe Keywords?

Consider:

```rust
unsafe fn read_pointer(ptr: *const i32) -> i32
```

This declares a function whose callers must uphold its safety contract.

Now consider:

```rust
unsafe {
    *ptr
}
```

This explicitly marks the operation that requires unsafe guarantees.

Starting with the Rust 2024 Edition, the `unsafe_op_in_unsafe_fn` lint is enabled by default.

An unsafe function does not automatically make every operation inside its body implicitly permitted.

For older editions, you can enable the lint explicitly:

```rust
#![deny(unsafe_op_in_unsafe_fn)]
```

This distinction is important:

- `unsafe fn` defines the safety contract.
- `unsafe {}` acknowledges that a particular operation satisfies its safety requirements.

---

## 4. Important Details and Potential Pitfalls

Understanding unsafe syntax is relatively easy. Understanding why unsafe code can be dangerous is much more important.

### 4.1 Undefined Behavior (UB)

Undefined behavior means that your program performs an operation for which Rust does not define the behavior.

Example:

```rust
fn main() {
    let ptr: *const i32 = std::ptr::null();

    unsafe {
        println!("{}", *ptr);
    }
}
```

This dereferences a null pointer.

It is undefined behavior.

You might expect a segmentation fault, but Rust does not guarantee that.

The compiler can optimize code based on the assumption that undefined behavior never occurs.

Consequently, the actual result can be unpredictable.

### 4.2 Dangling Pointers

A dangling pointer points to memory that is no longer valid for the intended access.

Example:

```rust
fn main() {
    let ptr: *const i32;

    {
        let value = 100;
        ptr = &value;
    }

    // value has been dropped.

    unsafe {
        println!("{}", *ptr);
    }
}
```

The pointer outlives the variable it originally pointed to.

Dereferencing it is undefined behavior.

### 4.3 Memory Alignment

Every type has an alignment requirement.

For example, an `i32` generally requires 4-byte alignment.

Dereferencing a pointer that is not properly aligned for its type can cause undefined behavior.

Rust provides:

```rust
ptr.read_unaligned()
ptr.write_unaligned(value)
```

These methods are useful when working with potentially unaligned memory.

However, they do not eliminate other pointer validity requirements.

### 4.4 Aliasing and Mutable References

Rust has strict rules around mutable and immutable references.

For example:

```rust
let mut value = 100;

let reference1 = &mut value;

// Creating another mutable reference while
// the first is still being used violates borrowing rules.
```

Raw pointers can bypass some compile-time borrowing checks, but they do not eliminate the underlying memory-safety requirements.

You must still ensure that accesses follow Rust's aliasing rules.

### 4.5 Uninitialized Memory

Rust requires values to be initialized before they are read.

The `MaybeUninit<T>` type allows working with potentially uninitialized storage.

Incorrect example:

```rust
use std::mem::MaybeUninit;

fn main() {
    let value = MaybeUninit::<i32>::uninit();

    // Incorrect: memory has not been initialized.
    let number = unsafe {
        value.assume_init()
    };

    println!("{number}");
}
```

This is undefined behavior because the memory does not contain an initialized `i32`.

Correct example:

```rust
use std::mem::MaybeUninit;

fn main() {
    let mut value = MaybeUninit::<i32>::uninit();

    value.write(100);

    let number = unsafe {
        value.assume_init()
    };

    println!("{number}");
}
```

Output:

```text
100
```

`assume_init()` is unsafe because the programmer promises that the memory contains a valid initialized value.

### 4.6 Keep Unsafe Blocks as Small as Possible

Avoid writing large unsafe blocks:

```rust
unsafe {
    // 100 lines of code
}
```

Instead, isolate unsafe operations:

```rust
let result = unsafe {
    *ptr
};
```

Smaller unsafe blocks make code easier to review, debug, and audit.

### 4.7 Document Safety Requirements

Whenever you create an unsafe function or trait, document its safety contract.

Example:

```rust
/// Reads an integer from a raw pointer.
///
/// # Safety
///
/// The pointer must be valid, properly aligned,
/// initialized, and readable for this operation.
unsafe fn read_value(ptr: *const i32) -> i32 {
    unsafe {
        *ptr
    }
}
```

The `# Safety` section explains what callers must guarantee.

This is especially important when building libraries that other developers will use.

---

## 5. Common Use Cases

| Use Case | Why Unsafe Might Be Needed |
|---|---|
| Operating system development | Direct memory and hardware access |
| Embedded systems | Interacting with memory-mapped hardware registers |
| FFI | Calling C/C++ libraries |
| Custom data structures | Implementing specialized linked lists or containers |
| Performance optimization | Avoiding redundant checks when safety is independently guaranteed |
| Memory management | Controlling allocation and initialization |
| Concurrency | Implementing low-level synchronization primitives |
| Binary parsing | Reading and interpreting raw memory representations |

### 5.1 Foreign Function Interface (FFI)

Suppose you have a C function that you want to call from Rust.

C code:

```c
int add(int a, int b) {
    return a + b;
}
```

Rust code:

```rust
unsafe extern "C" {
    fn add(a: i32, b: i32) -> i32;
}

fn main() {
    let result = unsafe {
        add(10, 20)
    };

    println!("{result}");
}
```

Output:

```text
30
```

Explanation:

- `extern "C"` specifies the C calling convention.
- `unsafe extern` declares foreign functions with explicit safety requirements.
- Calling the external function requires an unsafe block.

This example assumes the C function has been compiled and linked into the Rust executable.

### 5.2 Implementing Custom Data Structures

Consider a doubly linked list.

A possible node representation is:

```rust
use std::ptr::NonNull;

struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
    prev: Option<NonNull<Node<T>>>,
}
```

Here:

- `Box<T>` provides ownership of the next node.
- `NonNull<T>` provides a non-owning raw pointer to the previous node.

`NonNull<T>` guarantees that the pointer is non-null, but does not guarantee that the pointed-to memory is valid.

The programmer must maintain the pointer validity and ownership invariants.

This is one situation where carefully controlled unsafe code can help implement a data structure with a safe public API.

### 5.3 Performance Optimization

Consider vector indexing:

```rust
let numbers = vec![10, 20, 30];

let value = numbers[1];
```

Rust performs bounds checking.

Alternatively:

```rust
let value = unsafe {
    *numbers.get_unchecked(1)
};
```

This avoids the explicit bounds check associated with ordinary indexing.

However, modern compilers can eliminate bounds checks when they can prove the index is valid.

Never assume unsafe code is faster without benchmarking.

---

## 6. Related Concepts

Understanding unsafe becomes easier when you understand the concepts surrounding it.

### 6.1 Raw Pointers

**Highest Priority**

Learn:

- `*const T`
- `*mut T`
- Pointer creation and dereferencing.
- Null pointers.
- Dangling pointers.
- Pointer arithmetic.
- `std::ptr`.

Raw pointers are one of the primary reasons unsafe Rust exists.

### 6.2 Ownership and Borrowing

**Highest Priority**

Learn:

- Ownership rules.
- Shared references (`&T`).
- Mutable references (`&mut T`).
- Lifetimes.
- Aliasing.
- Exclusive access.

Unsafe code must still respect fundamental memory-safety requirements.

### 6.3 Memory Layout

Learn:

- Stack and heap.
- Memory alignment.
- Padding.
- `std::mem::size_of`.
- `std::mem::align_of`.
- `#[repr(C)]`.
- `#[repr(transparent)]`.

Understanding memory representation is essential for low-level programming and FFI.

### 6.4 MaybeUninit

Learn:

- `MaybeUninit<T>`.
- `assume_init()`.
- `write()`.
- Partially initialized memory.
- Initialization guarantees.

It allows working with memory before a valid value of the desired type has been initialized.

### 6.5 Unsafe Traits

Learn:

- `unsafe trait`.
- `unsafe impl`.
- `Send`.
- `Sync`.
- Thread safety guarantees.

These concepts are essential when implementing custom concurrent data structures.

### 6.6 Interior Mutability

Learn:

- `Cell<T>`.
- `RefCell<T>`.
- `UnsafeCell<T>`.
- `Mutex<T>`.
- `RwLock<T>`.

These types provide different mechanisms for allowing mutation through shared ownership.

`UnsafeCell<T>` is particularly important because it is the fundamental primitive that permits interior mutability in Rust.

### 6.7 Undefined Behavior (UB)

Learn:

- Invalid memory access.
- Data races.
- Invalid references.
- Invalid values.
- Use-after-free.
- Double-free.

Understanding undefined behavior is essential when writing unsafe code.

---

## 7. Important Standard Library Functions and Types

| API | Purpose |
|---|---|
| `std::ptr::read` | Reads a value from a raw pointer |
| `std::ptr::write` | Writes a value to a raw pointer |
| `std::ptr::copy` | Copies memory without requiring non-overlapping regions |
| `std::ptr::copy_nonoverlapping` | Copies memory between non-overlapping regions |
| `std::ptr::drop_in_place` | Drops a value at a memory location |
| `std::ptr::null` | Creates a null const pointer |
| `std::ptr::null_mut` | Creates a null mutable pointer |
| `std::mem::MaybeUninit` | Represents potentially uninitialized storage |
| `std::mem::ManuallyDrop` | Prevents automatic destruction |
| `std::mem::transmute` | Reinterprets a value as another type |
| `Vec::set_len` | Changes vector length without initializing newly included elements |
| `Vec::get_unchecked` | Gets an element without bounds checking |
| `NonNull<T>` | Represents a non-null raw pointer |
| `UnsafeCell<T>` | Provides the foundation for interior mutability |

### Important Warnings

Pay particular attention to:

- `transmute`: Reinterprets bits and requires strict validity guarantees.
- `set_len`: Incorrectly increasing a vector's length can expose uninitialized elements.
- `ptr::read`: Performs a bitwise read without automatically leaving the original value initialized in the ordinary ownership sense. It can cause double-drop problems if ownership is mishandled.
- `ptr::write`: Writes without dropping the previous value at the destination.

These APIs are powerful but require a solid understanding of ownership and memory management.

---

## 8. Recommended Learning Roadmap

A recommended order for learning unsafe Rust:

1. **Raw Pointers**
   - `*const T`
   - `*mut T`
   - Dereferencing
   - Pointer arithmetic
   - Pointer validity

2. **Unsafe Functions and Blocks**
   - Defining unsafe functions.
   - Calling unsafe functions.
   - Safety contracts.
   - Documenting `# Safety`.

3. **Memory Management**
   - `MaybeUninit`.
   - `ManuallyDrop`.
   - `ptr::read`.
   - `ptr::write`.
   - Allocation and deallocation.

4. **Memory Layout**
   - Alignment.
   - Padding.
   - Representation attributes.
   - Struct memory layout.

5. **Unsafe Traits and Concurrency**
   - `Send`.
   - `Sync`.
   - `UnsafeCell`.
   - Atomics.
   - Synchronization.

6. **Practical Implementation**
   - Build a custom data structure using unsafe code.
   - Maintain memory-safety invariants.
   - Expose a safe public API.

---

## 9. Recommended Resources

1. **The Rust Programming Language — Unsafe Rust**

   https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html

   A good starting point for understanding unsafe Rust.

2. **The Rustonomicon**

   https://doc.rust-lang.org/nomicon/

   A deeper resource covering unsafe Rust, memory safety, and advanced language concepts.

3. **The Rust Reference — Unsafe Keyword**

   https://doc.rust-lang.org/reference/unsafe-keyword.html

   The formal language reference for the unsafe keyword.

---

## 10. Final Mental Model

Remember this distinction:

### Safe Rust

The compiler verifies the safety rules for you.

You work with:

- Ownership.
- Borrowing.
- References.
- Safe abstractions.

### Unsafe Rust

You take responsibility for guarantees that the compiler cannot verify.

You gain additional capabilities:

- Raw pointer dereferencing.
- Unsafe function calls.
- Mutable static access.
- Unsafe trait implementations.
- Union field access.

### Ultimate Goal

Write the smallest possible amount of unsafe code and expose a safe interface to the rest of your application.

For example, Rust's standard library internally uses unsafe code to implement abstractions such as `Vec<T>`, while allowing developers to use vectors safely.

**The most important principle:**

Unsafe Rust gives you low-level control. Safe Rust gives you confidence when using that control through well-designed abstractions.
