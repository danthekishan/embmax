use crate::store::QueryPart;
use std::collections::{HashMap, HashSet};

use anyhow::anyhow;

use crate::{
    store::{Match, Operation, QueryParser, Store},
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

    fn evaluate(&self, parser: &mut dyn QueryParser) -> anyhow::Result<Vec<f64>> {
        let mut result: Option<Vec<f64>> = None;

        while let Some(part) = parser.next() {
            match part {
                QueryPart::WordOpQuery(word_op) => {
                    let vec = self
                        .words
                        .get(&word_op.word)
                        .ok_or_else(|| anyhow!("unknown word: {}", word_op.word))?;

                    result = Some(match result {
                        None => vec.clone(),
                        Some(current) => match word_op.op {
                            Operation::Add => vector::add(&current, vec),
                            Operation::Subtract => vector::subtract(&current, vec),
                        },
                    });
                }

                // QueryPart::TextQuery(text) => {
                //     return Err(anyhow!(
                //         "Text queries are not supported by MemoryStore:evaluate yet: {}",
                //         text
                //     ));
                // }
            }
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
