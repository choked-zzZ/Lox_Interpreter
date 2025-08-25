use crate::{lex::tokenizer, parse};

pub fn ast_evaluate(file_contents: &str) -> i32 {
    let parse_result =
        parse::pratt_parse(&mut tokenizer(file_contents).tokens.iter().peekable(), 0.0);

    if let Ok(mut ast_tree) = parse_result {
        ast_tree.eval();
        0
    } else {
        65
    }
}
