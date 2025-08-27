use crate::lex::*;
use crate::parse::*;
use std::collections::HashMap;

pub fn interpret(file_contents: &str) -> i32 {
    if let Err(exit_code) = statement_parser(tokenizer(file_contents)) {
        exit_code
    } else {
        0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum STMT {
    Print,
    Var,
    None,
}

fn statement_parser(lexer: Lexer) -> Result<(), i32> {
    let mut tokens = lexer.tokens.iter().peekable();
    let mut global_frame = HashMap::new();
    loop {
        let token = *tokens.peek().unwrap();
        match token.kind() {
            TokenKind::STMT => {
                tokens.next();
                match token {
                    Token::ReservedWord(ReservedWord::Print) => {
                        // pratt_parse(&mut tokens, 0.0)?.eval()?;
                        if let Ok(expr) = pratt_parse(&mut tokens, 0.0) {
                            expr.eval(&mut global_frame, &STMT::Print)?;
                        } else {
                            eprintln!("Parse error after the keyword \"print\"");
                            return Err(65);
                        }
                    }
                    Token::ReservedWord(ReservedWord::Var) => {
                        if let Ok(expr) = pratt_parse(&mut tokens, 0.0) {
                            expr.reduce(&mut global_frame, &STMT::Var)?;
                        } else {
                            eprintln!("Parse error after the Keyword \"var\"");
                            return Err(65);
                        }
                    }
                    _ => todo!("unfinished feature"),
                }
            }
            TokenKind::Eof => break,
            TokenKind::Eol => {
                tokens.next();
            }
            _ => {
                if let Ok(expr) = pratt_parse(&mut tokens, 0.0) {
                    expr.reduce(&mut global_frame, &STMT::None)?;
                } else {
                    return Err(65);
                }
            }
        }
    }
    // println!("{:?}", global_frame);
    Ok(())
}
