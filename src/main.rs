use std::env;
use std::fs;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        writeln!(io::stderr(), "Usage: {} tokenize <filename>", args[0]).unwrap();
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            let mut lexing_result = String::new();
            if !file_contents.is_empty() {
                for (line_no, line_content) in file_contents.lines().enumerate() {
                    for c in line_content.chars() {
                        match c {
                            '(' => lexing_result += "LEFT_PAREN ( null",
                            ')' => lexing_result += "RIGHT_PAREN ) null",
                            '{' => lexing_result += "LEFT_BRACE {{ null",
                            '}' => lexing_result += "RIGHT_BRACE }} null",
                            ',' => lexing_result += "COMMA , null",
                            '.' => lexing_result += "DOT . null",
                            '-' => lexing_result += "MINUS - null",
                            '+' => lexing_result += "PLUS + null",
                            ';' => lexing_result += "SEMICOLON ; null",
                            '/' => lexing_result += "SLASH / null",
                            '*' => lexing_result += "STAR * null",
                            unexp_char => println!(
                                "[Line {line_no} Error: Unexpected character: {unexp_char}]"
                            ),
                        }
                    }
                }
            }
            lexing_result += "EOF  null";
            println!("{lexing_result}");
        }
        _ => {
            writeln!(io::stderr(), "Unknown command: {}", command).unwrap();
            return;
        }
    }
}
