# Word Embeddings

## The Core Idea

Words are mapped to dense vectors in a continuous space. Words with similar meanings end up **close together**. The geometry of the space encodes semantic relationships.

Underlying principle: **distributional hypothesis** — words that appear in similar contexts have similar meanings.

```
"bank" in "river bank" vs "bank account" → same token, different context → problematic
"dog" and "puppy" appear near similar words → end up close in vector space
```

---

## GloVe (Global Vectors)

GloVe trains on a **co-occurrence matrix** X, where X[i][j] = how often word j appears near word i across the whole corpus.

**Training objective** (what GloVe minimizes):

```
Σ f(X_ij) * (w_i · w_j + b_i + b_j - log X_ij)²
```

- `f(X_ij)` = weighting function — caps influence of very frequent pairs
- `w_i · w_j` = dot product of two word vectors
- The goal: the dot product of two vectors should approximate the log of their co-occurrence count

**What this means in practice:**
- Frequent pairs (the/a) get downweighted so they don't dominate
- Rare pairs still contribute
- Result: vectors where **geometric relationships = semantic relationships**

**GloVe file format** (what `glove.rs` parses):
```
king  0.50451 0.68607 -0.59517 -0.022801 ...
man   0.418   0.24968 -0.41242  0.1217   ...
```
One word per line, then N floats. The 50d file has 400k words × 50 dimensions.

---

## Word2Vec vs GloVe

| | Word2Vec | GloVe |
|---|---|---|
| Training | Predict context (CBOW) or word (Skip-gram) | Factorize co-occurrence matrix |
| Scope | Local context window | Global corpus statistics |
| Speed | Faster to train | Slower but often better |
| Analogies | Strong | Strong |
| OOV words | No | No |

Both produce similar-quality vectors. GloVe is easier to inspect and reason about.

---

## Vector Arithmetic and Why It Works

The famous example: `king - man + woman ≈ queen`

This works because GloVe learns **linear substructures** in the space:

```
vector("king") - vector("man") ≈ "royalty offset"
vector("queen") - vector("woman") ≈ same "royalty offset"
```

So: `king - man + woman` lands near `queen`.

More examples that work:
```
Paris - France + Germany ≈ Berlin    (capital relationship)
walked - walk + run ≈ ran            (tense relationship)
bigger - big + cold ≈ colder         (comparative relationship)
```

**Why the linearity?** During training, the gradient updates push word vectors to satisfy: `w_a - w_b ≈ w_c - w_d` whenever a:b::c:d holds in the corpus. It's not guaranteed, but it emerges consistently enough to be useful.

**When it breaks down:**
- Polysemy: "bank" has one vector but two meanings — gets pulled toward the most frequent usage
- Rare words: trained on less data, noisier vectors
- Antonyms often appear in similar contexts (good/bad both appear with "very") → ends up *close* in space, which feels wrong
- Cultural bias in training data bleeds into vector relationships

---

## Embedding Dimensions

50d vs 100d vs 200d vs 300d tradeoffs:

| Dims | File Size | Quality | Speed |
|---|---|---|---|
| 50 | 170MB | Good for basic tasks | Fast |
| 100 | 350MB | Better | Moderate |
| 200 | 700MB | Strong | Slower |
| 300 | 1GB | Best GloVe quality | Slowest |

For a lookup tool like embmax, 50d is fine. For downstream ML tasks, 100-300d is standard.

---

## Properties of a Good Embedding Space

1. **Isotropy** — vectors spread evenly in all directions (degenerate embeddings cluster in a cone)
2. **Linear substructure** — analogies work via arithmetic
3. **Local coherence** — nearby words are semantically related
4. **Dimensional interpretability** — individual dimensions sometimes encode interpretable features (gender, formality), though not reliably

**Testing quality:**
- WordSim-353: correlation of cosine similarity with human similarity ratings
- Google analogy dataset: 19,544 analogy questions (semantic + syntactic)
- BATS: Bigger Analogy Test Set

---

## Beyond GloVe: Contextual Embeddings

GloVe gives every word **one vector regardless of context**. That's the limitation.

**ELMo** (2018): runs a BiLSTM over the sentence, the embedding depends on context.

**BERT** (2018): transformer-based, each token gets a vector based on its full sentence context.

```
"I went to the bank to fish" → "bank" vector pulled toward river
"I went to the bank to deposit" → "bank" vector pulled toward finance
```

**Sentence embeddings** (needed for document search):
- Average GloVe vectors across words (simple, surprisingly effective)
- Sentence-BERT: trains specifically for sentence-level similarity
- OpenAI `text-embedding-ada-002` / Cohere embed: API-based, very high quality

For embmax-style word arithmetic, static embeddings like GloVe are the right tool. For semantic search over documents, use sentence embeddings.

---

## Subword Embeddings (OOV fix)

GloVe and Word2Vec have no representation for unknown words. **FastText** fixes this:

- Each word is broken into character n-grams: `"apple"` → `<ap`, `app`, `ppl`, `ple`, `le>`, `<apple>`
- Word vector = sum of n-gram vectors
- Unknown words: computed from their character n-grams

```
"unhappiness" → sum of n-grams for "un", "hap", "happ", etc.
```

Especially valuable for morphologically rich languages (German, Finnish) and domains with lots of rare/technical words.
