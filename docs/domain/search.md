# Nearest Neighbor Search

## What embmax Does: Brute Force

```rust
// memory_store.rs — O(n * d) every query
let mut matches: Vec<Match> = self.list.iter()
    .filter(|(word, _)| !exclude.contains(word))
    .map(|(word, w_vector)| Match {
        word: word.clone(),
        similarity: vector::cosine_similarity(target, w_vector),
    })
    .collect();
```

For GloVe 6B 50d: 400,000 words × 50 dims = **20 million multiplications per query**.

That's fast enough for a CLI tool — takes ~100ms. But for a server handling 100 QPS, you need approximate methods.

---

## Brute Force Complexity

| Dataset | Dims | Time per query (approx) |
|---|---|---|
| GloVe 50d (400k words) | 50 | ~50ms |
| GloVe 300d (400k words) | 300 | ~300ms |
| 10M vectors, 768d | 768 | ~30s |

**Exact search doesn't scale.** The curse of dimensionality hits hard: in 768d, every vector is "about the same distance" from the query, making pruning strategies useless.

---

## Approximate Nearest Neighbor (ANN)

Trade a small accuracy loss for massive speedups. The core idea: you don't need the *exact* nearest neighbor — the 2nd or 3rd closest is often just as semantically valid.

### HNSW (Hierarchical Navigable Small Worlds)

The current state of the art. Think of it like a skip list meets a proximity graph.

**Structure:**
- Multiple layers of graphs
- Top layer: sparse, few nodes — for coarse navigation
- Bottom layer: dense, all nodes — for fine-grained search
- Each node connects to its M nearest neighbors in its layer

**Search:** Start at the top, greedily navigate toward the query, descend layers.

**Properties:**
- O(log n) query time
- Memory: O(n * M) — each node stores M connections per layer
- Excellent recall (typically 95-99% at reasonable ef values)

```rust
// Using the hnsw_rs crate
use hnsw_rs::prelude::*;

let hnsw: Hnsw<f32, DistCosine> = Hnsw::new(
    16,    // M: connections per node
    400_000, // max_nb_elements
    16,    // ef_construction: search width during build
    200,   // ef: search width during query
    DistCosine {}
);

for (word, vector) in &store {
    hnsw.insert((&vector[..], id));
}

let results = hnsw.search(&query, 5, 50); // k=5, ef=50
```

**Tuning:**
- Higher `M` → better recall, more memory
- Higher `ef_construction` → better graph quality, slower build
- Higher `ef` (search) → better recall, slower query

### Annoy (Approximate Nearest Neighbors Oh Yeah — Spotify)

Tree-based approach. Builds a forest of random projection trees.

**Structure:**
- Each tree: pick two random points, split the space at their midpoint, recurse
- Forest of many trees provides coverage

**Properties:**
- Build time: O(n log n)
- Query: O(k * log n) where k = number of trees searched
- Read-only after build (can't add vectors incrementally)
- Memory-mapped files: the index can be larger than RAM

**When to use Annoy over HNSW:**
- Read-only dataset
- Need to memory-map (very large index, limited RAM)
- Simpler deployment (no graph construction needed)

### FAISS (Facebook AI Similarity Search)

Most powerful, most complex. Used for billion-scale search.

**Key concepts:**

**IVF (Inverted File Index):**
- K-means cluster all vectors into `nlist` centroids
- At query time: search only the `nprobe` closest clusters
- Speed: O(nprobe * cluster_size * d) instead of O(n * d)
- nprobe = 1 is fastest, nprobe = nlist is exact

**PQ (Product Quantization):**
- Compress vectors from 4 bytes/dim to 1 byte/subvector
- 768d vector → 96 bytes (vs 3072 bytes for float32)
- Loss of precision, but enables 10-100x memory reduction

**Combined: IVF-PQ** — the classic production setup:
```
index = faiss.IndexIVFPQ(
    quantizer,   # flat L2 for coarse clusters
    d=768,       # dimension
    nlist=1000,  # number of clusters
    m=64,        # subvectors for PQ
    nbits=8      # bits per subvector code
)
```

**Flat (exact) indexes:**
- `IndexFlatL2` — exact Euclidean, brute force
- `IndexFlatIP` — exact inner product (use with normalized vectors = cosine)

---

## When to Use What

| Scenario | Solution |
|---|---|
| < 100k vectors, any latency | Brute force (embmax approach) |
| < 10M vectors, low latency needed | HNSW (hnsw_rs in Rust) |
| Large static dataset, memory constraints | Annoy |
| 10M+ vectors, production scale | FAISS IVF-PQ |
| Managed, don't want to build | Pinecone, Weaviate, Qdrant, pgvector |

---

## Vector Databases vs Libraries

**Libraries (FAISS, HNSW, Annoy):**
- Embed in your app
- You manage the metadata, IDs, updates
- No network overhead
- Best for: high-throughput in-process search

**Databases (Qdrant, Weaviate, Pinecone, pgvector):**
- Separate service
- Handle metadata, filtering, updates, persistence
- Support payload filtering: "find nearest neighbors WHERE category='science'"
- Best for: production apps that need vector + structured query combined

**pgvector** (PostgreSQL extension) — easiest way to add vector search to an existing Postgres app:
```sql
CREATE TABLE words (id serial, word text, vector vector(50));
CREATE INDEX ON words USING ivfflat (vector vector_cosine_ops) WITH (lists = 100);
SELECT word FROM words ORDER BY vector <=> '[0.1, 0.2, ...]' LIMIT 5;
```

---

## The Recall-Speed Tradeoff

Always measure both:

```
Recall@k = |true_top_k ∩ returned_top_k| / k
```

A good ANN system at `ef=50` might have:
- Recall@1: 98%
- Recall@10: 99%
- Latency: 2ms (vs 300ms brute force)

Brute force:
- Recall@k: 100% (exact)
- Latency: 300ms

For word embeddings: if the 2nd nearest neighbor is queen instead of the exact 1st, nobody cares. Tune for speed.

---

## Pre-Normalization as a Free Optimization

If you're doing cosine similarity and your dataset is static (like GloVe), normalize once at load time:

```rust
pub fn load_glove_normalized(path: &str, store: &mut dyn Store) -> Result<()> {
    // ... read line ...
    let mut vector: Vec<f64> = parts.map(|x| x.parse()).collect::<Result<_, _>>()?;

    // Normalize to unit length
    let mag: f64 = vector.iter().map(|x| x * x).sum::<f64>().sqrt();
    if mag > 0.0 {
        vector.iter_mut().for_each(|x| *x /= mag);
    }

    store.add(word, vector);
    Ok(())
}
```

Now `find_closest` uses dot product instead of cosine — same result, fewer flops per comparison:

```rust
// Instead of cosine_similarity, just:
let sim: f64 = target.iter().zip(w_vector).map(|(x, y)| x * y).sum();
```

At 400k vectors × 50d, this shaves meaningful time from hot queries.
