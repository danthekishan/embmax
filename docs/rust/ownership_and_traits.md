# Rust: Ownership, Traits, and Abstraction

## Ownership in 30 Seconds

Every value has exactly one owner. When the owner goes out of scope, the value is dropped (freed). No GC.

```rust
let s = String::from("hello");  // s owns the string
let t = s;                       // ownership moves to t — s is now invalid
// println!("{}", s);            // compile error: s moved
```

**Stack vs heap:**
- Stack: `i32`, `f64`, `bool`, fixed-size arrays — copied freely
- Heap: `String`, `Vec<T>`, `Box<T>` — moved, not copied

Types that implement `Copy` are copied on assignment (no move):
```rust
let x: f64 = 3.14;
let y = x;  // copy — x still valid
```

---

## Borrowing: References Without Ownership

```rust
fn length(s: &String) -> usize {  // borrow, don't take ownership
    s.len()
}

let s = String::from("hello");
let n = length(&s);  // pass reference
println!("{} has length {}", s, n);  // s still valid
```

**Rules (enforced at compile time):**
1. Any number of immutable references (`&T`) at a time, OR
2. Exactly one mutable reference (`&mut T`) — no others
3. References must not outlive what they point to

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];       // immutable borrow
v.push(4);               // compile error: can't mutate while borrowed
println!("{}", first);
```

---

## Slices: References to Contiguous Sequences

```rust
// &[f64] is a slice — borrowed view of a Vec<f64> or array
pub fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 { ... }

let v: Vec<f64> = vec![0.1, 0.2, 0.3];
cosine_similarity(&v, &v);      // Vec<f64> coerces to &[f64]
cosine_similarity(&v[1..], &v); // slice of v from index 1
```

Slices don't own the data. They're a pointer + length. This is why the vector functions take `&[f64]` rather than `Vec<f64>` — works with any contiguous f64 data.

---

## Traits: The Abstraction Layer

Traits are interfaces. They define what a type *can do*, not what it *is*.

```rust
// From store.rs
pub trait Store {
    fn add(&mut self, word: String, vector: Vec<f64>);
    fn evaluate(&self, source: &mut dyn TermSource) -> anyhow::Result<Vec<f64>>;
    fn find_closest(&self, target: &[f64], exclude: &[String], limit: usize) -> Vec<Match>;
}
```

`MemoryStore` implements this trait. Tomorrow you could add `DiskStore`, `RedisStore`, etc. — all usable wherever `Store` is expected.

**Default methods** — traits can provide default implementations:
```rust
pub trait Store {
    fn add(&mut self, word: String, vector: Vec<f64>);

    // Default: add multiple words
    fn add_all(&mut self, words: Vec<(String, Vec<f64>)>) {
        for (word, vec) in words {
            self.add(word, vec);
        }
    }
}
```

**Trait bounds** — constrain generics to types that implement a trait:
```rust
fn load_into<S: Store>(path: &str, store: &mut S) -> Result<()> { ... }
// or equivalently:
fn load_into(path: &str, store: &mut impl Store) -> Result<()> { ... }
```

---

## `dyn Trait` vs `impl Trait` vs Generics

This is the most confusing part for Go developers. Go interfaces are always `dyn` (dynamic dispatch). Rust gives you a choice.

### Generics (monomorphization)
```rust
fn load_into<S: Store>(store: &mut S) { ... }
```
- Compiler generates a **separate copy** of the function for each concrete type
- Zero runtime overhead (static dispatch)
- Larger binary if many types
- Type must be known at compile time

### `impl Trait` (syntax sugar for generics)
```rust
fn load_into(store: &mut impl Store) { ... }
```
- Same as generics, just different syntax
- Can only be used in argument position (or return position with restrictions)
- Not usable for heterogeneous collections

### `dyn Trait` (dynamic dispatch)
```rust
pub fn evaluate(&self, source: &mut dyn TermSource) -> anyhow::Result<Vec<f64>>
```
- Stores a **vtable pointer** alongside the data pointer — fat pointer
- Dispatches method calls at runtime via vtable lookup
- Enables: store different types in the same `Vec`, pass trait objects across boundaries
- Small runtime cost (~1 indirect function call per method call)

**When to use `dyn`:**
- You need a collection of mixed types (`Vec<Box<dyn Store>>`)
- The concrete type is unknown at compile time (loaded from config, etc.)
- Recursive types (trait calls itself)
- Reducing compile times / binary size (fewer monomorphized copies)

**When to use generics:**
- Performance-critical hot paths
- The concrete type is always known at compile time
- You want the compiler to specialize and optimize

**In embmax:** `evaluate` takes `&mut dyn TermSource` — reasonable because the TermSource is called in a loop and the overhead is negligible vs the vector math.

---

## Trait Objects Need `Box` for Heap Allocation

You can't use `dyn Trait` on the stack directly because the size is unknown at compile time.

```rust
// Doesn't compile — size unknown
let store: dyn Store = MemoryStore::new();

// Works — Box<dyn Store> has known size (pointer + vtable ptr)
let store: Box<dyn Store> = Box::new(MemoryStore::new());

// For function args, use a reference to avoid allocation
fn use_store(store: &mut dyn Store) { ... }
```

---

## Trait Coherence and the Orphan Rule

You can implement a trait for a type **only if** you own the trait OR the type (or both). You cannot implement `Display` for `Vec<f64>` in your code — neither is yours.

**Newtype pattern** to work around this:
```rust
struct MyVec(Vec<f64>);

impl std::fmt::Display for MyVec {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
```

---

## Derive Macros: Free Trait Implementations

```rust
// From store.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation { Add, Subtract }

#[derive(Debug, Clone)]
pub struct Match { pub word: String, pub similarity: f64 }
```

- `Debug` — enables `{:?}` formatting
- `Clone` — enables `.clone()` (deep copy)
- `Copy` — enables implicit copy on assignment (only for stack-only types)
- `PartialEq` — enables `==` / `!=`
- `Eq` — total equality (every value compares equal to itself — `f64` doesn't qualify because `NaN != NaN`)

**Why `Match` doesn't derive `Copy`:** It contains `String`, which is heap-allocated and can't be `Copy`.

---

## Lifetimes (When You Need Them)

Lifetimes appear when the compiler can't infer how long a reference lives. Most of the time, **lifetime elision rules** handle it automatically.

When you need explicit lifetimes:
```rust
// Return reference tied to input lifetime
fn first_word(s: &str) -> &str {
    // elision works here — return lives as long as input
    s.split_whitespace().next().unwrap_or("")
}

// Multiple inputs — must specify which input the output borrows from
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
```

**Lifetime in structs** (when a struct holds a reference):
```rust
struct WordRef<'a> {
    word: &'a str,  // borrows from somewhere — must outlive the struct
}
```

For embmax: no explicit lifetimes needed because owned data (`String`, `Vec`) is used everywhere. That's the pragmatic choice — owned data is simpler, cloning is fast for small vectors.

---

## Clone vs Copy vs Move: Quick Reference

| Type | Assignment behavior | Examples |
|---|---|---|
| `Copy` types | Bitwise copy, original valid | `i32`, `f64`, `bool`, `char`, `(i32, f64)` |
| `Clone` types | Explicit `.clone()` required for copy | `String`, `Vec<T>`, `HashMap` |
| Non-clone types | Move — original invalid | `File`, `Mutex<T>`, custom types |

```rust
let x: f64 = 1.0;
let y = x;        // copy — x still valid

let s = String::from("hi");
let t = s.clone(); // explicit clone — s still valid
let u = s;         // move — s now invalid
```

In `memory_store.rs`: `store.add(word.clone(), vector.clone())` — explicit clones because both `String` and `Vec<f64>` need to be stored separately (once in the HashMap, once in the Vec).
