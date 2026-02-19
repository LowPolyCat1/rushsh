use crate::Args;
use crate::functions::Hash;
use clap::Parser;

pub fn run() {
    let args = Args::parse();

    if let Some(input) = args.string {
        let hash = args.function.hash(input.as_bytes());
        println!("{}", hash);
    } else if let Some(path) = args.path {
        let hash = args.function.hash_file(&path);
        println!("{}", hash);
    } else {
        eprintln!("Error: Either --string or --path must be provided.");
        std::process::exit(1);
    }
}
