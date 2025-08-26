use crate::lex::*;
use crate::parse::*;

pub fn interpret(file_contents: &str) -> i32 {
    if let Err(exit_code) = statement_parser(tokenizer(file_contents)) {
        exit_code
    } else {
        0
    }
}

fn statement_parser(lexer: Lexer) -> Result<(), i32> {
    let mut tokens = lexer.tokens.iter().peekable();
    loop {
        let token = *tokens.peek().unwrap();
        match token.kind() {
            TokenKind::STMT => {
                tokens.next();
                match token {
                    Token::ReservedWord(ReservedWord::Print) => {
                        // pratt_parse(&mut tokens, 0.0)?.eval()?;
                        if let Ok(expr) = pratt_parse(&mut tokens, 0.0) {
                            expr.eval()?;
                        } else {
                            return Err(65);
                        }
                    }
                    _ => todo!(),
                }
            }
            TokenKind::Eof => break,
            TokenKind::Eol => {
                tokens.next();
            }
            _ => {
                if let Ok(expr) = pratt_parse(&mut tokens, 0.0) {
                    expr.reduce()?;
                } else {
                    return Err(65);
                }
            }
        }
    }
    Ok(())
}
