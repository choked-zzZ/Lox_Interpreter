use std::{
    fmt::Display,
    io::{self, Write},
};

#[derive(PartialEq, Eq, Clone, Copy)]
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
    Number,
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
            '0'..='9' => Token::Number,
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
                | Token::Quote
                | Token::Number => "",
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
            (Token::Number, Token::Dot) => Ok(Token::Number),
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

struct LexingStatus {
    line_no: usize,
    kind: LexingStatusKind,
}

impl Default for LexingStatus {
    fn default() -> Self {
        Self::new()
    }
}

impl LexingStatus {
    fn new() -> Self {
        Self {
            line_no: 1,
            kind: LexingStatusKind::Normal,
        }
    }
}

#[derive(PartialEq, Eq)]
enum LexingStatusKind {
    Await(Token),
    StringLiteral(usize, String),
    NumberLiteral(String, bool),
    Normal,
}

enum LexingError {
    UnexpectedCharacter(usize, char),
    UnterminatedString(usize),
}

impl Display for LexingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LexingError::UnexpectedCharacter(line_no, unexp_char) => write!(
                f,
                "[line {}] Error: Unexpected Character: {}",
                line_no, unexp_char
            ),
            LexingError::UnterminatedString(line_no) => {
                write!(f, "[line {}] Error: Unterminated String", line_no)
            }
        }
    }
}

fn number_parser(num_string: &String, has_dot: bool) -> String {
    if !has_dot {
        format!("NUMBER {} {}.0\n", num_string, num_string)
    } else {
        format!("NUMBER {} {}\n", num_string, num_string)
    }
}

fn single_token_helper(
    token: &Token,
    lexing_status: &LexingStatus,
    exit_code: &mut i32,
    lexing_result: &mut String,
) {
    match token {
        Token::Unexpected(unexp_char) => {
            if let LexingStatusKind::Await(ahead) = &lexing_status.kind {
                single_token_helper(ahead, lexing_status, exit_code, lexing_result);
            } else {
                eprintln!(
                    "{}",
                    LexingError::UnexpectedCharacter(lexing_status.line_no, *unexp_char)
                );
                io::stderr().flush().unwrap();
                *exit_code = 65;
            }
        }
        Token::Whitespace | Token::Newline | Token::Tab => {}
        rest => {
            *lexing_result += &format!("{}\n", rest);
        }
    }
}

pub fn tokenizer(file_contents: &str) -> i32 {
    let mut lexing_result = String::new();
    /* Error message will be flush immediately */
    // let mut lexing_error = String::new();
    let mut exit_code = 0i32;
    let mut lexing_status = LexingStatus::new();
    if !file_contents.is_empty() {
        for (line_no, line_content) in file_contents.lines().enumerate() {
            lexing_status.line_no = line_no + 1;
            for (chr, mut token) in line_content.chars().map(|c| (c, Token::from(c))) {
                /* Status Jumping
                 * Till now we have four different state.
                 * They can convert to each other in certain condition
                 * We can FIRST do the status switching
                 * And THEN lexing the actual Token */
                match &mut lexing_status.kind {
                    LexingStatusKind::StringLiteral(_, s) => {
                        if token == Token::Quote {
                        } else {
                            s.push(chr);
                        }
                    }
                    LexingStatusKind::NumberLiteral(s, has_dot) => match token {
                        Token::Dot => {
                            *has_dot = true;
                            s.push(chr)
                        }
                        Token::Number => {
                            s.push(chr);
                        }
                        _ => {
                            if s.ends_with('.') {
                                *has_dot = false;
                                lexing_status.kind = LexingStatusKind::Normal;
                                single_token_helper(
                                    &Token::Dot,
                                    &lexing_status,
                                    &mut exit_code,
                                    &mut lexing_result,
                                );
                            }
                        }
                    },
                    LexingStatusKind::Await(ahead) => {
                        if let Ok(combined_token) = token.combine(ahead) {
                            token = combined_token;
                        } else if token.can_lead() {
                            single_token_helper(
                                &ahead.clone(),
                                &lexing_status,
                                &mut exit_code,
                                &mut lexing_result,
                            );
                            lexing_status.kind = LexingStatusKind::Await(token);
                            continue;
                        }
                    }
                    LexingStatusKind::Normal => match token {
                        Token::Quote => {
                            lexing_status.kind =
                                LexingStatusKind::StringLiteral(line_no, String::new())
                        }
                        Token::Number => {
                            lexing_status.kind =
                                LexingStatusKind::NumberLiteral(String::from(chr), false)
                        }
                        _ => (),
                    },
                }
                single_token_helper(&token, &lexing_status, &mut exit_code, &mut lexing_result);
                // match token_status {
                //     TokenStatus::String | TokenStatus::Number => {}
                //     TokenStatus::Normal => match token {
                //         _ => {}
                //     },
                //     TokenStatus::CombineFailed => {}
                // }
                // let single_token_helper = {
                //     |token: Token| match token {
                //         Token::Unexpected(unexp_char) => {
                //             if let LexingStatusKind::Await(ahead) = &lexing_status.kind {}
                //         }
                //         _ => {}
                //     }
                // };
                // Check the lexing status
                // match &mut status {
                //     Status::StringLiteral(_, s) => {
                //         if chr != '\"' {
                //             s.push(chr);
                //         } else {
                //             lexing_result += &format!("STRING \"{}\" {}\n", s, s);
                //             status = Status::Normal;
                //         }
                //     }
                //     _ => match token {
                //         Token::Unexpected(unexp_char) => {
                //             if let Status::Await(ahead) = &status {
                //                 lexing_result += &format!("{}\n", ahead);
                //                 status = Status::Normal;
                //             }
                //             eprintln!(
                //                 "[line {}] Error: Unexpected character: {}",
                //                 line_no + 1,
                //                 unexp_char
                //             );
                //             io::stderr().flush().unwrap();
                //             exit_code = 65;
                //         }
                //         Token::Whitespace | Token::Newline | Token::Tab => {}
                //         Token::Quote => {
                //             status = match status {
                //                 Status::Await(ahead) => {
                //                     lexing_result += &format!("{}\n", ahead);
                //                     Status::StringLiteral(line_no, String::new())
                //                 }
                //                 Status::StringLiteral(_, _) | Status::NumberLiteral(_) => {
                //                     unreachable!()
                //                 }
                //                 Status::Normal => Status::StringLiteral(line_no, String::new()),
                //             }
                //         }
                //         rest => {
                //             if let Status::Await(ahead) = &status {
                //                 if let Ok(combined_token) = rest.combine(ahead) {
                //                     if combined_token == Token::Comment {
                //                         status = Status::Normal;
                //                         break;
                //                     }
                //                     lexing_result += &format!("{}\n", combined_token);
                //                     status = Status::Normal;
                //                     continue;
                //                 } else {
                //                     lexing_result += &format!("{}\n", ahead);
                //                     status = if rest.can_lead() {
                //                         Status::Await(rest)
                //                     } else {
                //                         lexing_result += &format!("{}\n", rest);
                //                         Status::Normal
                //                     }
                //                 }
                //             } else {
                //                 status = if rest.can_lead() {
                //                     Status::Await(rest)
                //                 } else {
                //                     lexing_result += &format!("{}\n", rest);
                //                     Status::Normal
                //                 }
                //             }
                //         }
                //     },
                // }
            }
        }
    }

    match lexing_status.kind {
        LexingStatusKind::StringLiteral(line_no, _) => {
            eprintln!("{}", LexingError::UnterminatedString(line_no + 1));
            exit_code = 65;
        }
        LexingStatusKind::Await(ahead) => lexing_result += &format!("{ahead}\n"),
        LexingStatusKind::Normal => {}
        LexingStatusKind::NumberLiteral(mut s, has_dot) => {
            if s.ends_with('.') {
                s.pop();
                lexing_result += &number_parser(&s, has_dot);
                lexing_result += &format!("{}\n", Token::Dot);
            } else {
                lexing_result += &number_parser(&s, has_dot);
            }
        }
    }

    lexing_result += "EOF  null";
    println!("{lexing_result}");

    exit_code
}
