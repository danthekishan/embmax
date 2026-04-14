#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
}

#[derive(Debug, Clone)]
pub struct WordOp {
    pub word: String,
    pub op: Operation,
}

#[derive(Debug, Clone)]
pub enum QueryPart {
    WordOpQuery(WordOp),
    // TextQuery(String),
}

#[derive(Debug, Clone)]
pub struct Match {
    pub word: String,
    pub similarity: f64,
}

pub trait QueryParser {
    fn next(&mut self) -> Option<QueryPart>;
}

pub trait Store {
    fn add(&mut self, word: String, vector: Vec<f64>);
    fn evaluate(&self, parser: &mut dyn QueryParser) -> anyhow::Result<Vec<f64>>;
    fn find_closest(&self, target: &[f64], exclude: &[String], limit: usize) -> Vec<Match>;
}
