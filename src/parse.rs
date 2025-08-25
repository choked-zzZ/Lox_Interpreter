use crate::lex::*;
use std::{fmt::Display, iter::Peekable};

#[derive(Debug)]
pub enum Expression {
    Atom(Token),
    Operation(Token, Vec<Expression>),
    Group(Box<Expression>),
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

enum ValueType {
    Int,
    Float,
    Bool,
    String,
}

impl Expression {
    pub fn eval(&self) {
        match self {
            Expression::Atom(token) => {}
            _ => {}
        }
    }
}

pub fn parser(file_contents: &str) -> i32 {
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
