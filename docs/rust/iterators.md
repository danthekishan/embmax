# Rust: Iterators and Functional Patterns

## The Iterator Trait

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

That's it. One method. Everything else (`map`, `filter`, `zip`, `sum`, `collect`) is provided as default methods built on top of `next`.

Iterators are **lazy** — no work happens until consumed. This matters:

```rust
// This does nothing yet — just builds a pipeline
let chain = vec.iter().map(|x| x * 2).filter(|x| x > 10);

// Work happens here — the full chain runs
let result: Vec<_> = chain.collect();
```

---

## Three Iterator Methods on Collections

```rust
let v = vec![1, 2, 3];

v.iter()        // &T — borrow each element (doesn't consume v)
v.iter_mut()    // &mut T — mutable borrow (can modify in place)
v.into_iter()   // T — move elements out (consumes v)
```

```rust
// iter() — v still usable after
for x in v.iter() { println!("{}", x); }
println!("{:?}", v); // still valid

// into_iter() — v consumed
for x in v.into_iter() { println!("{}", x); }
// println!("{:?}", v); // compile error
```

**For loop desugars to `into_iter()`:**
```rust
for x in v { ... }
// same as
for x in v.into_iter() { ... }
```

---

## The Patterns in embmax

### zip — pair two iterators
```rust
// vector.rs
pub fn add(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}
```

`zip` stops at the shorter iterator. For two vectors of same length, it pairs every element.

```rust
let a = [1.0, 2.0, 3.0];
let b = [4.0, 5.0, 6.0];
let c: Vec<f64> = a.iter().zip(b.iter()).map(|(x, y)| x + y).collect();
// [5.0, 7.0, 9.0]
```

### sum — aggregate
```rust
// cosine_similarity
let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
let mag_a: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
```

`sum::<f64>()` — the turbofish `::<f64>` annotation tells the compiler what type to sum into. Often inferred, sometimes needed when context is ambiguous.

### collect — materialize the iterator
```rust
// main.rs
let input = std::env::args().skip(1).collect::<Vec<_>>();
```

`collect()` is polymorphic — it can produce many types:
```rust
let v: Vec<String> = iter.collect();
let s: String = chars.collect();         // collect chars into String
let set: HashSet<i32> = iter.collect();
let map: HashMap<String, i32> = pairs.collect();
let result: Result<Vec<f64>, _> = strs.map(|s| s.parse()).collect();
```

The last one is critical — `collect::<Result<Vec<T>, E>>()` short-circuits on the first error:

```rust
// From glove.rs — parse all floats, fail on any parse error
let vector = parts
    .map(|x| x.parse::<f64>())
    .collect::<Result<Vec<_>, _>>()?;
```

If any `parse()` returns `Err`, `collect` returns that `Err` and `?` propagates it.

### filter — discard elements
```rust
// memory_store.rs
let exclude: HashSet<&String> = exclude.iter().collect();

self.list.iter()
    .filter(|(word, _)| !exclude.contains(word))
    .map(|(word, w_vector)| Match { ... })
    .collect()
```

Destructuring in the closure: `|(word, _)|` — the tuple's first element is bound, second ignored.

### skip — offset an iterator
```rust
// main.rs
let input = std::env::args().skip(1).collect::<Vec<_>>();
```

`std::env::args()` includes the binary name as arg 0. `skip(1)` drops it.

---

## Chaining and Composition

```rust
// Count non-empty words from a file line
let count = line
    .split_whitespace()
    .filter(|w| !w.is_empty())
    .count();

// Join with separator
let joined = words.iter().map(|w| w.as_str()).collect::<Vec<_>>().join(" ");
// or more directly
let joined: String = words.join(" ");
```

**`flat_map`** — map then flatten (one-to-many):
```rust
let sentences = vec!["hello world", "foo bar"];
let words: Vec<&str> = sentences.iter()
    .flat_map(|s| s.split_whitespace())
    .collect();
// ["hello", "world", "foo", "bar"]
```

**`enumerate`** — add index:
```rust
for (i, m) in matches.iter().enumerate() {
    println!("{}. {:<15} {:.4}", i + 1, m.word, m.similarity);
}
```

**`fold`** — generalized reduce (more powerful than `sum`):
```rust
// Manually compute dot product
let dot = a.iter().zip(b).fold(0.0f64, |acc, (x, y)| acc + x * y);
```

**`any` and `all`**:
```rust
let has_negative = v.iter().any(|x| *x < 0.0);
let all_finite = v.iter().all(|x| x.is_finite());
```

---

## Collecting into HashMap and HashSet

```rust
use std::collections::{HashMap, HashSet};

// HashSet from iterator
let exclude: HashSet<&String> = exclude.iter().collect();

// HashMap from key-value pairs
let word_index: HashMap<&str, usize> = words.iter()
    .enumerate()
    .map(|(i, w)| (w.as_str(), i))
    .collect();
```

**Why convert `&[String]` to `HashSet<&String>` before lookup?**

Vec lookup: O(n) — linear scan per word
HashSet lookup: O(1) — hash table

In `find_closest`, the exclusion check runs once per stored word (400k times). Without a set: 400k × exclude_len comparisons. With a set: 400k × O(1).

---

## `while let` — Loop That Consumes an Optional

```rust
// memory_store.rs
while let Some(term) = source.next() {
    // process term
}

// Equivalent to
loop {
    match source.next() {
        Some(term) => { /* process */ }
        None => break,
    }
}
```

This is idiomatic for custom iterators where you call `next()` directly (not `for` loop).

---

## Performance: Zero-Cost Abstractions

Rust's iterators compile down to the same code as manual loops. This is the "zero-cost abstraction" guarantee.

```rust
// These produce identical machine code:

// Iterator style
let sum: f64 = v.iter().map(|x| x * x).sum();

// Manual loop
let mut sum: f64 = 0.0;
for x in &v { sum += x * x; }
```

The compiler inlines the closures, eliminates the iterator state machine, and often auto-vectorizes the loop (SIMD instructions). You're not paying for the abstraction.

---

## Custom Iterator Implementation

If you needed to implement the `TermSource` trait as an `Iterator`:

```rust
// TermGen could also implement Iterator directly
impl Iterator for TermGen {
    type Item = Term;

    fn next(&mut self) -> Option<Term> {
        // same logic as the TermSource::next implementation
        let mut pending = Operation::Add;
        while self.pos < self.parts.len() {
            let token = &self.parts[self.pos];
            self.pos += 1;
            match token.as_str() {
                "+" => pending = Operation::Add,
                "-" => pending = Operation::Subtract,
                word => return Some(Term { word: word.to_string(), op: pending }),
            }
        }
        None
    }
}

// Then you get for-loop support and all adapters for free:
for term in TermGen::new("king - man + woman") {
    // ...
}
```

The `TermSource` trait in embmax is a custom interface, not `std::iter::Iterator`. Trade-off: less ergonomic (no `for` loop, no adapters), but avoids requiring `Iterator` as a supertrait.

---

## Useful Iterator Methods Quick Reference

| Method | What it does |
|---|---|
| `.map(f)` | Transform each element |
| `.filter(pred)` | Keep elements where pred is true |
| `.filter_map(f)` | Map + filter None results |
| `.flat_map(f)` | Map to iterators, flatten result |
| `.zip(other)` | Pair elements from two iterators |
| `.enumerate()` | Add index: `(i, elem)` |
| `.take(n)` | First n elements |
| `.skip(n)` | Skip first n elements |
| `.chain(other)` | Concatenate two iterators |
| `.peekable()` | Look ahead without consuming |
| `.sum()` | Sum all elements |
| `.product()` | Multiply all elements |
| `.min()` / `.max()` | Find extremes (returns `Option`) |
| `.count()` | Count elements |
| `.any(pred)` / `.all(pred)` | Short-circuit boolean check |
| `.find(pred)` | First matching element |
| `.position(pred)` | Index of first match |
| `.fold(init, f)` | Generalized reduce |
| `.collect::<T>()` | Materialize into a collection |
| `.for_each(f)` | Consume iterator with side effects |
| `.cloned()` | `&T` → `T` via `Clone` |
| `.copied()` | `&T` → `T` via `Copy` |
