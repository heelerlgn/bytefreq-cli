//! bfreq: byte frequency table and Shannon entropy for a single file.

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: bfreq <file> [--top N]");
        std::process::exit(2);
    }
    println!("counting bytes in {}", args[0]);
}
