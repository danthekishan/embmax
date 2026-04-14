# Vector Similarity & Distance Metrics

## Cosine Similarity — The Right Metric for Embeddings

```rust
// From vector.rs
pub fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let mag_a: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mag_b: f64 = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    dot / (mag_a * mag_b)
}
```

Range: `[-1.0, 1.0]`
- `1.0` = same direction (identical meaning)
- `0.0` = orthogonal (unrelated)
- `-1.0` = opposite direction (rare in GloVe, since most values positive)

**Why cosine and not Euclidean distance?**

GloVe vectors are not normalized. A word like "the" that appears constantly will tend to have a **larger magnitude** than a rare word "ephemeral". Euclidean distance would penalize for this magnitude difference even if the direction (meaning) is similar.

Cosine similarity cancels out magnitude — it only cares about **direction in the vector space**.

```
‖king‖ = 2.3   (common word, large magnitude)
‖regal‖ = 0.8  (less common, smaller magnitude)

Euclidean: penalizes this difference
Cosine: ignores it, compares direction only
```

---

## Dot Product vs Cosine

```
dot(a, b) = a · b = Σ(a_i * b_i)
cosine(a, b) = dot(a, b) / (‖a‖ * ‖b‖)
```

**If vectors are unit-normalized** (‖v‖ = 1 for all v):
```
cosine(a, b) = dot(a, b)
```

This is a key optimization: **pre-normalize all vectors once at load time**, then use dot products at query time — avoids computing magnitudes on every comparison.

```rust
// Pre-normalize (not in embmax, but this is how production systems work)
fn normalize(v: &mut Vec<f64>) {
    let mag: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if mag > 0.0 {
        v.iter_mut().for_each(|x| *x /= mag);
    }
}
// Now: dot(a, b) == cosine(a, b)
```

---

## Distance Metrics Compared

| Metric | Formula | Range | Use case |
|---|---|---|---|
| Cosine similarity | `dot(a,b) / (‖a‖‖b‖)` | [-1, 1] | Embeddings (direction matters) |
| Euclidean distance | `√Σ(a_i - b_i)²` | [0, ∞) | Clustering, geometric |
| Manhattan distance | `Σ|a_i - b_i|` | [0, ∞) | Robust to outliers |
| Dot product | `Σ(a_i * b_i)` | (-∞, ∞) | Unit-normalized embeddings |
| Chebyshev | `max|a_i - b_i|` | [0, ∞) | Rarely used |

**When to use Euclidean over cosine:**
- K-means clustering on embeddings (works better with normalized + cosine, but K-means uses Euclidean internally)
- Physical/spatial data where magnitude matters
- After UMAP/t-SNE dimensionality reduction (those methods already capture non-linear structure)

---

## Normalization and Magnitude Effects

**Frequency bias problem:** In GloVe, frequent words have larger vector magnitudes. This can skew dot product rankings.

**Three approaches:**

1. **Cosine similarity** — divide by magnitude at query time (what embmax does)
2. **Pre-normalize** — normalize all vectors to unit length at load time, use dot product
3. **All-but-the-top (ABTT)** — subtract the mean vector and remove the top PCA components to reduce frequency bias

```rust
// ABTT step 1: subtract mean
let mean: Vec<f64> = (0..dim).map(|i| {
    list.iter().map(|(_, v)| v[i]).sum::<f64>() / list.len() as f64
}).collect();

// Step 2: subtract mean from each vector (centers the space)
for (_, v) in &mut list {
    for i in 0..dim {
        v[i] -= mean[i];
    }
}
```

---

## The "Hubness" Problem

In high-dimensional spaces, some vectors become **hubs** — they are the nearest neighbor of many other vectors even when not semantically related. This is a known pathology of high-dimensional nearest-neighbor search.

Hubs are typically high-frequency, "generic" words (the, of, is) that occupy a central position in the embedding space.

**Why it happens:** In high dimensions, distance distributions narrow — all points appear nearly equidistant from each other. A few "central" points end up slightly closer to many others.

**Fixes:**
- `exclude` list (what embmax does — exclude query words from results)
- Local centering: transform similarity to account for each word's average similarity to all others
- Cross-match similarity: `sim(a, b) - avg_sim(a, *) - avg_sim(*, b)`

---

## Cosine Similarity in the Embedding Space Is Not Symmetric

Mathematically, `cosine(a,b) = cosine(b,a)`. But nearest-neighbor retrieval is effectively asymmetric when you exclude query terms.

If you search for `king - man + woman`, you exclude {king, man, woman} from results. The result set is not the same as searching for `queen`.

This is expected and correct — you're asking "what word is nearest to this arithmetic point?" not "what words is queen nearest to?"

---

## Ranking: Why `partial_cmp` and `unwrap`

```rust
// From memory_store.rs
matches.sort_by(|a, b| b.similarity.partial_cmp(&a.similarity).unwrap());
```

`f64` implements `PartialOrd`, not `Ord`, because `NaN` has no ordering. `partial_cmp` returns `Option<Ordering>` — it's `None` if either value is `NaN`.

The `unwrap()` is safe here only because:
1. We checked `mag_a == 0.0 || mag_b == 0.0` and returned `0.0`
2. GloVe vectors are all finite floats
3. There is no path to `NaN` in the cosine computation given valid input

In production code: prefer `total_cmp()` (Rust 1.62+) which handles `NaN` by treating it as greater than all numbers, or filter NaNs before sorting.

```rust
// Safer alternative (Rust 1.62+)
matches.sort_by(|a, b| b.similarity.total_cmp(&a.similarity));
```
