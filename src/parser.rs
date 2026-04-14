use crate::store::{Operation, Term, TermSource};

pub struct TermGen {
    parts: Vec<String>,
    pos: usize,
}

impl TermGen {
    pub fn new(input: &str) -> Self {
        Self {
            parts: input.split_whitespace().map(str::to_string).collect(),
            pos: 0,
        }
    }
}

impl TermSource for TermGen {
    fn next(&mut self) -> Option<Term> {
        let mut pending = Operation::Add;

        while self.pos < self.parts.len() {
            let token = &self.parts[self.pos];
            self.pos += 1;

            match token.as_str() {
                "+" => pending = Operation::Add,
                "-" => pending = Operation::Subtract,
                word => {
                    return Some(Term {
                        word: word.to_string(),
                        op: pending,
                    });
                }
            }
        }

        None
    }
}
