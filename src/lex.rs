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
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    Comment,
    Tab,
    Whitespace,
    Newline,
    Quote,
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
            '>' => Token::GreaterThan,
            '<' => Token::LessThan,
            '\t' => Token::Tab,
            ' ' => Token::Whitespace,
            '\n' | '\r' => Token::Newline,
            '\"' => Token::Quote,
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
                Token::LessThan => "LESS < null",
                Token::GreaterThan => "GREATER > null",
                Token::LessThanOrEqual => "LESS_EQUAL <= null",
                Token::GreaterThanOrEqual => "GREATER_EQUAL >= null",
                Token::Comment
                | Token::Unexpected(_)
                | Token::Tab
                | Token::Whitespace
                | Token::Newline
                | Token::Quote => "",
            }
        )
    }
}

impl Token {
    fn combine(&self, ahead: &Self) -> Result<Token, String> {
        match (self, ahead) {
            (Token::Assign, Token::Assign) => Ok(Token::Equal),
            (Token::Assign, Token::Negation) => Ok(Token::Inequal),
            (Token::Assign, Token::GreaterThan) => Ok(Token::GreaterThanOrEqual),
            (Token::Assign, Token::LessThan) => Ok(Token::LessThanOrEqual),
            (Token::Slash, Token::Slash) => Ok(Token::Comment),
            _ => Err(format!("Can not combine the token {} and {}", self, ahead)),
        }
    }

    fn can_lead(&self) -> bool {
        matches!(
            *self,
            Token::Assign | Token::Negation | Token::LessThan | Token::GreaterThan | Token::Slash
        )
    }
}

#[derive(PartialEq, Eq)]
enum Status {
    Await(Token),
    StringLiteral(usize, String),
    Normal,
}

pub fn tokenizer(file_contents: &str) -> i32 {
    let mut lexing_result = String::new();
    // let mut lexing_error = String::new();
    let mut exit_code = 0i32;
    let mut status = Status::Normal;
    if !file_contents.is_empty() {
        for (line_no, line_content) in file_contents.lines().enumerate() {
            for chr in line_content.chars() {
                match &mut status {
                    Status::StringLiteral(_, s) => {
                        if chr != '\"' {
                            s.push(chr);
                        } else {
                            lexing_result += &format!("STRING \"{}\" {}\n", s, s);
                            status = Status::Normal;
                        }
                    }
                    _ => match Token::from(chr) {
                        Token::Unexpected(unexp_char) => {
                            if let Status::Await(ahead) = &status {
                                lexing_result += &format!("{}\n", ahead);
                                status = Status::Normal;
                            }
                            eprintln!(
                                "[line {}] Error: Unexpected character: {}",
                                line_no + 1,
                                unexp_char
                            );
                            io::stderr().flush().unwrap();
                            exit_code = 65;
                        }
                        Token::Whitespace | Token::Newline | Token::Tab => {}
                        Token::Quote => {
                            status = match status {
                                Status::Await(ahead) => {
                                    lexing_result += &format!("{}\n", ahead);
                                    Status::StringLiteral(line_no, String::new())
                                }
                                Status::StringLiteral(_, _) => {
                                    unreachable!()
                                }
                                Status::Normal => Status::StringLiteral(line_no, String::new()),
                            }
                        }
                        rest => {
                            if let Status::Await(ahead) = &status {
                                if let Ok(combined_token) = rest.combine(ahead) {
                                    if combined_token == Token::Comment {
                                        status = Status::Normal;
                                        break;
                                    }
                                    lexing_result += &format!("{}\n", combined_token);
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
                    },
                }
            }
        }
    }

    match status {
        Status::StringLiteral(line_no, _) => {
            eprintln!("[line {}] Error: Unterminated string.", line_no + 1);
            exit_code = 65;
        }
        Status::Await(ahead) => lexing_result += &format!("{ahead}\n"),
        Status::Normal => {}
    }

    lexing_result += "EOF  null";
    println!("{lexing_result}");

    exit_code
}
