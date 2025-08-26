use crate::lex::*;
use std::{fmt::Display, iter::Peekable};

#[derive(Debug)]
pub enum Expression {
    Atom(Token),
    Operation(Token, Vec<Expression>),
    Group(Box<Expression>),
}

impl Default for Expression {
    fn default() -> Self {
        Self::Atom(Token::Eof)
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Atom(token) => write!(f, "{}", token.parse_output()),
            Expression::Operation(op, exprs) => match exprs.len() {
                2 => write!(f, "({} {} {})", op.parse_output(), exprs[0], exprs[1]),
                1 => write!(f, "({} {})", op.parse_output(), exprs[0]),
                _ => unreachable!(),
            },
            Expression::Group(expr) => write!(f, "(group {})", expr),
        }
    }
}

impl Expression {
    fn reduce(self) -> TokenValueType {
        match self {
            Expression::Atom(token) => token.value_type(),
            Expression::Operation(op, exprs) => {
                let mut exprs = exprs.into_iter();
                match exprs.len() {
                    // We will match all the unary operation in this arm.
                    1 => match (op, exprs.next().unwrap().reduce()) {
                        /* This handle the negation of an object.
                         *
                         * As a script language, only 'nil', 'null' and 'false' will be treat as
                         * false, and other object will be treat as true.
                         * */
                        (Token::Negation, token_value) => match token_value {
                            TokenValueType::Bool(bool) => TokenValueType::Bool(!bool),
                            TokenValueType::Nil | TokenValueType::Null => {
                                TokenValueType::Bool(true)
                            }
                            _ => TokenValueType::Bool(false),
                        },

                        (Token::Minus, TokenValueType::Int(int)) => TokenValueType::Int(-int),
                        (Token::Minus, TokenValueType::Float(float)) => {
                            TokenValueType::Float(-float)
                        }
                        // As for now, the other combination will be seen as illegal.
                        (op, result) => panic!("Illegal unary operation: {op} {result:?}"),
                    },

                    //  We will match the binary operation in this arm.
                    2 => {
                        let lhs = exprs.next().unwrap().reduce();
                        let rhs = exprs.next().unwrap().reduce();
                        match op {
                            Token::Star => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Int(int1 * int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int))
                                | (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Float(float * (int as f64))
                                }
                                (lhs, rhs) => {
                                    panic!("Unsupported under the operator {op}: {lhs:?} {rhs:?}")
                                }
                            },
                            Token::Slash => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    if int1 % int2 == 0 {
                                        TokenValueType::Int(int1 / int2)
                                    } else {
                                        TokenValueType::Float((int1 as f64) / (int2 as f64))
                                    }
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Float(float / (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Float((int as f64) / float)
                                }
                                (lhs, rhs) => {
                                    panic!("Unsupported under the operator {op}: {lhs:?} {rhs:?}")
                                }
                            },
                            Token::Plus => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Int(int1 + int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Float((int as f64) + float)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::String(s1 + s2.as_str())
                                }
                                (lhs, rhs) => {
                                    panic!("Unsupported under the operator {op}: {lhs:?} {rhs:?}")
                                }
                            },
                            Token::Minus => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Int(int1 - int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Float(float - (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Float((int as f64) - float)
                                }
                                (lhs, rhs) => {
                                    panic!("Unsupported under the operator {op}: {lhs:?} {rhs:?}")
                                }
                            },
                            Token::LessThan => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Bool(int1 < int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Bool(float < (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Bool((int as f64) < float)
                                }
                                (TokenValueType::Float(float1), TokenValueType::Float(float2)) => {
                                    TokenValueType::Bool(float1 < float2)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::Bool(s1 < s2)
                                }
                                (_, _) => TokenValueType::Bool(false),
                            },
                            Token::LessThanOrEqual => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Bool(int1 <= int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Bool(float <= (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Bool((int as f64) <= float)
                                }
                                (TokenValueType::Float(float1), TokenValueType::Float(float2)) => {
                                    TokenValueType::Bool(float1 <= float2)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::Bool(s1 <= s2)
                                }
                                (_, _) => TokenValueType::Bool(false),
                            },
                            Token::GreaterThan => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Bool(int1 > int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Bool(float > (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Bool((int as f64) > float)
                                }
                                (TokenValueType::Float(float1), TokenValueType::Float(float2)) => {
                                    TokenValueType::Bool(float1 > float2)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::Bool(s1 > s2)
                                }
                                (_, _) => TokenValueType::Bool(false),
                            },
                            Token::GreaterThanOrEqual => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Bool(int1 >= int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Bool(float >= (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Bool((int as f64) >= float)
                                }
                                (TokenValueType::Float(float1), TokenValueType::Float(float2)) => {
                                    TokenValueType::Bool(float1 >= float2)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::Bool(s1 >= s2)
                                }
                                (_, _) => TokenValueType::Bool(false),
                            },
                            Token::Equal => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Bool(int1 == int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Bool(float == (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Bool((int as f64) == float)
                                }
                                (TokenValueType::Float(float1), TokenValueType::Float(float2)) => {
                                    TokenValueType::Bool(float1 == float2)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::Bool(s1 == s2)
                                }
                                (_, _) => TokenValueType::Bool(false),
                            },
                            Token::Inequal => match (lhs, rhs) {
                                (TokenValueType::Int(int1), TokenValueType::Int(int2)) => {
                                    TokenValueType::Bool(int1 != int2)
                                }
                                (TokenValueType::Float(float), TokenValueType::Int(int)) => {
                                    TokenValueType::Bool(float != (int as f64))
                                }
                                (TokenValueType::Int(int), TokenValueType::Float(float)) => {
                                    TokenValueType::Bool((int as f64) != float)
                                }
                                (TokenValueType::Float(float1), TokenValueType::Float(float2)) => {
                                    TokenValueType::Bool(float1 != float2)
                                }
                                (TokenValueType::String(s1), TokenValueType::String(s2)) => {
                                    TokenValueType::Bool(s1 != s2)
                                }
                                (_, _) => TokenValueType::Bool(false),
                            },
                            op => panic!("Illegal binary operation: {lhs:?} {op} {rhs:?}"),
                        }
                    }
                    // We don't have ternary and other operation now.
                    _ => unreachable!(),
                }
            }
            Expression::Group(expr) => expr.reduce(),
        }
    }

    pub fn eval(self) {
        match self.reduce() {
            TokenValueType::Int(int) => println!("{int}"),
            TokenValueType::Float(float) => println!("{float}"),
            TokenValueType::Bool(bool) => println!("{bool}"),
            TokenValueType::String(s) => println!("{s}"),
            TokenValueType::Nil => println!("nil"),
            TokenValueType::Null => {}
        }
    }
}

pub fn token_parse(file_contents: &str) -> i32 {
    let lexer = tokenizer(file_contents);

    if let Ok(expressions) = pratt_parse(&mut lexer.tokens.iter().peekable(), 0.0) {
        println!("{expressions}");
        0
    } else {
        65
    }
}

pub fn pratt_parse<'a>(
    tokens: &mut Peekable<impl Iterator<Item = &'a Token>>,
    min_bp: f32,
) -> Result<Expression, i32> {
    let mut lhs = match tokens.next() {
        None => unreachable!(),
        Some(token) => match token.kind() {
            TokenKind::Atom => Expression::Atom(token.clone()),
            TokenKind::LParen => {
                let lhs = Expression::Group(Box::new(pratt_parse(tokens, 0.0)?));
                if let Some(token) = tokens.next() {
                    if *token == Token::RParen {
                        lhs
                    } else {
                        return Err(5);
                    }
                } else {
                    return Err(1);
                }
            }
            TokenKind::Minus | TokenKind::Unary => {
                Expression::Operation(token.clone(), vec![pratt_parse(tokens, 100.0)?])
            }
            _ => return Err(1),
        },
    };
    loop {
        let op = match tokens.peek() {
            None => unreachable!(),
            Some(token) => match token.kind() {
                TokenKind::Eof => break,
                TokenKind::RParen => break,
                TokenKind::Binary | TokenKind::Minus => *token,
                _ => {
                    return Err(2);
                }
            },
        };
        let (l_bp, r_bp) = op.infix_bind_power();
        if l_bp < min_bp {
            break;
        }
        tokens.next();
        let rhs = pratt_parse(tokens, r_bp)?;
        lhs = Expression::Operation(op.clone(), vec![lhs, rhs]);
    }
    Ok(lhs)
}
