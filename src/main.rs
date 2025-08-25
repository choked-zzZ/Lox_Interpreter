use std::env;
use std::fs;

pub mod eval;
pub mod lex;
pub mod parse;
use eval::*;
use lex::*;
use parse::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    let exit_code = match command.as_str() {
        "tokenize" => {
            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });

            lexical_analyze(&file_contents)
        }
        "parse" => {
            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });

            token_parse(&file_contents)
        }
        "evaluate" => {
            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });

            ast_evaluate(&file_contents)
        }
        _ => {
            eprintln!("Unknown command: {}", command);
            0
        }
    };

    std::process::exit(exit_code)
}
