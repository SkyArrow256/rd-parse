use crate::node::Expr;
use crate::node::Operator;

pub fn apply(ast: Expr) -> i32 {
    match ast {
        Expr::Int(i) => i,
        Expr::Binary { op, left, right } => match op {
            Operator::Add => apply(*left) + apply(*right),
            Operator::Sub => apply(*left) - apply(*right),
            Operator::Mul => apply(*left) * apply(*right),
            Operator::Div => apply(*left) / apply(*right),
        },
    }
}
