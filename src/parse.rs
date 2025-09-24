use crate::interpret::*;
use crate::lex::*;
use std::{fmt::Display, iter::Peekable};

#[derive(Debug, Clone)]
pub enum Expression {
    Null,
    Atom(ValueType),
    Operation(Token, Vec<Expression>),
    // FunCall(ident | prev_func_call, args)
    FunCall(Box<Expression>, Vec<Expression>),
    // FunCall {
    //     ident: Token,
    //     args:
    // }
    Group(Box<Expression>),
}

impl Default for Expression {
    fn default() -> Self {
        // Self::Atom(Token::Eof)
        Self::Atom(ValueType::Nil)
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Atom(value) => write!(f, "{}", value),
            Expression::Operation(op, exprs) => match exprs.len() {
                2 => write!(f, "({} {} {})", op.parse_output(), exprs[0], exprs[1]),
                1 => write!(f, "({} {})", op.parse_output(), exprs[0]),
                _ => unreachable!(),
            },
            Expression::Group(expr) => write!(f, "(group {})", expr),
            // Expression::FunCall(ident, value_type) => match value_type {
            //     ValueType::Func { args, stmts } => write!(f, "{ident}({:?}) {stmts:?}", args),
            //     _ => unreachable!(),
            // },
            Expression::FunCall(ident, args) => write!(f, "{}({:?})", *ident, args),
            Expression::Null => write!(f, ""),
        }
    }
}

impl Expression {
    pub fn expr_bool_val(&self, stack_frames: &mut StackFrames, stmt: &STMT) -> Result<bool, i32> {
        match self {
            Expression::Atom(value_type) => value_type.bool_val(stack_frames),
            Expression::Operation(_, _) => self.reduce(stack_frames, stmt)?.bool_val(stack_frames),
            Expression::Group(expr) => expr
                .as_ref()
                .reduce(stack_frames, stmt)?
                .bool_val(stack_frames),
            Expression::FunCall(..) => todo!(),
            Expression::Null => unreachable!(),
        }
    }

    pub fn reduce(&self, stack_frames: &mut StackFrames, stmt: &STMT) -> Result<ValueType, i32> {
        match self {
            // Expression::Atom(token) => Ok(token.value_type()),
            Expression::Atom(value) => match value {
                ValueType::Identifier(ref var_name) => {
                    if stmt == &STMT::Var {
                        if stack_frames.get(var_name).is_none() {
                            stack_frames.insert(var_name.clone(), ValueType::Nil);
                        }
                        Ok(value.clone())
                    } else if let Some(val) = stack_frames.get(var_name) {
                        // match val {
                        //     ValueType::Func { .. } => todo!(),
                        //     _ => Ok(val),
                        // }
                        Ok(val)
                    } else {
                        Ok(value.clone())
                    }
                }
                _ => Ok(value.clone()),
            },
            // Expression::Atom(token) => match token {
            //     Token::Identifier(ref var_name) => {
            //         if stmt == &STMT::Var {
            //             if stack_frames.get(var_name).is_none() {
            //                 stack_frames.insert(var_name.clone(), ValueType::Nil);
            //             }
            //             Ok(token.value_type())
            //         } else if let Some(tvt) = stack_frames.get(var_name) {
            //             match tvt {
            //                 ValueType::Func { args, stmts } => {}
            //             }
            //             Ok(tvt.clone())
            //         } else {
            //             Ok(token.value_type())
            //         }
            //     }
            //     _ => Ok(token.value_type()),
            // },
            Expression::Operation(op, exprs) => {
                let mut exprs = exprs.iter();
                match exprs.len() {
                    // We will match all the unary operation in this arm.
                    1 => {
                        let value = exprs.next().unwrap().reduce(stack_frames, stmt)?;
                        match (op, value) {
                            /* This handle the negation of an object.
                             *
                             * As a script language, only 'nil', 'null' and 'false' will be treat as
                             * false, and other object will be treat as true.
                             * */
                            (Token::Negation, token_value) => match token_value {
                                ValueType::Bool(bool) => Ok(ValueType::Bool(!bool)),
                                ValueType::Nil | ValueType::Null => Ok(ValueType::Bool(true)),
                                _ => Ok(ValueType::Bool(false)),
                            },

                            (Token::Minus, ValueType::Int(int)) => Ok(ValueType::Int(-int)),
                            (Token::Minus, ValueType::Float(float)) => Ok(ValueType::Float(-float)),

                            (op, result) => {
                                eprintln!("Illegal unary operation: {op} {result:?}");
                                Err(70)
                            }
                        }
                    }

                    //  We will match the binary operation in this arm.
                    2 => {
                        // handle short-circuit operator
                        if op == &Token::ReservedWord(ReservedWord::Or) {
                            let lhs = exprs.next().unwrap().reduce(stack_frames, stmt)?;
                            if lhs.bool_val(stack_frames)? {
                                return Ok(lhs);
                            }
                            let rhs = exprs.next().unwrap().reduce(stack_frames, stmt)?;
                            if rhs.bool_val(stack_frames)? {
                                return Ok(rhs);
                            }
                            return Ok(ValueType::Bool(false));
                        }
                        if op == &Token::ReservedWord(ReservedWord::And) {
                            if !exprs
                                .next()
                                .unwrap()
                                .reduce(stack_frames, stmt)?
                                .bool_val(stack_frames)?
                            {
                                return Ok(ValueType::Bool(false));
                            }
                            let rhs = exprs.next().unwrap().reduce(stack_frames, stmt)?;
                            if rhs.bool_val(stack_frames)? {
                                return Ok(rhs);
                            } else {
                                return Ok(ValueType::Bool(false));
                            }
                        }

                        // handle normal operator
                        let lhs = match op {
                            Token::Assign => {
                                exprs.next().unwrap().reduce(stack_frames, &STMT::Var)?
                            }
                            _ => exprs.next().unwrap().reduce(stack_frames, stmt)?,
                        };
                        let rhs = exprs.next().unwrap().reduce(stack_frames, &STMT::None)?;
                        match op {
                            Token::Star => match (lhs, rhs) {
                                (ValueType::Int(int1), ValueType::Int(int2)) => {
                                    Ok(ValueType::Int(int1 * int2))
                                }
                                (ValueType::Float(float), ValueType::Int(int))
                                | (ValueType::Int(int), ValueType::Float(float)) => {
                                    Ok(ValueType::Float(float * (int as f64)))
                                }
                                (lhs, rhs) => {
                                    eprintln!(
                                        "Unsupported under the operator {op}: {lhs:?} {rhs:?}"
                                    );
                                    Err(70) // Error code for unsupported binary operation
                                }
                            },
                            Token::Slash => match (lhs, rhs) {
                                (ValueType::Int(int1), ValueType::Int(int2)) => {
                                    if int1 % int2 == 0 {
                                        Ok(ValueType::Int(int1 / int2))
                                    } else {
                                        Ok(ValueType::Float((int1 as f64) / (int2 as f64)))
                                    }
                                }
                                (ValueType::Float(float), ValueType::Int(int)) => {
                                    Ok(ValueType::Float(float / (int as f64)))
                                }
                                (ValueType::Int(int), ValueType::Float(float)) => {
                                    Ok(ValueType::Float((int as f64) / float))
                                }
                                (lhs, rhs) => {
                                    eprintln!(
                                        "Unsupported under the operator {op}: {lhs:?} {rhs:?}"
                                    );
                                    Err(70)
                                }
                            },
                            Token::Plus => match (lhs, rhs) {
                                (ValueType::Int(int1), ValueType::Int(int2)) => {
                                    Ok(ValueType::Int(int1 + int2))
                                }
                                (ValueType::Float(float), ValueType::Int(int))
                                | (ValueType::Int(int), ValueType::Float(float)) => {
                                    Ok(ValueType::Float((int as f64) + float))
                                }
                                (ValueType::String(s1), ValueType::String(s2)) => {
                                    Ok(ValueType::String(s1 + s2.as_str()))
                                }
                                (lhs, rhs) => {
                                    eprintln!(
                                        "Unsupported under the operator {op}: {lhs:?} {rhs:?}"
                                    );
                                    Err(70)
                                }
                            },
                            Token::Minus => match (lhs, rhs) {
                                (ValueType::Int(int1), ValueType::Int(int2)) => {
                                    Ok(ValueType::Int(int1 - int2))
                                }
                                (ValueType::Float(float), ValueType::Int(int)) => {
                                    Ok(ValueType::Float(float - (int as f64)))
                                }
                                (ValueType::Int(int), ValueType::Float(float)) => {
                                    Ok(ValueType::Float((int as f64) - float))
                                }
                                (lhs, rhs) => {
                                    eprintln!(
                                        "Unsupported under the operator {op}: {lhs:?} {rhs:?}"
                                    );
                                    Err(70)
                                }
                            },
                            Token::LessThan => {
                                ValueType::partial_cmp(&lhs, &rhs, stack_frames, &Token::LessThan)
                            }
                            Token::LessThanOrEqual => ValueType::partial_cmp(
                                &lhs,
                                &rhs,
                                stack_frames,
                                &Token::LessThanOrEqual,
                            ),
                            Token::GreaterThan => ValueType::partial_cmp(
                                &lhs,
                                &rhs,
                                stack_frames,
                                &Token::GreaterThan,
                            ),
                            Token::GreaterThanOrEqual => ValueType::partial_cmp(
                                &lhs,
                                &rhs,
                                stack_frames,
                                &Token::GreaterThanOrEqual,
                            ),
                            Token::Equal => {
                                ValueType::partial_cmp(&lhs, &rhs, stack_frames, &Token::Equal)
                            }
                            Token::Inequal => {
                                ValueType::partial_cmp(&lhs, &rhs, stack_frames, &Token::Inequal)
                            }
                            Token::Assign => match (lhs, rhs) {
                                (ValueType::Identifier(ident1), ValueType::Identifier(ident2)) => {
                                    let rhs = stack_frames.get(&ident2);
                                    if rhs.is_none() {
                                        return Err(70);
                                    }
                                    stack_frames
                                        .insert(ident1.clone(), rhs.as_ref().unwrap().clone());
                                    // eprintln!("Unsupported assignment");
                                    // Err(70)
                                    Ok(rhs.unwrap())
                                }
                                (ValueType::Identifier(var_name), rhs) => {
                                    // let var_name = exprs.next().unwrap().get_variable_name()?;
                                    // println!("{var_name}");
                                    match stmt {
                                        STMT::Var => {
                                            stack_frames.insert(var_name.clone(), rhs.clone())
                                        }
                                        _ => stack_frames.modify(&var_name, rhs.clone())?,
                                    }
                                    //     frame.insert(var_name, rhs);
                                    //     Ok(TokenValueType::Null)
                                    Ok(rhs)
                                }
                                _ => {
                                    eprintln!("Unsupported assignment");
                                    Err(70)
                                }
                            },
                            Token::ReservedWord(ReservedWord::Or) => {
                                if lhs.bool_val(stack_frames)? || rhs.bool_val(stack_frames)? {
                                    Ok(ValueType::Bool(true))
                                } else {
                                    Ok(ValueType::Bool(false))
                                }
                            }
                            op => {
                                eprintln!("Illegal binary operation: {lhs:?} {op} {rhs:?}");
                                Err(70) // Error code for illegal binary operation
                            }
                        }
                    }
                    // We don't have ternary and other operation now.
                    // Replaced `unreachable!` with a proper error.
                    n => {
                        eprintln!(
                            "Invalid number of expressions for operation: expected 1 or 2, got {}",
                            n
                        );
                        Err(70) // Error code for wrong number of operands
                    }
                }
            }
            // The recursive call on a group already returns a Result,
            // so we can just return it directly.
            Expression::Group(expr) => expr.reduce(stack_frames, stmt),
            Expression::Null => Err(65),
            Expression::FunCall(ident, args) => {
                // eprintln!("ident: {:?}", ident);
                assert!(matches!(
                    **ident,
                    Expression::Atom(ValueType::Identifier(_)) | Expression::FunCall(_, _)
                ));
                let func = match **ident {
                    // Expression::FunCall(ref fun, args) => (&ident).reduce(stack_frames, stmt)?,
                    Expression::Atom(ValueType::Identifier(ref ident)) => {
                        stack_frames.get(ident).unwrap()
                    }
                    _ => return Err(70),
                };
                // let func = if let Expression::FunCall(ref fun) = **ident {
                //     fun.reduce(stack_frames, stmt)?
                // } else if let Expression::Atom(ValueType::Identifier(ref ident)) = **ident {
                //     stack_frames.get(ident).unwrap()
                // } else {
                //     return Err(70);
                // };
                let args = args
                    .iter()
                    .map(|x| x.reduce(stack_frames, &crate::interpret::STMT::None))
                    .collect::<Result<Vec<_>, _>>()?;
                match func {
                    ValueType::Func { .. } => func.call(stack_frames, &args),
                    ValueType::NativeFunc(f) => Ok(f(args)),
                    _ => panic!("Shouldn't be a function"),
                }
                // func.call(stack_frames, args)
                // Err(1)
                // let func = stack_frames.get()
            }
        }
    }

    pub fn eval(&self, stack_frames: &mut StackFrames, stmt: &STMT) -> Result<(), i32> {
        if let Expression::Atom(ValueType::Identifier(var_name)) = self {
            match stack_frames.get(var_name).unwrap_or(ValueType::Null) {
                ValueType::Int(int) => println!("{int}"),
                ValueType::Float(float) => println!("{float}"),
                ValueType::Bool(bool) => println!("{bool}"),
                ValueType::String(s) => println!("{s}"),
                ValueType::Nil => {
                    eprintln!("Uninitialized variable \'{var_name}\'.");
                    println!("nil");
                    // return Err(70);
                }
                ValueType::Null => {
                    eprintln!("Undefined variable \'{var_name}\'.");
                    return Err(70);
                }
                ValueType::Identifier(_) => unreachable!(),
                ValueType::Func { .. } => println!("<fn {var_name}>"),
                ValueType::NativeFunc(..) => unreachable!(),
            }
            return Ok(());
        }
        match self.reduce(stack_frames, stmt)? {
            ValueType::Int(int) => println!("{int}"),
            ValueType::Float(float) => println!("{float}"),
            ValueType::Bool(bool) => println!("{bool}"),
            ValueType::String(s) => println!("{s}"),
            ValueType::Nil => println!("nil"),
            ValueType::Null => {}
            ValueType::Identifier(var_name) => {
                // println!("{}", frame.get(&var_name).unwrap_or(&TokenValueType::Nil))
                match stack_frames.get(&var_name).unwrap_or(ValueType::Nil) {
                    ValueType::Int(int) => println!("{int}"),
                    ValueType::Float(float) => println!("{float}"),
                    ValueType::Bool(bool) => println!("{bool}"),
                    ValueType::String(s) => println!("{s}"),
                    ValueType::Nil => {
                        eprintln!("Undefined variable \'{var_name}\'.");
                        return Err(70);
                    }
                    ValueType::Null => {}
                    ValueType::Identifier(_) => unreachable!(),
                    ValueType::Func { .. } => unreachable!(),
                    ValueType::NativeFunc(..) => unreachable!(),
                }
            }
            ValueType::Func { .. } => unreachable!(),
            ValueType::NativeFunc(..) => unreachable!(),
        }
        Ok(())
    }
}

pub fn token_parse(file_contents: &str) -> i32 {
    let lexer = tokenizer(file_contents);

    match pratt_parse(&mut lexer.tokens.iter().peekable(), 0) {
        Ok(expressions) => {
            println!("{expressions}");
            0
        }
        Err(_) => 65,
    }
}

pub fn pratt_parse<'a>(
    tokens: &mut Peekable<impl Iterator<Item = &'a Token>>,
    min_bp: u32,
) -> Result<Expression, i32> {
    // println!("next1 {:?}", tokens.peek().unwrap());
    let mut lhs = match tokens.next() {
        None => {
            eprintln!("Token used out(EOF not found)");
            unreachable!()
        }
        Some(token) => match token.kind() {
            TokenKind::Atom => Expression::Atom(token.value_type()),
            TokenKind::LParen => {
                let lhs = Expression::Group(Box::new(pratt_parse(tokens, 0)?));
                if let Some(token) = tokens.next() {
                    if *token == Token::RParen {
                        lhs
                    } else {
                        eprintln!("Parenthesis not found");
                        return Err(5);
                    }
                } else {
                    eprintln!("Parenthesis not found at EOF");
                    return Err(1);
                }
            }
            TokenKind::Minus | TokenKind::Unary => {
                Expression::Operation(token.clone(), vec![pratt_parse(tokens, u32::MAX)?])
            }
            TokenKind::Eol | TokenKind::RParen => return Ok(Expression::Atom(ValueType::Nil)),
            _ => {
                eprintln!("Not support operation {token}");
                return Err(1);
            }
        },
    };
    loop {
        // println!("next 2{:?}", tokens.peek().unwrap());
        let op = match tokens.peek() {
            None => unreachable!(),
            Some(token) => match token.kind() {
                TokenKind::Eol => {
                    tokens.next();
                    // println!("{:?}", tokens.peek());
                    break;
                }
                TokenKind::Eof
                | TokenKind::RParen
                | TokenKind::LBrace
                | TokenKind::RBrace
                | TokenKind::STMT => break,
                TokenKind::LParen => {
                    if matches!(
                        lhs,
                        Expression::Atom(ValueType::Identifier(_)) | Expression::FunCall(_, _)
                    ) {
                        tokens.next();
                        let mut args = Vec::new();
                        while tokens.peek() != Some(&&Token::RParen) {
                            args.push(pratt_parse(tokens, 0)?);
                            if let Some(&&Token::Comma) = tokens.peek() {
                                tokens.next();
                            }
                        }
                        // lhs = Expression::FunCall(ValueType::Func { ident: (), args: () } Box::new(lhs), args);
                        assert_eq!(tokens.next(), Some(&Token::RParen));
                        lhs = Expression::FunCall(Box::new(lhs), args);

                        continue;
                    } else {
                        break;
                    }
                }
                TokenKind::Binary | TokenKind::Minus => *token,
                _ => {
                    eprintln!("Not support binary operation {token} and {lhs}");
                    break;
                    // return Err(2);
                }
            },
        };
        let (l_bp, r_bp) = op.infix_bind_power();
        if l_bp < min_bp {
            break;
        }
        tokens.next();
        // println!("ready for rhs parse: {:?}", tokens.peek().unwrap());
        let rhs = pratt_parse(tokens, r_bp)?;
        // println!("rhs is {rhs:?}");
        lhs = Expression::Operation(op.clone(), vec![lhs, rhs]);
    }
    Ok(lhs)
}
