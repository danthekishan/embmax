# embmax Cheatsheet

Reference docs for the embedding word-arithmetic tool.
Think of it as a recipe book — domain-specific deep dives plus the foundational steps you need to not miss anything.

---

## Domain: Embeddings & Vector Search

| File | What's in it |
|---|---|
| [embeddings.md](domain/embeddings.md) | Word vectors, GloVe training, vector arithmetic (king-man+woman), polysemy, FastText, contextual embeddings |
| [similarity.md](domain/similarity.md) | Cosine vs dot product vs Euclidean, normalization trick, hubness problem, ranking with `partial_cmp` |
| [search.md](domain/search.md) | Brute force vs ANN (HNSW, Annoy, FAISS), vector databases, recall-speed tradeoffs, pre-normalization optimization |

## Rust

| File | What's in it |
|---|---|
| [ownership_and_traits.md](rust/ownership_and_traits.md) | Ownership, borrowing, slices, traits, `dyn` vs `impl` vs generics, derive macros, lifetimes |
| [iterators.md](rust/iterators.md) | `iter/iter_mut/into_iter`, `zip/map/filter/collect`, custom iterators, `while let`, zero-cost abstractions |
| [errors_and_io.md](rust/errors_and_io.md) | `Result`/`Option`, `?` operator, `anyhow` vs `thiserror`, `BufReader`, parsing patterns, `String` vs `&str` |

---

## Quick Map to the Codebase

| File | Responsibility |
|---|---|
| `main.rs` | Wire everything together — read CLI args, load embeddings, parse expression, evaluate, print top matches |
| `store.rs` | Shared types (`Term`, `Match`, `Operation`) and traits (`Store`, `TermSource`) — the contract between modules |
| `memory_store.rs` | `MemoryStore` — concrete `Store` backed by a `HashMap` (word lookup) + `Vec` (iteration for search) |
| `parser.rs` | `TermGen` — tokenizes an expression string into a stream of `Term`s with their operations |
| `vector.rs` | Pure math: element-wise `add`, `subtract`, `cosine_similarity` |
| `extra/glove.rs` | `load_glove` — reads the GloVe text file line-by-line into any `Store` |

## Key Concepts at a Glance

```
GloVe file: word + N floats per line → load into HashMap<String, Vec<f64>>
Expression: "king - man + woman" → Vec<Term{word, op}>
Evaluate:   fold over terms, apply add/subtract per operation → result Vec<f64>
Search:     cosine_similarity(result, each_stored_vector) → sort → top K
```

## Expression → Terms (Concrete Example)

Input: `"king - man + woman"`

```
Tokens:  ["king", "-", "man", "+", "woman"]

Term { word: "king",  op: Add      }   ← first term always Add
Term { word: "man",   op: Subtract }   ← "-" token sets pending op
Term { word: "woman", op: Add      }   ← "+" token resets to Add
```

The parser carries a `pending` operation that defaults to `Add`. Operator tokens (`+`/`-`) update it; word tokens emit a `Term` and reset.

---

## Future Directions

| Idea | Notes |
|---|---|
| REPL mode | `> king - man + woman` loop instead of single CLI call |
| Parallel search | `rayon` par_iter over the vocabulary — easy win for 300d / large vocab |
| Better storage layout | Separate `HashMap<String, usize>` + `Vec<Vec<f64>>` avoids duplicate strings |
| Normalize at load time | Pre-normalize vectors once → use dot product instead of cosine at query time (see [search.md](domain/search.md)) |
| Multiple formats | Word2Vec binary format, FastText `.bin`, sentence-transformers `.npy` |
| ANN index | Swap `MemoryStore` for an HNSW-backed store — same `Store` trait, no change in `main.rs` |
| Analogy syntax | `Japan : sushi :: Germany : ?` → sugar for `sushi - Japan + Germany` |
| Contextual embeddings | Swap GloVe for BERT/sentence-transformers for polysemy-aware search |
