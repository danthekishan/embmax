use crate::store::{Operation, QueryParser, QueryPart, WordOp};

pub struct WordOpGen {
    parts: Vec<String>,
    pos: usize,
    pending: Operation,
}

impl WordOpGen {
    pub fn new(input: &str) -> Self {
        Self {
            parts: input.split_whitespace().map(str::to_string).collect(),
            pos: 0,
            pending: Operation::Add,
        }
    }
}

impl QueryParser for WordOpGen {
    fn next(&mut self) -> Option<QueryPart> {
        while self.pos < self.parts.len() {
            let token = &self.parts[self.pos];
            self.pos += 1;

            match token.as_str() {
                "+" => self.pending = Operation::Add,
                "-" => self.pending = Operation::Subtract,
                _ => {
                    return Some(QueryPart::WordOpQuery(WordOp {
                        word: token.clone(),
                        op: self.pending,
                    }));
                }
            }
        }
        None
    }
}
