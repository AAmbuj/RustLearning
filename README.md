# RustLearning
Start Leaning rust basic to advance using Bazel build 

## Systems Programming Rust Syllabus (for C/C++ Developers)

### Part I: Foundations & The Ownership Model (Beginner)
- **Chapter 1:** Bindings, Primitive Types, Memory Representation & Expression Semantics (`//:chapter1_primitives`)
- **Chapter 2:** Ownership, RAII & Destructive Move Semantics
- **Chapter 3:** Borrowing, References & "Aliasing XOR Mutability"
- **Chapter 4:** Slices, Strings, Fat Pointers & Memory Layout

### Part II: Type System, Pattern Matching & Error Handling (Intermediate)
- **Chapter 5:** Structs, Tuples & Sum Types (`enum`) + Niche Optimization
- **Chapter 6:** Exhaustive Pattern Matching & Control Flow
- **Chapter 7:** Deterministic, Zero-Cost Error Handling (`Option<T>`, `Result<T, E>`, `?`)
- **Chapter 8:** Generics, Traits & Dispatch Models (Monomorphization vs. `dyn Trait` Fat Pointers)

### Part III: Lifetimes, Smart Pointers & Zero-Cost Abstractions (Upper-Intermediate)
- **Chapter 9:** Lifetimes & The Borrow Checker in Depth (`'a`, Variance, `'static`)
- **Chapter 10:** Closures (`Fn`, `FnMut`, `FnOnce`) & Zero-Cost Iterators
- **Chapter 11:** Smart Pointers & Interior Mutability (`Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `Cow`)

### Part IV: Concurrency, Async, Macros & `unsafe` Systems Programming (Advanced)
- **Chapter 12:** Fearless Concurrency, `Send`/`Sync`, `Mutex<T>` & Atomics
- **Chapter 13:** Asynchronous Rust, State Machines & `Pin<P>`
- **Chapter 14:** Metaprogramming: Hygienic Macros (`macro_rules!`), Proc Macros & `const fn`
- **Chapter 15:** `unsafe` Rust, Raw Pointers, `MaybeUninit<T>`, FFI & `#[no_std]`

## Building & Running with Bazel

```bash
# Build all targets
bazel build //...

# Run Chapter 1 binary
bazel run //:chapter1_primitives

# Run Chapter 1 unit tests (including Mini-Challenge verification)
bazel test //:chapter1_primitives_test --test_output=all
```

