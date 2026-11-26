# Option Enum (`Option<T>`)

## 1. Introduction

`Option<T>` is an enum provided by Rust's standard library that represents an optional value.

Its definition is approximately:

```rust
pub enum Option<T> {
    None,
    Some(T),
}
```

It has two variants:

- `Some(T)` - Represents the presence of a value.
- `None` - Represents the absence of a value.

### Why do we need Option?

In many programming languages, a variable or function can return a null value to represent the absence of data.

For example, JavaScript:

```javascript
let user = null;
```

C++:

```cpp
int* ptr = nullptr;
```

Rust takes a different approach. Instead of allowing a value to be absent implicitly, it makes the possibility of absence part of the type system.

Example:

```rust
fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Shafqat"))
    } else {
        None
    }
}
```

The return type communicates that the function might return a `String` or might not return anything.

The caller must handle both possibilities.

### Common use cases

- Representing a value that might not exist.
- Representing the next node in a linked list.
- Returning optional search results.
- Handling optional configuration values.
- Representing optional references to existing data.
- Handling values that may or may not be initialized.

Example:

```rust
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
}
```

The `next` field represents either another node or the end of the linked list.

---

## 2. Memory Layout of Option

At a conceptual level, an enum needs to represent:

1. Which variant is active.
2. The value associated with that variant, if any.

The information identifying the active variant is called a **discriminant**.

For example, a simplified conceptual representation of `Option<i32>` might look like:

```text
Option<i32>

+----------------------+----------------------+
|      Discriminant    |       Value          |
+----------------------+----------------------+
|          0           |       Unused         | None
+----------------------+----------------------+
|          1           |         10           | Some(10)
+----------------------+----------------------+
```

This is only a conceptual representation. Rust does not guarantee this exact memory layout.

For types such as `i32`, an additional discriminant is generally needed because every possible `i32` bit pattern is valid.

However, Rust provides an important optimization for certain types.

### 2.1 Null Pointer Optimization (NPO)

Some types have invalid or unavailable bit patterns that Rust can use to represent `None`.

For example:

```rust
Option<&i32>
```

A valid Rust reference cannot be null.

Therefore, Rust can represent:

- `Some(&value)` using a non-null pointer.
- `None` using a null pointer representation.

This allows `Option<&i32>` to have the same size and alignment as `&i32`.

The same optimization is guaranteed for several types, including:

- `&T` where `T: Sized`.
- `&mut T` where `T: Sized`.
- `Box<T>` under the documented sized/global-allocator conditions.
- `NonNull<T>` where `T: Sized`.
- Non-zero integer types such as `NonZeroU32`.
- Function pointers.

The guarantee also applies to qualifying `#[repr(transparent)]` wrappers.

**Important:** Do not assume that every `Option<T>` has the same size as `T`. The optimization only applies to documented types.

### 2.2 Checking memory size using size_of()

Rust provides:

```rust
std::mem::size_of::<T>()
```

This returns the size of a type in bytes.

Example:

```rust
use std::mem::size_of;

fn main() {
    println!("i32: {}", size_of::<i32>());
    println!("Option<i32>: {}", size_of::<Option<i32>>());

    println!("&i32: {}", size_of::<&i32>());
    println!("Option<&i32>: {}", size_of::<Option<&i32>>());

    println!("Box<i32>: {}", size_of::<Box<i32>>());
    println!("Option<Box<i32>>: {}", size_of::<Option<Box<i32>>>());

    println!("&mut i32: {}", size_of::<&mut i32>());
    println!("Option<&mut i32>: {}", size_of::<Option<&mut i32>>());

    println!("String: {}", size_of::<String>());
    println!("Option<String>: {}", size_of::<Option<String>>());
}
```

Typical results on a 64-bit target:

| Type | Size |
|---|---:|
| `i32` | 4 bytes |
| `Option<i32>` | 8 bytes |
| `&i32` | 8 bytes |
| `Option<&i32>` | 8 bytes |
| `Box<i32>` | 8 bytes |
| `Option<Box<i32>>` | 8 bytes |
| `&mut i32` | 8 bytes |
| `Option<&mut i32>` | 8 bytes |
| `String` | 24 bytes |
| `Option<String>` | 24 bytes |

These are typical results, not universal guarantees for every type.

The equal-size cases involving documented NPO types are guaranteed.

### 2.3 Stack and Heap Memory

Consider:

```rust
let a: Option<Box<i32>> = Some(Box::new(100));
```

There are two different memory locations to understand.

**Stack:**

The `Option<Box<i32>>` contains a pointer-sized representation on a typical 64-bit target.

**Heap:**

The actual `i32` value (`100`) is stored in a separate heap allocation owned by the `Box`.

Conceptually:

```text
STACK
+-------------------------+
| Option<Box<i32>>        |
|                         |
| Pointer: 0x1000         |
+-------------------------+
              |
              |
              v
HEAP
+-------------------------+
| 100                     |
+-------------------------+
```

Important details:

- `None::<Box<i32>>` does not allocate heap memory.
- `Some(Box::new(100))` owns a heap allocation.
- The `Option` itself does not automatically mean heap allocation.

The same principle applies to linked lists using `Option<Box<ListNode>>`.

---

## 3. Option with Pointers and References

Understanding the difference between ownership and borrowing is essential when working with `Option`.

### 3.1 Option<Box<T>>

Example:

```rust
let node: Option<Box<i32>> = Some(Box::new(10));
```

Meaning:

An optional owning pointer to a heap-allocated value.

Characteristics:

- Owns the contained value.
- The value is heap allocated.
- Can transfer ownership.
- When dropped, the owned allocation is released.

Common use cases:

- Linked lists.
- Binary trees.
- Recursive data structures.
- Dynamically allocated objects.

Example linked-list structure:

```rust
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
}
```

`Box` is necessary because a directly recursive `ListNode` would have an infinitely sized type.

### 3.2 Option<&T>

Example:

```rust
let value = 100;

let node: Option<&i32> = Some(&value);
```

Meaning:

An optional immutable borrowed reference to an existing value.

Characteristics:

- Does not own the value.
- Does not allocate memory.
- Cannot modify the value through this reference.
- Cannot outlive the referenced value.

Common use case: returning a reference to a value found during a search.

Example:

```rust
fn find<'a>(
    head: &'a Option<Box<ListNode>>,
    target: i32,
) -> Option<&'a ListNode> {

    let mut current = head.as_deref();

    while let Some(node) = current {
        if node.val == target {
            return Some(node);
        }

        current = node.next.as_deref();
    }

    None
}
```

The function returns an optional borrowed reference without transferring ownership of the node.

### 3.3 Option<&mut T>

Example:

```rust
let mut value = 100;

let node: Option<&mut i32> = Some(&mut value);
```

Meaning:

An optional mutable borrowed reference to an existing value.

Characteristics:

- Does not own the value.
- Can modify the value through the mutable reference.
- Cannot outlive the referenced value.
- Allows the caller to provide optional mutable access.

Example:

```rust
fn update(value: Option<&mut i32>) {
    if let Some(v) = value {
        *v = 200;
    }
}

fn main() {
    let mut number = 100;

    update(Some(&mut number));

    println!("{number}"); // 200
}
```

### 3.4 Option<*const T> and Option<*mut T>

Rust also provides raw pointers:

```rust
*const T
*mut T
```

Example:

```rust
let ptr: Option<*const i32> = None;
```

Characteristics of raw pointers:

- Can be null.
- Can be dangling.
- Do not provide Rust lifetime guarantees.
- Dereferencing requires an `unsafe` block.

Unlike `Option<&T>`, `Option<*const T>` does not have the documented Null Pointer Optimization guarantee.

On a typical 64-bit target, it commonly occupies 16 bytes, but this layout is not guaranteed.

**Recommendation:** Prefer safe references and `Box` unless raw pointers are necessary for unsafe data structures, FFI, or low-level systems programming.

---

## 4. Difference Between Option<&T> and &Option<T>

These two types look similar but represent different things.

### 4.1 Option<&T>

Example:

```rust
let value = 100;

let a: Option<&i32> = Some(&value);
let b: Option<&i32> = None;
```

Meaning:

The reference itself is optional.

Possible states:

```text
Some(&value)
None
```

You might have a reference, or you might not have one.

### 4.2 &Option<T>

Example:

```rust
let value: Option<i32> = Some(100);

let a: &Option<i32> = &value;
```

Meaning:

You have a reference to an existing Option, but the Option itself might contain a value or might be empty.

Possible states:

```text
&Some(100)
&None
```

### 4.3 Visual Comparison

```text
Option<&i32>

Option
  |
  +---- Some(&i32)
  |
  +---- None
```

```text
&Option<i32>

Reference
    |
    v
  Option
    |
    +---- Some(100)
    |
    +---- None
```

### 4.4 When to Use Each

Use `Option<&T>` when:

- A function might receive a reference or no reference.
- You want to return an optional borrowed value.
- You do not want to transfer ownership.

Use `&Option<T>` when:

- The caller owns an Option.
- You want to inspect the Option without taking ownership.
- You want to borrow the container itself.

---

## 5. Difference Between Option<&mut T> and &mut Option<T>

This distinction is particularly important when manipulating linked lists.

### 5.1 Option<&mut T>

Example:

```rust
let mut value = 100;

let a: Option<&mut i32> = Some(&mut value);
```

Meaning:

You might have mutable access to a value, or you might have no reference.

### 5.2 &mut Option<T>

Example:

```rust
let mut value: Option<i32> = Some(100);

let a: &mut Option<i32> = &mut value;
```

Meaning:

You have mutable access to the Option itself.

You can:

- Modify the contained value.
- Replace `Some(value)` with `None`.
- Replace `None` with `Some(value)`.

Example:

```rust
fn example(value: &mut Option<i32>) {
    *value = Some(200);
}
```

### Key Difference

`Option<&mut T>` gives optional mutable access to the contained value.

`&mut Option<T>` gives mutable access to the container itself, including whether a value exists.

This is why the following declaration is useful in linked-list deletion:

```rust
let mut current = &mut head;
```

The type is:

```rust
&mut Option<Box<ListNode>>
```

We want to modify the link itself, not just access the node.

---

# 6. Important Option Methods

## 6.1 Checking Whether a Value Exists

| Method | Purpose |
|---|---|
| `is_some()` | Checks whether a value exists. |
| `is_none()` | Checks whether the Option is empty. |
| `is_some_and()` | Checks whether a contained value satisfies a condition. |
| `is_none_or()` | Returns true if empty or if the contained value satisfies a condition. |

Example:

```rust
let value = Some(10);

assert!(value.is_some());
assert!(!value.is_none());

assert!(value.is_some_and(|v| v > 5));
assert!(value.is_none_or(|v| v > 5));
```

Important: `is_some_and()` and `is_none_or()` consume the Option. Use `as_ref()` first if you need to preserve an owned, non-Copy Option.

## 6.2 Extracting the Contained Value

| Method | Purpose |
|---|---|
| `unwrap()` | Extracts the value or panics. |
| `expect()` | Same as unwrap, but provides a custom panic message. |
| `unwrap_or()` | Returns the contained value or a default. |
| `unwrap_or_else()` | Calculates a default lazily. |
| `unwrap_or_default()` | Uses `T::default()` when empty. |
| `take()` | Transfers ownership of the value and leaves None. |
| `replace()` | Replaces the value and returns the previous Option. |

### unwrap()

```rust
let value = Some(10);

let result = value.unwrap();

assert_eq!(result, 10);
```

`unwrap()` panics if the Option is None.

It consumes the Option when the contained type is not Copy.

### expect()

```rust
let value = Some(10);

let result = value.expect("Expected a value");
```

Prefer `expect()` over `unwrap()` when a panic is intentional and a useful error message is needed.

### unwrap_or()

```rust
let value: Option<i32> = None;

let result = value.unwrap_or(100);
```

Result:

```rust
100
```

### unwrap_or_else()

```rust
let value: Option<i32> = None;

let result = value.unwrap_or_else(|| {
    println!("Calculating default...");
    100
});
```

The closure executes only if the Option is None.

### unwrap_or_default()

```rust
let value: Option<String> = None;

let result = value.unwrap_or_default();

assert_eq!(result, "");
```

Uses the default value provided by the `Default` trait.

### take()

One of the most useful methods for linked-list manipulation.

Signature:

```rust
pub const fn take(&mut self) -> Option<T>
```

Example:

```rust
let mut value = Some(100);

let extracted = value.take();

println!("{:?}", extracted); // Some(100)
println!("{:?}", value);     // None
```

It transfers ownership of the original value and replaces the original Option with None.

Useful when working with mutable references and ownership transfer.

### replace()

```rust
let mut value = Some(100);

let previous = value.replace(200);

println!("{:?}", previous); // Some(100)
println!("{:?}", value);    // Some(200)
```

Unlike `take()`, it replaces the current value with another Some value.

## 6.3 Borrowing the Contained Value

These methods are especially important when working with ownership and references.

| Method | Transformation |
|---|---|
| `as_ref()` | `&Option<T>` to `Option<&T>` |
| `as_mut()` | `&mut Option<T>` to `Option<&mut T>` |
| `as_deref()` | `Option<Box<T>>` to `Option<&T>` |
| `as_deref_mut()` | `Option<Box<T>>` to `Option<&mut T>` |

### as_ref()

```rust
let value = Some(String::from("Rust"));

let borrowed = value.as_ref();

println!("{:?}", borrowed);
println!("{:?}", value);
```

It creates an immutable reference to the contained value without consuming the original Option.

### as_mut()

```rust
let mut value = Some(String::from("Rust"));

let borrowed = value.as_mut();

if let Some(v) = borrowed {
    v.push_str(" Programming");
}

println!("{:?}", value);
```

Result:

```text
Some("Rust Programming")
```

### as_deref()

```rust
let value = Some(Box::new(100));

let borrowed = value.as_deref();
```

Resulting type:

```rust
Option<&i32>
```

It borrows the Option's contents and dereferences the contained Box.

Useful for linked-list traversal:

```rust
let mut current = head.as_deref();

while let Some(node) = current {
    println!("{}", node.val);

    current = node.next.as_deref();
}
```

### as_deref_mut()

```rust
let mut current = head.as_deref_mut();
```

Resulting type:

```rust
Option<&mut ListNode>
```

Useful when traversing and modifying nodes.

## 6.4 Transforming Values Using map()

`map()` transforms a contained value without manually matching Some and None.

Signature:

```rust
pub fn map<U, F>(self, f: F) -> Option<U>
where
    F: FnOnce(T) -> U
```

Example:

```rust
let value = Some(10);

let result = value.map(|v| v * 2);

assert_eq!(result, Some(20));
```

If the original Option is None, the closure is not executed and the result remains None.

Example:

```rust
let name = Some(String::from("Shafqat"));

let length = name.map(|n| n.len());

assert_eq!(length, Some(7));
```

Transformation:

```text
Option<T> -> Option<U>
```

Important: `map()` consumes the Option. Use `as_ref().map(...)` when you want to preserve the original value.

## 6.5 Combining Operations Using and_then()

`and_then()` is useful when the closure itself returns an Option.

Signature:

```rust
pub fn and_then<U, F>(self, f: F) -> Option<U>
where
    F: FnOnce(T) -> Option<U>
```

Example:

```rust
fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Shafqat"))
    } else {
        None
    }
}

fn find_user_email(name: String) -> Option<String> {
    if name == "Shafqat" {
        Some(String::from("shafqat@example.com"))
    } else {
        None
    }
}

let email = find_user(1).and_then(find_user_email);
```

Difference between map() and and_then():

| Method | Closure returns | Final type |
|---|---|---|
| `map()` | `U` | `Option<U>` |
| `and_then()` | `Option<U>` | `Option<U>` |

Example:

```rust
Some(10).map(|v| Some(v * 2));
// Some(Some(20))

Some(10).and_then(|v| Some(v * 2));
// Some(20)
```

`and_then()` is also known as flat_map in functional programming.

## 6.6 Converting Option into Result

Rust provides two important types:

```rust
Option<T>
Result<T, E>
```

- Option represents the presence or absence of a value.
- Result represents success or failure with an error.

### ok_or()

```rust
let value: Option<i32> = Some(10);

let result: Result<i32, &str> = value.ok_or("Value not found");
```

Result:

```rust
Ok(10)
```

For None:

```rust
let value: Option<i32> = None;

let result = value.ok_or("Value not found");
```

Result:

```rust
Err("Value not found")
```

### ok_or_else()

Calculates the error lazily:

```rust
let value: Option<i32> = None;

let result = value.ok_or_else(|| {
    String::from("Value was not found")
});
```

### transpose()

A particularly useful method for combining Option and Result.

Transformation:

```text
Option<Result<T, E>>
        |
        v
Result<Option<T>, E>
```

Example:

```rust
let value: Option<Result<i32, &str>> = Some(Ok(10));

let result = value.transpose();
```

Result:

```rust
Ok(Some(10))
```

Practical example:

```rust
fn parse_optional_number(
    value: Option<&str>
) -> Result<Option<i32>, std::num::ParseIntError> {

    value.map(str::parse::<i32>).transpose()
}
```

Possible outcomes:

| Input | Output |
|---|---|
| `Some("123")` | `Ok(Some(123))` |
| `None` | `Ok(None)` |
| `Some("abc")` | `Err(ParseIntError)` |

## 6.7 Other Useful Transformation Methods

| Method | Purpose |
|---|---|
| `flatten()` | Removes one level of nested Option. |
| `filter()` | Keeps a value only if a condition is satisfied. |
| `or()` | Uses another Option if the first is None. |
| `or_else()` | Lazily calculates an alternative Option. |
| `zip()` | Combines two Some values into a tuple. |
| `zip_with()` | Combines two Some values using a function. |
| `inspect()` | Observes the contained value without changing it. |

### flatten()

```rust
let value = Some(Some(10));

let result = value.flatten();

assert_eq!(result, Some(10));
```

Transformation:

```text
Option<Option<T>> -> Option<T>
```

### filter()

```rust
let value = Some(10);

let result = value.filter(|&v| v > 5);

assert_eq!(result, Some(10));
```

If the condition is false, the result is None.

### or_else()

```rust
let value: Option<i32> = None;

let result = value.or_else(|| Some(100));

assert_eq!(result, Some(100));
```

### zip()

```rust
let a = Some(10);
let b = Some("Rust");

let result = a.zip(b);

assert_eq!(result, Some((10, "Rust")));
```

If either Option is None, the result is None.

### inspect()

```rust
let value = Some(10);

let result = value.inspect(|v| {
    println!("Value: {v}");
});

assert_eq!(result, Some(10));
```

Useful for debugging an Option chain without changing its contents.

---

## 7. Advanced Option Methods

### 7.1 get_or_insert()

Inserts a value only if the Option is currently None.

```rust
let mut value: Option<i32> = None;

let result = value.get_or_insert(100);
```

Result:

```rust
value == Some(100)
```

The method returns:

```rust
&mut i32
```

This allows immediate modification:

```rust
let mut value = None;

let number = value.get_or_insert(100);

*number += 50;

assert_eq!(value, Some(150));
```

### 7.2 get_or_insert_with()

Similar to get_or_insert(), but calculates the value lazily.

```rust
let mut value: Option<String> = None;

let result = value.get_or_insert_with(|| {
    println!("Creating String");

    String::from("Rust")
});
```

The closure executes only when the Option is None.

Useful when creating the default value is expensive.

### 7.3 insert()

Always replaces the existing value.

```rust
let mut value = Some(100);

let result = value.insert(200);
```

The result is a mutable reference to the newly inserted value.

The previous value is dropped.

Difference:

| Method | Behavior |
|---|---|
| `get_or_insert()` | Inserts only when None. |
| `get_or_insert_with()` | Lazily inserts only when None. |
| `insert()` | Always replaces the existing value. |

### 7.4 iter() and iter_mut()

An Option can be treated as a collection containing zero or one elements.

```rust
let value = Some(10);

for v in value.iter() {
    println!("{v}");
}
```

If the Option is None, the loop executes zero times.

Three related methods:

| Method | Iterator yields |
|---|---|
| `into_iter()` | `T` |
| `iter()` | `&T` |
| `iter_mut()` | `&mut T` |

Example:

```rust
let mut value = Some(10);

// Immutable iteration
for v in value.iter() {
    println!("{v}");
}

// Mutable iteration
for v in value.iter_mut() {
    *v += 10;
}

assert_eq!(value, Some(20));
```

`into_iter()` consumes the Option when the contained type is not Copy.

### 7.5 copied() and cloned()

These methods convert an Option containing a reference into an Option containing an owned value.

#### copied()

```rust
let value = Some(&10);

let copied = value.copied();

assert_eq!(copied, Some(10));
```

Requires the contained type to implement Copy.

#### cloned()

```rust
let name = String::from("Rust");

let value = Some(&name);

let cloned = value.cloned();

assert_eq!(cloned, Some(String::from("Rust")));
```

Requires the contained type to implement Clone.

Difference:

- `copied()` requires Copy.
- `cloned()` requires Clone.

Avoid unnecessary cloning when borrowing is sufficient.

### 7.6 as_slice() and as_mut_slice()

An Option can be viewed as a slice containing either zero or one elements.

```rust
let value = Some(10);

let slice: &[i32] = value.as_slice();
```

For Some(10), the slice contains one element.

For None, the slice contains zero elements.

Example:

```rust
let value: Option<i32> = None;

let slice = value.as_slice();

assert_eq!(slice.len(), 0);
```

Useful when integrating optional values with APIs that accept slices.

---

## 8. Important Ownership Rules

When working with Option, the most important question is:

**Does this method consume the Option, borrow it, or modify it?**

| Operation | Ownership behavior |
|---|---|
| `unwrap()` | Consumes Option. |
| `expect()` | Consumes Option. |
| `map()` | Consumes Option. |
| `and_then()` | Consumes Option. |
| `filter()` | Consumes Option. |
| `or_else()` | Consumes Option. |
| `as_ref()` | Borrows contents immutably. |
| `as_mut()` | Borrows contents mutably. |
| `as_deref()` | Borrows and dereferences. |
| `as_deref_mut()` | Mutably borrows and dereferences. |
| `take()` | Moves contents out, leaving None. |
| `replace()` | Replaces contents and returns the previous Option. |
| `get_or_insert()` | Mutably borrows contents, inserting if necessary. |
| `iter()` | Iterates over immutable references. |
| `iter_mut()` | Iterates over mutable references. |

**Important clarification:** A method consuming an Option does not necessarily move the contained value. If the contained type implements Copy, copying may occur instead.

### Common Rust Ownership Errors

When working with Option and references, you may encounter:

- E0382: Use of moved value.
- E0507: Cannot move out of borrowed content.
- E0499: Cannot borrow as mutable more than once.
- E0502: Cannot borrow as mutable because it is also borrowed as immutable.
- E0716: Temporary value dropped while borrowed.

When these errors occur, ask:

1. Am I moving the Option?
2. Am I borrowing the Option?
3. Am I borrowing the value inside the Option?
4. Am I borrowing a field of a temporary value?
5. Does the reference remain valid for as long as I need it?

These questions help diagnose many Rust ownership and borrowing problems.

---

## 9. The ? Operator and Other Useful Language Features

### 9.1 The ? Operator

The `?` operator allows early propagation of None or an error.

Example:

```rust
fn get_value() -> Option<i32> {
    let a = Some(10);

    let b = a?;

    Some(b * 2)
}
```

If `a` is Some(10), the operator extracts 10.

If `a` is None, the function immediately returns None.

Conceptually:

```rust
let b = match a {
    Some(value) => value,
    None => return None,
};
```

The `?` operator also works with Result.

Example:

```rust
fn calculate() -> Result<i32, String> {
    let value: Result<i32, String> = Ok(10);

    let number = value?;

    Ok(number * 2)
}
```

For Result, an error is propagated instead of None.

The return type must support the corresponding propagation.

### 9.2 if let

Useful when you only care about one enum variant.

Instead of:

```rust
match value {
    Some(v) => println!("{v}"),
    None => {}
}
```

Write:

```rust
if let Some(v) = value {
    println!("{v}");
}
```

### 9.3 while let

Useful for repeatedly processing values while they match a pattern.

Example linked-list traversal:

```rust
while let Some(node) = current {
    println!("{}", node.val);

    current = node.next.as_ref();
}
```

Common use cases:

- Linked-list traversal.
- Reading iterators.
- Processing queues.
- Repeatedly extracting optional values.

### 9.4 let-else

A useful feature for handling early-return conditions without deeply nested match expressions.

Example:

```rust
let value: Option<i32> = Some(10);

let Some(number) = value else {
    return;
};

println!("{number}");
```

Behavior:

- If Some(number), execution continues.
- If None, the else block must diverge, such as with return, break, or panic!.

Practical example:

```rust
fn get_first_node(head: &Option<Box<ListNode>>) {
    let Some(first) = head.as_ref() else {
        return;
    };

    println!("{}", first.val);
}
```

### 9.5 ? with Method Chaining

You can combine ? with Option methods to access nested optional values.

Example:

```rust
fn get_next_value(
    head: &Option<Box<ListNode>>
) -> Option<i32> {

    Some(head.as_ref()?.next.as_ref()?.val)
}
```

Execution:

1. `head.as_ref()?` gets the first node.
2. `.next.as_ref()?` gets the next node.
3. `.val` accesses its value.
4. `Some(...)` returns the result.

If either node does not exist, None is returned immediately.

This is particularly useful for nested optional structures.

---

## 10. Applying Option to Linked-List Manipulation

Consider the following node definition:

```rust
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}
```

An improved implementation of LeetCode 2095:

```rust
fn delete_middle(
    mut head: Option<Box<ListNode>>
) -> Option<Box<ListNode>> {

    // Pass 1: Calculate the length.
    let mut len = 0;
    let mut current = head.as_ref();

    while let Some(node) = current {
        len += 1;
        current = node.next.as_ref();
    }

    // Pass 2: Navigate to the middle link.
    let mut current = &mut head;

    for _ in 0..(len / 2) {
        current = &mut current.as_mut()?.next;
    }

    // Extract the middle node.
    let mut middle = current.take()?;

    // Reconnect the linked list.
    *current = middle.next.take();

    head
}
```

### Understanding Ownership in Each Operation

**First traversal:**

```rust
let mut current = head.as_ref();
```

Type:

```rust
Option<&Box<ListNode>>
```

We borrow the list immutably.

We do not take ownership of any node.

**Second traversal:**

```rust
let mut current = &mut head;
```

Type:

```rust
&mut Option<Box<ListNode>>
```

We obtain mutable access to the links themselves.

**Moving to the next link:**

```rust
current = &mut current.as_mut()?.next;
```

Steps:

1. `as_mut()` produces `Option<&mut Box<ListNode>>`.
2. `?` extracts the mutable reference.
3. `.next` accesses the next link.
4. `&mut` creates a mutable reference to that link.

The cursor now points to the next `Option<Box<ListNode>>`.

**Extracting the middle node:**

```rust
let mut middle = current.take()?;
```

The original link becomes None.

Ownership of the middle node is transferred to `middle`.

**Reconnecting the linked list:**

```rust
*current = middle.next.take();
```

The next node is transferred into the original link.

When `middle` goes out of scope, the removed node is dropped.

This example demonstrates three important ownership operations:

1. Borrowing the contents.
2. Mutably borrowing the links.
3. Transferring ownership using `take()`.

---

## 11. Important Things to Avoid

### Avoid unnecessary unwrap()

Using unwrap() is acceptable when a value is guaranteed to exist, but it panics when the Option is None.

Prefer pattern matching, `?`, or an appropriate default when absence is expected.

### Avoid unnecessary cloning

Do not clone an entire value just to access it.

Use:

```rust
as_ref()
as_mut()
as_deref()
as_deref_mut()
```

when borrowing is sufficient.

### Avoid unnecessary unsafe code

Do not manually manipulate pointer representations or use transmute just to work with Option.

Prefer safe Rust abstractions.

### Understand the difference between pointer types

- `Option<&T>`: Optional borrowed reference.
- `Option<Box<T>>`: Optional owning pointer.
- `Option<*const T>`: Optional raw pointer.
- `&Option<T>`: Borrowed reference to an optional value.
- `&mut Option<T>`: Mutable reference to an optional value.

---

## 12. Important Concepts to Remember

The following concepts are particularly important when working with Rust data structures.

### Memory and Representation

- `Option<T>` uses an enum representation.
- Rust uses discriminants to identify enum variants.
- Null Pointer Optimization can eliminate extra storage for qualifying types.
- `size_of::<T>()` checks the size of a type.
- `Option<Box<T>>` is useful for recursive data structures.

### Ownership and References

- `Option<&T>` represents an optional immutable reference.
- `Option<&mut T>` represents an optional mutable reference.
- `&Option<T>` represents a reference to an optional value.
- `&mut Option<T>` provides mutable access to the container itself.
- `take()` transfers ownership and leaves None.
- `as_ref()` and `as_mut()` allow borrowing without consuming the original Option.

### Important Methods

- `unwrap()`, `expect()`.
- `unwrap_or()`, `unwrap_or_else()`, `unwrap_or_default()`.
- `take()`, `replace()`.
- `as_ref()`, `as_mut()`.
- `as_deref()`, `as_deref_mut()`.
- `map()`, `and_then()`, `filter()`, `flatten()`.
- `ok_or()`, `ok_or_else()`, `transpose()`.
- `get_or_insert()`, `get_or_insert_with()`, `insert()`.
- `iter()`, `iter_mut()`, `into_iter()`.
- `copied()`, `cloned()`, `zip()`, `inspect()`.

### Useful Language Features

- `?` operator.
- `if let`.
- `while let`.
- `let-else`.
- Method chaining with `?`.

---

## 13. Recommended Learning Exercises

Implement the following exercises to strengthen your understanding.

1. Write a function that accepts `Option<String>` and returns its length as `Option<usize>` without consuming the original String.
2. Write a function that accepts `&mut Option<i32>` and changes None into Some(100).
3. Write a function that removes the first node from a linked list using `take()`.
4. Write a function that traverses a linked list using `as_deref()`.
5. Write a function that accepts two `Option<i32>` values and returns their sum using `zip()` and `map()`.
6. Write a function that parses an optional string into an optional integer while preserving parsing errors using `transpose()`.
7. Write a function that returns a mutable reference to a particular linked-list node using `Option<&mut ListNode>`.

---

## 14. Official Documentation and References

- [Rust Option Documentation](https://doc.rust-lang.org/std/option/)
- [Option Enum and Methods](https://doc.rust-lang.org/std/option/enum.Option.html)
- [Rustonomicon: Nullable Pointer Optimization](https://doc.rust-lang.org/nomicon/ffi.html#the-nullable-pointer-optimization)
- [Rust Reference: Question Mark Operator](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-question-mark-operator)

---

## 15. Final Takeaways

The most important concepts to understand deeply are:

1. `Option<T>` versus `Option<&T>` versus `&Option<T>`.
2. `as_ref()` versus `as_mut()` versus `take()`.
3. `Option<Box<T>>` and Null Pointer Optimization.
4. `map()` versus `and_then()`.
5. Ownership transfer versus borrowing.

These concepts are useful beyond linked lists. They apply to binary trees, graphs, iterators, queues, stacks, and many other Rust data structures.

**Remember:** Rust's Option is not just a way to represent a missing value. It is also an important tool for expressing ownership, borrowing, and state transitions safely.