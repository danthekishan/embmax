use std::collections::{HashMap, HashSet};

use anyhow::anyhow;

use crate::{
    store::{Match, Operation, Store, TermSource},
    vector,
};

pub struct MemoryStore {
    words: HashMap<String, Vec<f64>>,
    list: Vec<(String, Vec<f64>)>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            words: HashMap::new(),
            list: Vec::new(),
        }
    }
}

impl Store for MemoryStore {
    fn add(&mut self, word: String, vector: Vec<f64>) {
        self.words.insert(word.clone(), vector.clone());
        self.list.push((word, vector))
    }

    fn evaluate(&self, source: &mut dyn TermSource) -> anyhow::Result<Vec<f64>> {
        let mut result: Option<Vec<f64>> = None;

        while let Some(term) = source.next() {
            let vec = self
                .words
                .get(&term.word)
                .ok_or_else(|| anyhow!("unknown word: {}", term.word))?;

            result = Some(match result {
                None => vec.clone(),
                Some(current) => match term.op {
                    Operation::Add => vector::add(&current, vec),
                    Operation::Subtract => vector::subtract(&current, vec),
                },
            });
        }

        result.ok_or_else(|| anyhow!("empty expression"))
    }

    fn find_closest(&self, target: &[f64], exclude: &[String], limit: usize) -> Vec<Match> {
        let exclude: HashSet<&String> = exclude.iter().collect();

        let mut matches: Vec<Match> = self
            .list
            .iter()
            .filter(|(word, _)| !exclude.contains(word))
            .map(|(word, w_vector)| Match {
                word: word.clone(),
                similarity: vector::cosine_similarity(target, w_vector),
            })
            .collect();

        matches.sort_by(|a, b| b.similarity.partial_cmp(&a.similarity).unwrap());

        matches.truncate(limit);
        matches
    }
}
