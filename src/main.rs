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
    let mut exit_code = 0i32;

    match command.as_str() {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            // writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            let mut lexing_result = String::new();
            let mut lexing_error = String::new();
            if !file_contents.is_empty() {
                for (line_no, line_content) in file_contents.lines().enumerate() {
                    for c in line_content.chars() {
                        match c {
                            '(' => lexing_result += "LEFT_PAREN ( null\n",
                            ')' => lexing_result += "RIGHT_PAREN ) null\n",
                            '{' => lexing_result += "LEFT_BRACE { null\n",
                            '}' => lexing_result += "RIGHT_BRACE } null\n",
                            ',' => lexing_result += "COMMA , null\n",
                            '.' => lexing_result += "DOT . null\n",
                            '-' => lexing_result += "MINUS - null\n",
                            '+' => lexing_result += "PLUS + null\n",
                            ';' => lexing_result += "SEMICOLON ; null\n",
                            '/' => lexing_result += "SLASH / null\n",
                            '*' => lexing_result += "STAR * null\n",
                            unexp_char => {
                                lexing_error += &format!(
                                    "[Line {} Error: Unexpected character: {}]",
                                    line_no, unexp_char,
                                );
                                exit_code = 65;
                            }
                        }
                    }
                }
            }
            lexing_result += "EOF  null";
            let handle = std::thread::spawn(move || {
                eprintln!("{lexing_error}");
            });
            handle.join().unwrap();
            println!("{lexing_result}");
        }
        _ => {
            writeln!(io::stderr(), "Unknown command: {}", command).unwrap();
            return;
        }
    }

    std::process::exit(exit_code)
}
