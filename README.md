
# Rust Knowledge Base

A personal knowledge base containing practical notes, examples, and important concepts related to the Rust programming language.

## Purpose

The purpose of this repository is to maintain a collection of Rust notes that can be revisited whenever needed to refresh knowledge, understand previously learned concepts, and improve practical Rust programming skills.

Rather than documenting the entire Rust language, this repository focuses on useful methods, functions, language features, standard library APIs, and concepts encountered during learning and project development.

## Repository Structure

- `basics/` - Fundamental Rust concepts and commonly used methods.
- `standard-library/` - Useful Rust standard library functionality.
- `macros/` - Built-in and commonly used macros.
- `examples/` - Standalone Rust examples demonstrating practical implementations.

## Note Format

Each topic aims to include:

- Purpose and explanation
- Function or method signature
- Practical code example
- Important details and potential pitfalls
- Common use cases
- Related concepts

## How to Compile and Run Examples

The `examples/` directory contains standalone Rust source files demonstrating practical implementations of different Rust concepts.

You can compile and execute these files directly using the Rust compiler (`rustc`) or use Cargo when working with a Rust project.

### 1. Using rustc

Navigate to the root directory of the repository.

**Compile a Rust file:**

```bash
rustc examples/unsafe/atomic_example.rs
```

This generates an executable named `unsafe` (or `unsafe.exe` on Windows) in the current directory.

**Run the executable:**

```bash
./atomic_example
```

### 2. Specify a Custom Executable Name

You can specify the executable name using the `-o` option.

```bash
rustc examples/unsafe/atomic_example.rs -o unsafe_example
```

Run it:

```bash
./unsafe_example
```

### 3. Compile and Run in One Command

You can compile and execute a Rust program in one step using:

```bash
rustc examples/unsafe/atomic_example.rs -o unsafe_example && ./unsafe_example
```

### 4. Using Cargo

If the repository is configured as a Cargo project, you can also use Cargo to manage and execute examples.

For example, if your project contains:

```text
rust-knowledge-base/
│
├── Cargo.toml
├── examples/
│   ├── unsafe.rs
│   ├── strings.rs
│   └── vectors.rs
│
└── ...
```

You can execute an example using:

```bash
cargo run --example unsafe
```

Other examples:

```bash
cargo run --example strings
cargo run --example vectors
```

**Note:** Cargo expects standalone examples to be located in the `examples/` directory and each example must have a valid Rust entry point when executed as a binary.

### 5. Recommended Approach

For this knowledge base:

- Use `rustc` for quickly compiling and running standalone examples.
- Use Cargo when examples require external dependencies or when you want project-level configuration.
- Keep each example focused on a particular concept.
- Use descriptive filenames so examples are easy to locate and revisit.

## Learning Philosophy

Understand first, implement second, document third, and revisit periodically.

**Language:** Rust

**Format:** Markdown and Rust code examples

**Compilation:** rustc and Cargo
