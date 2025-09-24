use crate::lex::*;
use crate::parse::*;
use std::collections::HashMap;
use std::time::SystemTime;

pub fn interpret(file_contents: &str) -> i32 {
    if let Err(exit_code) = statement_parser(tokenizer(file_contents)) {
        exit_code
    } else {
        0
    }
}

fn clock(_args: Vec<ValueType>) -> ValueType {
    ValueType::Int(
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("UNIX_EPOCH error.")
            .as_secs() as i64,
    )
}

#[derive(Debug, Clone)]
pub enum ASTNode {
    Expr(Expression),
    Block(Statements),
    Print {
        expr: Box<ASTNode>,
    },
    Var {
        expr: Box<ASTNode>,
    },
    If {
        cond: Box<ASTNode>,
        then_ast: Box<ASTNode>,
        else_ast: Option<Box<ASTNode>>,
    },
    While {
        cond: Box<ASTNode>,
        repeat: Box<ASTNode>,
    },
    For {
        init: Box<ASTNode>,
        cond: Box<ASTNode>,
        incr: Box<ASTNode>,
        repeat: Box<ASTNode>,
    },
    Fun {
        ident: Token,
        params: Vec<ValueType>,
        stmts: Statements,
    },
    Return {
        val: Expression,
    },
}

pub enum NodeExec {
    Return(ValueType),
    Error(i32),
}

impl From<i32> for NodeExec {
    fn from(value: i32) -> Self {
        NodeExec::Error(value)
    }
}

impl ASTNode {
    fn exec(&self, stack_frames: &mut StackFrames) -> Result<ValueType, NodeExec> {
        match self {
            ASTNode::Expr(expr) => {
                if let Expression::Null = *expr {
                    return Ok(ValueType::Nil);
                }
                Ok(expr.reduce(stack_frames, &STMT::None)?)
            }
            ASTNode::Block(stmts) => {
                stack_frames.new_frames();
                let res = stmts.exec(stack_frames);
                stack_frames.del_frames();
                res
            }
            ASTNode::Print { expr } => match expr.as_ref() {
                ASTNode::Expr(expr) => {
                    expr.eval(stack_frames, &STMT::Print)?;
                    Ok(ValueType::Nil)
                    // if expr.eval(stack_frames, &STMT::Print).is_err() {
                    //     Err(70)
                    // } else {
                    //     Ok(())
                    // }
                    // println!("{}", expr.eval(&mut stack_frames, &STMT::Print).unwrap());
                }
                _ => unreachable!(),
            },
            ASTNode::Var { expr } => match expr.as_ref() {
                ASTNode::Expr(expr) => {
                    expr.reduce(stack_frames, &STMT::Var)?;
                    Ok(ValueType::Nil)
                }
                _ => unreachable!(),
            },

            ASTNode::If {
                cond,
                then_ast,
                else_ast,
            } => {
                if let ASTNode::Expr(expr) = cond.as_ref() {
                    if expr.expr_bool_val(stack_frames, &STMT::None)? {
                        then_ast.exec(stack_frames)?;
                    } else if let Some(else_ast) = else_ast {
                        else_ast.exec(stack_frames)?;
                    }
                }
                Ok(ValueType::Nil)
            }
            ASTNode::While { cond, repeat } => {
                if let ASTNode::Expr(expr) = cond.as_ref() {
                    while expr.expr_bool_val(stack_frames, &STMT::None)? {
                        repeat.exec(stack_frames)?;
                    }
                }
                Ok(ValueType::Nil)
            }
            ASTNode::For {
                init,
                cond,
                incr,
                repeat,
            } => {
                // This will tell you the constraint of some parts of for loop
                // if !matches!(init.as_ref(), ASTNode::Var { expr: _ } | ASTNode::Expr(_))
                //     || !matches!(cond.as_ref(), ASTNode::Expr(_))
                //     || !matches!(incr.as_ref(), ASTNode::Expr(_))
                //     || matches!(repeat.as_ref(), ASTNode::Var { expr: _ })
                // {
                //     return Err(65);
                // }
                init.exec(stack_frames)?;
                if let ASTNode::Expr(expr) = cond.as_ref() {
                    while expr.expr_bool_val(stack_frames, &STMT::None)? {
                        repeat.exec(stack_frames)?;
                        incr.exec(stack_frames)?;
                    }
                }
                Ok(ValueType::Nil)
            }
            ASTNode::Fun {
                ident,
                params,
                stmts,
            } => {
                let Token::Identifier(ident) = ident.clone() else {
                    eprintln!("{ident:?} is not an identifier");
                    return Err(NodeExec::Error(70));
                };
                stack_frames.insert(
                    ident,
                    ValueType::Func {
                        params: params.clone(),
                        stmts: stmts.clone(),
                    },
                );
                Ok(ValueType::Nil)
            }
            ASTNode::Return { val } => {
                Err(NodeExec::Return(val.reduce(stack_frames, &STMT::None)?))
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Statements {
    pub stmts: Vec<ASTNode>,
}

impl Statements {
    fn new() -> Self {
        Self { stmts: Vec::new() }
    }

    fn push(&mut self, node: ASTNode) {
        self.stmts.push(node);
    }

    pub fn exec(&self, stack_frames: &mut StackFrames) -> Result<ValueType, NodeExec> {
        for node in self.stmts.iter() {
            match node.exec(stack_frames) {
                Ok(_) => continue,
                Err(e) => match e {
                    NodeExec::Error(int) => return Err(NodeExec::Error(int)),
                    NodeExec::Return(val) => {
                        return match node {
                            ASTNode::Expr(Expression::FunCall(_, _)) => {
                                println!();
                                println!("get return {stack_frames:?}");
                                println!();
                                Ok(val)
                            }
                            _ => Err(NodeExec::Return(val)),
                        };
                    }
                },
            };
        }
        Ok(ValueType::Nil)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum STMT {
    Print,
    Var,
    None,
}

#[derive(Debug)]
pub struct StackFrames {
    frames: Vec<HashMap<String, ValueType>>,
}

impl Default for StackFrames {
    fn default() -> Self {
        Self {
            frames: vec![HashMap::new()],
        }
    }
}

impl StackFrames {
    pub fn new() -> Self {
        let mut stack_frames = Self::default();
        // stack_frames.insert(
        //     String::from("UNIX_EPOCH"),
        //     ValueType::Int(
        //         SystemTime::now()
        //             .duration_since(SystemTime::UNIX_EPOCH)
        //             .expect("UNIX_EPOCH error.")
        //             .as_secs() as i64,
        //     ),
        // );
        stack_frames.insert(String::from("clock"), ValueType::NativeFunc(clock));
        stack_frames
    }

    pub fn get(&self, var_name: &String) -> Option<ValueType> {
        self.frames
            .iter()
            .rev()
            .find_map(|c| c.get(var_name).cloned())
    }

    pub fn insert(&mut self, k: String, v: ValueType) {
        self.frames.last_mut().unwrap().insert(k, v);
    }

    pub fn modify(&mut self, k: &String, v: ValueType) -> Result<(), i32> {
        self.frames
            .iter_mut()
            .rev()
            .find_map(|c| c.get_mut(k))
            .map(|original_val| *original_val = v)
            .ok_or(70)
    }

    pub fn new_frames(&mut self) {
        self.frames.push(HashMap::new());
    }

    pub fn new_frames_with(&mut self, param: &[ValueType], args: &[ValueType]) {
        self.new_frames();
        assert_eq!(param.len(), args.len());
        for (x, y) in param
            .iter()
            .map(|x| {
                let ValueType::Identifier(s) = x else {
                    panic!()
                };
                s
            })
            .zip(args.iter())
        {
            self.insert(x.clone(), y.clone());
        }
    }

    pub fn del_frames(&mut self) {
        self.frames.pop();
    }
}

fn statement_parser(lexer: Lexer) -> Result<(), i32> {
    let mut tokens = lexer.tokens.iter().peekable();

    if lexer.tokens.iter().filter(|x| x == &&Token::LBrace).count()
        != lexer.tokens.iter().filter(|x| x == &&Token::RBrace).count()
    {
        eprintln!("Unmatched \'}}\' at the end");
        return Err(65);
    }
    if lexer.tokens.iter().filter(|x| x == &&Token::LParen).count()
        != lexer.tokens.iter().filter(|x| x == &&Token::RParen).count()
    {
        eprintln!("Unmatched \')\' at the end");
        return Err(65);
    }
    let mut stack_frames = StackFrames::new();
    let mut statements = Statements { stmts: Vec::new() };
    loop {
        if let Some(Token::Eof) = tokens.peek() {
            break;
        }
        let res = loop_stmt_parser(&mut tokens, &Token::Eof)?;
        statements.push(res);
    }
    eprintln!("{:#?}", statements);
    match statements.exec(&mut stack_frames) {
        Ok(_) => Ok(()),
        Err(e) => match e {
            NodeExec::Error(int) => Err(int),
            NodeExec::Return(_) => unreachable!(),
        },
    }
}

fn loop_stmt_parser(
    tokens: &mut std::iter::Peekable<std::slice::Iter<'_, Token>>,
    end_token: &Token,
) -> Result<ASTNode, i32> {
    // let token = *tokens.peek().unwrap();
    let token;
    if let Some(&tk) = (*tokens).peek() {
        token = tk;
    } else {
        return Ok(ASTNode::Expr(Expression::default()));
    }
    // println!("{token}");
    if token == end_token {
        tokens.next();
        return Ok(ASTNode::Expr(Expression::Null));
    }
    match token.kind() {
        TokenKind::STMT => {
            tokens.next();
            match token {
                Token::ReservedWord(ReservedWord::Print) => {
                    // pratt_parse(tokens, 0.0)?.eval()?;
                    if matches!(tokens.peek(), Some(&&Token::Semicolon)) {
                        eprintln!("Missing expression after the keyword \"print\"");
                        return Err(65);
                    }
                    if let Ok(expr) = pratt_parse(tokens, 0) {
                        return Ok(ASTNode::Print {
                            expr: Box::new(ASTNode::Expr(expr)),
                        });
                        // expr.eval(stack_frames, &STMT::Print)?;
                    } else {
                        eprintln!("Parse error after the keyword \"print\"");
                        return Err(65);
                    }
                }
                Token::ReservedWord(ReservedWord::Var) => {
                    if let Ok(expr) = pratt_parse(tokens, 0) {
                        return Ok(ASTNode::Var {
                            expr: Box::new(ASTNode::Expr(expr)),
                        });
                    } else {
                        eprintln!("Parse error after the Keyword \"var\"");
                        return Err(65);
                    }
                }
                Token::ReservedWord(ReservedWord::If) => {
                    assert_eq!(Some(&Token::LParen), tokens.next());
                    let cond = pratt_parse(tokens, 0)?;
                    assert_eq!(Some(&Token::RParen), tokens.next());
                    // _cond.reduce(stack_frames, &STMT::None)?;
                    let then_branch = loop_stmt_parser(tokens, &Token::RBrace)?;
                    let mut else_branch = None;
                    if let Some(Token::ReservedWord(ReservedWord::Else)) = tokens.peek() {
                        tokens.next();
                        else_branch = Some(Box::new(loop_stmt_parser(tokens, &Token::RBrace)?));
                    }
                    // if let TokenValueType::Bool(true) = cond.reduce(stack_frames, &STMT::None)? {
                    //     if let Some(&Token::LBrace) = tokens.peek() {
                    //         loop_stmt_parser(tokens, stack_frames, &Token::RBrace)?;
                    //     } else {
                    //         loop_stmt_parser(tokens, stack_frames, &Token::Semicolon)?;
                    //     }
                    // };
                    return Ok(ASTNode::If {
                        cond: Box::new(ASTNode::Expr(cond)),
                        then_ast: Box::new(then_branch),
                        else_ast: else_branch,
                    });
                }
                Token::ReservedWord(ReservedWord::While) => {
                    assert_eq!(Some(&Token::LParen), tokens.next());
                    let cond = pratt_parse(tokens, 0)?;
                    assert_eq!(Some(&Token::RParen), tokens.next());
                    let loop_branch = loop_stmt_parser(tokens, &Token::RBrace)?;
                    return Ok(ASTNode::While {
                        cond: Box::new(ASTNode::Expr(cond)),
                        repeat: Box::new(loop_branch),
                    });
                }
                Token::ReservedWord(ReservedWord::For) => {
                    assert_eq!(Some(&Token::LParen), tokens.next());
                    let init = loop_stmt_parser(tokens, &Token::Semicolon)?;
                    if !matches!(init, ASTNode::Var { expr: _ } | ASTNode::Expr(_)) {
                        return Err(65);
                    }
                    // println!("{:?} {}", init, tokens.peek().unwrap());
                    let cond = loop_stmt_parser(tokens, &Token::Semicolon)?;
                    // println!("{:?} {}", cond, tokens.peek().unwrap());
                    if !matches!(cond, ASTNode::Expr(_)) {
                        return Err(65);
                    }
                    if let Some(Token::Semicolon) = tokens.peek() {
                        tokens.next();
                    }
                    let mut incr = ASTNode::Expr(Expression::Null);
                    {
                        if tokens.peek() != Some(&&Token::RParen) {
                            incr = loop_stmt_parser(tokens, &Token::RParen)?;
                        }
                    }
                    if !matches!(incr, ASTNode::Expr(_)) {
                        return Err(65);
                    }
                    // println!("{:?} {}", incr, tokens.peek().unwrap());
                    assert_eq!(Some(&Token::RParen), tokens.next());
                    let loop_branch = loop_stmt_parser(tokens, &Token::RBrace)?;
                    if matches!(loop_branch, ASTNode::Var { expr: _ }) {
                        return Err(65);
                    }
                    return Ok(ASTNode::For {
                        init: Box::new(init),
                        cond: Box::new(cond),
                        incr: Box::new(incr),
                        repeat: Box::new(loop_branch),
                    });
                }
                Token::ReservedWord(ReservedWord::Fun) => {
                    let ident = tokens.next().unwrap().clone();
                    if !matches!(ident, Token::Identifier(_)) {
                        eprintln!("Not a identifier: {ident}");
                        return Err(65);
                    }
                    let mut params = Vec::new();
                    // assert_eq!(Some(&Token::LParen), tokens.next());
                    if !matches!(tokens.next(), Some(&Token::LParen)) {
                        eprintln!("Function should start with Left Parenthesis");
                        return Err(65);
                    }
                    while tokens.peek().unwrap() != &&Token::RParen {
                        params.push(tokens.next().unwrap().value_type());
                        if let Some(&&Token::Comma) = tokens.peek() {
                            tokens.next();
                        } else if !matches!(tokens.peek(), Some(&&Token::RParen)) {
                            eprintln!(
                                "Next token {} is not either Comma or Right Parenthesis",
                                tokens.peek().unwrap()
                            );
                            return Err(65);
                        }
                    }
                    assert_eq!(Some(&Token::RParen), tokens.next());
                    let ASTNode::Block(stmts) = loop_stmt_parser(tokens, &Token::RBrace)? else {
                        eprintln!("Function defined error: Function should be followed by a block of statements");
                        return Err(65);
                    };
                    return Ok(ASTNode::Fun {
                        ident,
                        params,
                        stmts,
                    });
                }
                Token::ReservedWord(ReservedWord::Return) => {
                    let expr = pratt_parse(tokens, 0)?;
                    return Ok(ASTNode::Return { val: expr });
                }
                _ => todo!("unfinished feature"),
            }
        }
        TokenKind::Eof => {
            tokens.next();
            // return Ok(ASTNode::Expr(Expression::Atom(Token::Semicolon)));
            return Ok(ASTNode::Expr(Expression::default()));
        }
        TokenKind::Eol => {
            tokens.next();
        }
        TokenKind::LBrace => {
            tokens.next();
            // stack_frames.new_frames();
            let mut statements = Statements::new();
            while tokens.peek() != Some(&&Token::RBrace) {
                let res = loop_stmt_parser(tokens, &Token::Semicolon)?;
                statements.push(res);
            }
            tokens.next();
            // stack_frames.del_frames();
            return Ok(ASTNode::Block(statements));
        }
        TokenKind::RBrace => {
            // while tokens.peek().is_some() {
            //     println!("{}", tokens.next().unwrap());
            // }
            unreachable!("program now shouldn't run into RBrace");
            // tokens.next();
            // stack_frames.del_frames();
        }
        // TokenKind::RParen => return Ok(ASTNode::Expr(Expression::Null)),
        _ => {
            if let Ok(expr) = pratt_parse(tokens, 0) {
                return Ok(ASTNode::Expr(expr));
            } else {
                return Err(65);
            }
        }
    }
    Ok(ASTNode::Expr(Expression::default()))
}
