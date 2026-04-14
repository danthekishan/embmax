use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::Result;

use crate::store::Store;

pub fn load_glove(path: &str, store: &mut dyn Store) -> Result<()> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        let mut parts = line.split_whitespace();

        let word = match parts.next() {
            Some(word) => word.to_string(),
            None => continue,
        };

        let vector = parts
            .map(|x| x.parse::<f64>())
            .collect::<Result<Vec<_>, _>>()?;

        store.add(word, vector);
    }

    Ok(())
}
