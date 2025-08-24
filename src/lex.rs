use std::{
    fmt::Display,
    io::{self, Write},
};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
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
    SmallLetter,
    CapitalLetter,
    Underscore,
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
            'a'..='z' => Token::SmallLetter,
            'A'..='Z' => Token::CapitalLetter,
            '_' => Token::Underscore,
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
                | Token::Number
                | Token::SmallLetter
                | Token::CapitalLetter
                | Token::Underscore => "",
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

#[derive(Debug)]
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

#[derive(PartialEq, Eq, Debug)]
enum LexingStatusKind {
    Await(Token),
    StringLiteral(usize, String),
    NumberLiteral(String, bool),
    IdentifierOrReserved(String),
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
                "[line {}] Error: Unexpected character: {}",
                line_no, unexp_char
            ),
            LexingError::UnterminatedString(line_no) => {
                write!(f, "[line {}] Error: Unterminated string.", line_no)
            }
        }
    }
}

fn number_parser(num_string: &String, has_dot: bool) -> String {
    let mut actual_value = num_string.clone();
    if !has_dot {
        actual_value.push_str(".0");
    } else {
        while let Some('0') = actual_value.chars().last() {
            actual_value.pop();
        }
        if let Some('.') = actual_value.chars().last() {
            actual_value.push('0');
        }
    }
    format!("NUMBER {} {}\n", num_string, actual_value)
}

#[inline]
fn string_parser(s: &String) -> String {
    format!("STRING \"{}\" {}\n", s, s)
}

enum ReservedWord {
    And,
    Class,
    Else,
    False,
    For,
    Fun,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,
}

// impl Into<String> for ReservedWord {
//     fn into(self) -> String {
//         match self {
//             ReservedWord::And => String::from("and"),
//             ReservedWord::Class => String::from("class"),
//             ReservedWord::Else => String::from("else"),
//             ReservedWord::False => String::from("false"),
//             ReservedWord::For => String::from("for"),
//             ReservedWord::Fun => String::from("fun"),
//             ReservedWord::If => String::from("if"),
//             ReservedWord::Nil => String::from("nil"),
//             ReservedWord::Or => String::from("or"),
//             ReservedWord::Print => String::from("print"),
//             ReservedWord::Return => String::from("return"),
//             ReservedWord::Super => String::from("super"),
//             ReservedWord::This => String::from("this"),
//             ReservedWord::True => String::from("true"),
//             ReservedWord::Var => String::from("var"),
//             ReservedWord::While => String::from("while"),
//         }
//     }
// }

fn identifier_or_reserved_word_parser(s: &String) -> String {
    match s.as_str() {
        "and" => "AND and null\n".to_string(),
        "class" => "CLASS class null\n".to_string(),
        "else" => "ELSE else null\n".to_string(),
        "false" => "FALSE false null\n".to_string(),
        "for" => "FOR for null\n".to_string(),
        "fun" => "FUN fun null\n".to_string(),
        "if" => "IF if null\n".to_string(),
        "nil" => "NIL nil null\n".to_string(),
        "or" => "OR or null\n".to_string(),
        "print" => "PRINT print null\n".to_string(),
        "return" => "RETURN return null\n".to_string(),
        "super" => "SUPER super null\n".to_string(),
        "this" => "THIS this null\n".to_string(),
        "true" => "TRUE true null\n".to_string(),
        "var" => "VAR var null\n".to_string(),
        "while" => "WHILE while null\n".to_string(),
        _ => format!("IDENTIFIER {} null\n", s),
    }
}

fn single_token_helper(
    token: &Token,
    lexing_status: &LexingStatus,
    exit_code: &mut i32,
    lexing_result: &mut String,
) {
    match lexing_status.kind {
        LexingStatusKind::Await(_)
        | LexingStatusKind::IdentifierOrReserved(_)
        | LexingStatusKind::StringLiteral(_, _)
        | LexingStatusKind::NumberLiteral(_, _) => return,
        _ => {}
    }
    match token {
        Token::Unexpected(unexp_char) => {
            if let LexingStatusKind::Await(ahead) = &lexing_status.kind {
                single_token_helper(ahead, lexing_status, exit_code, lexing_result);
            }
            eprintln!(
                "{}",
                LexingError::UnexpectedCharacter(lexing_status.line_no, *unexp_char)
            );
            io::stderr().flush().unwrap();
            *exit_code = 65;
        }
        Token::Whitespace
        | Token::Newline
        | Token::Tab
        | Token::Underscore
        | Token::SmallLetter
        | Token::CapitalLetter
        | Token::Quote
        | Token::Number => {}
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
                            lexing_result += &string_parser(s);
                            lexing_status.kind = LexingStatusKind::Normal;
                        } else {
                            s.push(chr);
                        }
                        continue;
                    }
                    LexingStatusKind::NumberLiteral(s, has_dot) => match token {
                        Token::Dot => {
                            *has_dot = true;
                            s.push(chr);
                            continue;
                        }
                        Token::Number => {
                            s.push(chr);
                            continue;
                        }
                        rest => {
                            lexing_result += &number_parser(s, *has_dot);
                            match rest {
                                Token::Quote => {
                                    lexing_status.kind =
                                        LexingStatusKind::StringLiteral(line_no, String::new());
                                }
                                Token::Number => {
                                    unreachable!()
                                }
                                Token::SmallLetter | Token::CapitalLetter | Token::Underscore => {
                                    lexing_status.kind =
                                        LexingStatusKind::IdentifierOrReserved(String::from(chr));
                                }
                                rest => {
                                    if rest.can_lead() {
                                        lexing_status.kind = LexingStatusKind::Await(rest);
                                    } else {
                                        lexing_status.kind = LexingStatusKind::Normal;
                                    }
                                }
                            }
                        }
                    },
                    LexingStatusKind::Await(ahead) => {
                        let ahead = *ahead;
                        lexing_status.kind = LexingStatusKind::Normal;
                        if let Ok(combined_token) = token.combine(&ahead) {
                            token = combined_token;
                            if token == Token::Comment {
                                break;
                            }
                        } else {
                            single_token_helper(
                                &ahead,
                                &lexing_status,
                                &mut exit_code,
                                &mut lexing_result,
                            );
                            match token {
                                Token::Quote => {
                                    lexing_status.kind =
                                        LexingStatusKind::StringLiteral(line_no, String::new());
                                }
                                Token::Number => {
                                    lexing_status.kind =
                                        LexingStatusKind::NumberLiteral(String::from(chr), false);
                                }
                                Token::SmallLetter | Token::CapitalLetter | Token::Underscore => {
                                    lexing_status.kind =
                                        LexingStatusKind::IdentifierOrReserved(String::from(chr));
                                }
                                rest => {
                                    if rest.can_lead() {
                                        lexing_status.kind = LexingStatusKind::Await(rest);
                                    } else {
                                        lexing_status.kind = LexingStatusKind::Normal;
                                    }
                                }
                            }
                        }
                    }
                    LexingStatusKind::IdentifierOrReserved(s) => match token {
                        Token::SmallLetter
                        | Token::CapitalLetter
                        | Token::Underscore
                        | Token::Number => {
                            s.push(chr);
                        }
                        rest => {
                            lexing_result += &identifier_or_reserved_word_parser(s);
                            match rest {
                                Token::Quote => {
                                    lexing_status.kind =
                                        LexingStatusKind::StringLiteral(line_no, String::new());
                                }
                                Token::Number => {
                                    unreachable!()
                                }
                                Token::SmallLetter | Token::CapitalLetter | Token::Underscore => {
                                    unreachable!()
                                }
                                rest => {
                                    if rest.can_lead() {
                                        lexing_status.kind = LexingStatusKind::Await(rest);
                                    } else {
                                        lexing_status.kind = LexingStatusKind::Normal;
                                    }
                                }
                            }
                        }
                    },
                    LexingStatusKind::Normal => match token {
                        Token::Quote => {
                            lexing_status.kind =
                                LexingStatusKind::StringLiteral(line_no, String::new());
                        }
                        Token::Number => {
                            lexing_status.kind =
                                LexingStatusKind::NumberLiteral(String::from(chr), false);
                        }
                        Token::SmallLetter | Token::CapitalLetter | Token::Underscore => {
                            lexing_status.kind =
                                LexingStatusKind::IdentifierOrReserved(String::from(chr));
                        }
                        rest => {
                            if rest.can_lead() {
                                lexing_status.kind = LexingStatusKind::Await(rest);
                            } else {
                                lexing_status.kind = LexingStatusKind::Normal;
                            }
                        }
                    },
                }
                single_token_helper(&token, &lexing_status, &mut exit_code, &mut lexing_result);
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
        LexingStatusKind::IdentifierOrReserved(s) => {
            lexing_result += &identifier_or_reserved_word_parser(&s);
        }
    }

    lexing_result += "EOF  null";

    println!("{lexing_result}");

    exit_code
}
