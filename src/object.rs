use crate::interpret::Statements;
use crate::lex::ValueType;

pub(crate) trait Object {
    fn value(&self) -> ValueType;

    fn call(&self) -> Self;

    fn repr(&self) -> String;

    fn get_class(&self) -> String;
}

struct Int {
    val: i64,
}

impl Object for Int {
    fn value(&self) -> ValueType {
        ValueType::Int(self.val)
    }

    fn call(&self) -> Self {
        panic!("Type Int can not be called");
    }

    fn repr(&self) -> String {
        self.val.to_string()
    }

    fn get_class(&self) -> String {
        "Int".to_string()
    }
}

struct Str {
    val: String,
}

impl Object for Str {
    fn value(&self) -> ValueType {
        ValueType::String(self.val.clone())
    }

    fn call(&self) -> Self {
        panic!("Type Str can not be called");
    }

    fn repr(&self) -> String {
        self.val.clone()
    }

    fn get_class(&self) -> String {
        "Str".to_string()
    }
}

struct Bool {
    val: bool,
}

impl Object for Bool {
    fn value(&self) -> ValueType {
        ValueType::Bool(self.val)
    }

    fn call(&self) -> Self {
        panic!("Type Bool can not be called");
    }

    fn repr(&self) -> String {
        self.val.to_string()
    }

    fn get_class(&self) -> String {
        "Bool".to_string()
    }
}

struct Float {
    val: f64,
}

impl Object for Float {
    fn value(&self) -> ValueType {
        ValueType::Float(self.val)
    }

    fn call(&self) -> Self {
        panic!("Type Float can not be called");
    }

    fn repr(&self) -> String {
        self.val.to_string()
    }

    fn get_class(&self) -> String {
        "Float".to_string()
    }
}

struct Identifier {
    val: String,
}

impl Object for Identifier {
    fn value(&self) -> ValueType {
        ValueType::Identifier(self.val.clone())
    }

    fn call(&self) -> Self {
        panic!("Type Identifier can not be called");
    }

    fn repr(&self) -> String {
        self.val.clone()
    }

    fn get_class(&self) -> String {
        "Identifier".to_string()
    }
}

struct Nil {}

impl Object for Nil {
    fn value(&self) -> ValueType {
        ValueType::Nil
    }

    fn call(&self) -> Self {
        panic!("Type Nil can not be called");
    }

    fn repr(&self) -> String {
        "nil".to_string()
    }

    fn get_class(&self) -> String {
        "Nil".to_string()
    }
}

struct Null {}

impl Object for Null {
    fn value(&self) -> ValueType {
        ValueType::Null
    }

    fn call(&self) -> Self {
        panic!("Type Null can not be called");
    }

    fn repr(&self) -> String {
        "null".to_string()
    }

    fn get_class(&self) -> String {
        "Null".to_string()
    }
}

struct Function {
    name: String,
    params: Vec<Identifier>,
    body: Statements,
}
