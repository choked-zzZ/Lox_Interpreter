struct AST {
    data: i32,
    left: Option<Box<AST>>,
    right: Option<Box<AST>>,
}
