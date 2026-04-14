use self::memory_store::MemoryStore;
use self::store::Store;
use parser::TermGen;

mod extra {
    pub mod glove;
}
mod memory_store;
mod parser;
mod store;
mod vector;

fn main() -> anyhow::Result<()> {
    let input = std::env::args().skip(1).collect::<Vec<_>>().join(" ");

    if input.is_empty() {
        eprintln!("usage: cargo run --king - man + woman");
        std::process::exit(1);
    }

    let mut store = MemoryStore::new();

    println!("loading embeddings...");
    extra::glove::load_glove("data/glove.6B.50d.txt", &mut store)?;

    let mut parser = TermGen::new(&input);
    let result = store.evaluate(&mut parser)?;

    let exclude = input
        .split_whitespace()
        .filter(|x| *x != "+" && *x != "-")
        .map(str::to_string)
        .collect::<Vec<_>>();

    let matches = store.find_closest(&result, &exclude, 5);

    println!("\nInput: {}\n", input);

    for (i, m) in matches.iter().enumerate() {
        println!("{}. {:<15} {:.4}", i + 1, m.word, m.similarity);
    }

    Ok(())
}
