/// 抽象構文木ノード
#[derive(Debug)]
pub enum Expr {
    Int(i32),
    Binary {
        op: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

/// 演算子
#[derive(Debug)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}
