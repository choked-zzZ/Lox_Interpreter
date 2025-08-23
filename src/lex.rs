use std::io::{self, Write};

#[derive(PartialEq, Eq)]
enum Token {
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,
    Assign,
    Equal,
    Negation,
    Inequal,
    Unexpected(char),
}

impl From<char> for Token {
    fn from(value: char) -> Self {
        match value {
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            ',' => Token::Comma,
            '.' => Token::Dot,
            '-' => Token::Minus,
            '+' => Token::Plus,
            ';' => Token::Semicolon,
            '/' => Token::Slash,
            '*' => Token::Star,
            '=' => Token::Assign,
            '!' => Token::Negation,
            unexp_char => Token::Unexpected(unexp_char),
        }
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match &self {
                Token::LParen => "LEFT_PAREN ( null",
                Token::RParen => "RIGHT_PAREN ) null",
                Token::LBrace => "LEFT_BRACE { null",
                Token::RBrace => "RIGHT_BRACE } null",
                Token::Comma => "COMMA , null",
                Token::Dot => "DOT . null",
                Token::Minus => "MINUS - null",
                Token::Plus => "PLUS + null",
                Token::Semicolon => "SEMICOLON ; null",
                Token::Slash => "SLASH / null",
                Token::Star => "STAR * null",
                Token::Assign => "EQUAL = null",
                Token::Equal => "EQUAL_EQUAL == null",
                Token::Negation => "BANG ! null",
                Token::Inequal => "BANG_EQUAL != null",
                Token::Unexpected(_) => "",
            }
        )
    }
}

impl Token {
    fn combine(&self, ahead: &Self) -> Result<Token, String> {
        match *ahead {
            Token::Assign => Ok(Token::Equal),
            Token::Negation => Ok(Token::Inequal),
            _ => Err(format!("Can not combine the token {} and {}", self, ahead)),
        }
    }

    fn can_lead(&self) -> bool {
        matches!(*self, Token::Assign | Token::Negation)
    }
}

#[derive(PartialEq, Eq)]
enum Status {
    Await(Token),
    Normal,
}

pub fn tokenizer(file_contents: &str) -> i32 {
    let mut lexing_result = String::new();
    // let mut lexing_error = String::new();
    let mut exit_code = 0i32;
    let mut status = Status::Normal;
    if !file_contents.is_empty() {
        for (line_no, line_content) in file_contents.lines().enumerate() {
            for token in line_content.chars().map(Token::from) {
                match token {
                    Token::Unexpected(unexp_char) => {
                        // lexing_error +=
                        eprintln!(
                            "[line {}] Error: Unexpected character: {}",
                            line_no + 1,
                            unexp_char
                        );
                        io::stderr().flush().unwrap();
                        exit_code = 65;
                    }
                    rest => {
                        if let Status::Await(ahead) = &status {
                            if rest == Token::Assign {
                                lexing_result += &format!("{}\n", rest.combine(ahead).unwrap());
                                status = Status::Normal;
                                continue;
                            } else {
                                lexing_result += &format!("{}\n", ahead);
                                status = if rest.can_lead() {
                                    Status::Await(rest)
                                } else {
                                    lexing_result += &format!("{}\n", rest);
                                    Status::Normal
                                }
                            }
                        } else {
                            status = if rest.can_lead() {
                                Status::Await(rest)
                            } else {
                                lexing_result += &format!("{}\n", rest);
                                Status::Normal
                            }
                        }
                    }
                }
            }
        }
    }

    if let Status::Await(ahead) = status {
        lexing_result += &format!("{ahead}\n");
    }

    // if !file_contents.is_empty() {
    //     for (line_no, line_content) in file_contents.lines().enumerate() {
    //         for c in line_content.chars() {
    //             match c {
    //                 '(' => lexing_result += "LEFT_PAREN ( null\n",
    //                 ')' => lexing_result += "RIGHT_PAREN ) null\n",
    //                 '{' => lexing_result += "LEFT_BRACE { null\n",
    //                 '}' => lexing_result += "RIGHT_BRACE } null\n",
    //                 ',' => lexing_result += "COMMA , null\n",
    //                 '.' => lexing_result += "DOT . null\n",
    //                 '-' => lexing_result += "MINUS - null\n",
    //                 '+' => lexing_result += "PLUS + null\n",
    //                 ';' => lexing_result += "SEMICOLON ; null\n",
    //                 '/' => lexing_result += "SLASH / null\n",
    //                 '*' => lexing_result += "STAR * null\n",
    //                 unexp_char => {
    //                     lexing_error += &format!(
    //                         "[line {}] Error: Unexpected character: {}\n",
    //                         line_no + 1,
    //                         unexp_char,
    //                     );
    //                     exit_code = 65;
    //                 }
    //             }
    //         }
    //     }
    // }
    lexing_result += "EOF  null";
    // eprintln!("{lexing_error}");
    // io::stderr().flush().unwrap();
    println!("{lexing_result}");

    exit_code
}
