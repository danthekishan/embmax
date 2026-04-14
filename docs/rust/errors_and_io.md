# Rust: Error Handling and File I/O

## Result and Option

```rust
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

- `Option<T>` — value may or may not exist
- `Result<T, E>` — operation may succeed or fail with error info

These are not exceptions. They're values. You handle them explicitly.

---

## The `?` Operator

The single most important ergonomic feature for I/O code.

```rust
// Without ?
fn load(path: &str) -> Result<Vec<f64>, std::io::Error> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return Err(e),
    };
    // ...
}

// With ?
fn load(path: &str) -> Result<Vec<f64>, std::io::Error> {
    let file = File::open(path)?;  // returns Err early if open fails
    // ...
}
```

`?` is equivalent to: "if Err, convert the error and return it; if Ok, unwrap the value and continue."

**`?` also converts error types** via `From`:
```rust
fn main() -> anyhow::Result<()> {
    let file = File::open("data.txt")?;  // std::io::Error → anyhow::Error
    let n: i32 = "42".parse()?;          // ParseIntError → anyhow::Error
    Ok(())
}
```

`anyhow::Error` implements `From<E>` for any `E: std::error::Error`, so `?` just works.

---

## anyhow: Error Handling for Applications

`anyhow` is for binaries and applications. You don't care about the exact error type — you care about propagating and displaying the error.

```rust
use anyhow::{anyhow, bail, Context, Result};

// Propagate with added context
let vector = store.get("king").context("word 'king' not in vocabulary")?;

// Create a new error
return Err(anyhow!("unknown word: {}", term.word));

// Like Err(anyhow!(...)) but shorter
bail!("expression was empty");

// Type alias: anyhow::Result<T> = Result<T, anyhow::Error>
fn main() -> anyhow::Result<()> { ... }
```

**`.context()` wraps the error with additional message — crucial for debugging:**
```rust
File::open(path).context(format!("failed to open embedding file: {}", path))?
```

Without context, you'd just see "No such file or directory". With context, "failed to open embedding file: data/glove.6B.50d.txt: No such file or directory".

---

## thiserror: Error Handling for Libraries

`anyhow` is for apps. `thiserror` is for libraries where callers need to match on specific error variants.

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("unknown word: {0}")]
    UnknownWord(String),

    #[error("empty expression")]
    EmptyExpression,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
```

`#[from]` generates a `From<io::Error>` impl so `?` converts automatically.

Callers can then:
```rust
match store.evaluate(&mut parser) {
    Err(StoreError::UnknownWord(w)) => println!("'{}' not in vocabulary", w),
    Err(StoreError::EmptyExpression) => println!("no words provided"),
    Err(e) => return Err(e.into()),
    Ok(v) => { ... }
}
```

**Guideline:**
- Building a binary → use `anyhow`
- Building a library → use `thiserror`
- Building both → `thiserror` for the lib, `anyhow` in the binary

---

## Option Methods: The Functional API

Instead of `match Some/None` every time:

```rust
let opt: Option<&str> = map.get("key");

opt.unwrap()               // panic if None
opt.unwrap_or("default")   // fallback value
opt.unwrap_or_else(|| compute_default())  // lazy fallback

opt.is_some()  // bool
opt.is_none()  // bool

opt.map(|s| s.len())        // transform if Some, None otherwise
opt.and_then(|s| other_opt) // flatMap / monadic bind
opt.filter(|s| s.len() > 3) // None if predicate fails
opt.or(Some("fallback"))    // use fallback if None
opt.ok_or("error message")  // Option<T> → Result<T, E>
```

```rust
// From parser.rs — idiomatic Option use
let word = match parts.next() {
    Some(word) => word.to_string(),
    None => continue,
};
```

---

## File I/O: BufReader Pattern

```rust
use std::{
    fs::File,
    io::{BufRead, BufReader},
};

// From glove.rs
pub fn load_glove(path: &str, store: &mut dyn Store) -> Result<()> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;   // line is Result<String, io::Error>
        // process line...
    }
    Ok(())
}
```

**Why `BufReader`?**

`File` implements `Read` — it reads raw bytes. Without buffering, every `read()` call hits the OS syscall, which is expensive.

`BufReader` wraps `File` and reads in chunks (default 8KB). Your `.lines()` iterator drains from the buffer, only making a syscall when the buffer is empty.

```
Without BufReader: 1 syscall per byte (or per read call)
With BufReader:    1 syscall per 8KB → ~100x fewer syscalls for large files
```

For a 170MB GloVe file with 400k lines: ~21,000 syscalls with BufReader vs millions without.

---

## BufWriter for Output

Same principle for writing:

```rust
use std::io::{BufWriter, Write};

let file = File::create("output.txt")?;
let mut writer = BufWriter::new(file);

for (word, vector) in &embeddings {
    writeln!(writer, "{} {}", word, vector.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" ")
    )?;
}
// BufWriter flushes on drop, or call writer.flush()?
```

---

## Parsing Lines: The Split Pattern

```rust
// From glove.rs
let mut parts = line.split_whitespace();

let word = match parts.next() {
    Some(word) => word.to_string(),
    None => continue,   // skip empty lines
};

let vector = parts
    .map(|x| x.parse::<f64>())
    .collect::<Result<Vec<_>, _>>()?;
```

**`split_whitespace()`** — splits on any whitespace (spaces, tabs, multiple spaces), ignores leading/trailing. More robust than `split(' ')`.

**`parts.next()` returns `Option<&str>`** — splits are lazy and give string slices into the original line. The `.to_string()` call allocates — necessary here because we're storing the word beyond the line's lifetime.

**The `collect::<Result<Vec<_>, _>>()`** pattern:
- `_` for inner type: inferred as `f64` from the `parse::<f64>()` call
- `_` for error type: inferred as `std::num::ParseFloatError`
- `?` at the end propagates via `From<ParseFloatError> for anyhow::Error`

---

## Reading Large Files Efficiently

For the 170MB GloVe file, memory is the constraint:

**Option 1: Load everything (what embmax does)**
```rust
// All 400k vectors in RAM: ~400k * 50 * 8 bytes = 160MB
let mut store = MemoryStore::new();
load_glove("data/glove.6B.50d.txt", &mut store)?;
```

**Option 2: Memory-mapped file**
```rust
use memmap2::MmapOptions;

let file = File::open(path)?;
let mmap = unsafe { MmapOptions::new().map(&file)? };
// mmap is &[u8] — OS handles paging, no upfront load
// parse on demand
```

Memory mapping is faster for random access patterns. For sequential reads (like loading all vectors), buffered I/O is similar.

**Option 3: Streaming / on-demand**
For very large embedding files (300d, 2M word vocabulary = ~5GB):
```rust
// Don't load all at query time — use a persistent index (FAISS, RocksDB, etc.)
```

---

## String vs &str: The Practical Guide

| Type | Owned? | Allocation | Use when |
|---|---|---|---|
| `String` | Yes | Heap | Storing, building, returning |
| `&str` | No | Borrow | Read-only, function args |
| `&'static str` | No | Binary data | String literals, constants |

```rust
let s: &str = "hello";           // string literal — lives in binary
let s: String = "hello".to_string();  // heap-allocated copy
let s: String = String::from("hello"); // same
let s: &str = &heap_string;      // borrow the String as &str
```

**Common conversion chain in parsing:**
```rust
let line: String = reader.lines().next().unwrap()?;  // owned
let parts: SplitWhitespace = line.split_whitespace(); // borrows from line
let word: &str = parts.next().unwrap();               // borrows from parts
let word: String = word.to_string();                  // own it for storage
```

You have to `.to_string()` or `.to_owned()` when you need to store past the source's lifetime.

---

## Error Propagation with `main`

```rust
fn main() -> anyhow::Result<()> {
    // ? works anywhere in main now
    let data = std::fs::read_to_string("file.txt")?;
    Ok(())
}
```

If `main` returns `Err`, Rust prints the error and exits with code 1:
```
Error: failed to open embedding file: data/glove.6B.50d.txt

Caused by:
    No such file or directory (os error 2)
```

The "Caused by" chain comes from `anyhow`'s `.context()` wrapping.

---

## Common Pitfall: Holding References Across Lines

```rust
// This doesn't compile
let parts = line.split_whitespace();
let word = parts.next(); // borrows `parts`, which borrows `line`
drop(line);              // can't drop line while parts/word reference it
```

Rust tracks this statically. The fix: clone what you need to store:

```rust
let word: String = line.split_whitespace().next().unwrap().to_string();
// Now `word` is independent of `line`
drop(line); // fine
```
