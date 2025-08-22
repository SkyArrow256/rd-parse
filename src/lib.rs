mod evaluator;
mod node;
mod parser;
use parser::Parser;

pub fn evaluate(text: &str) -> i32 {
    let ast = Parser::new(text).run();
    evaluator::apply(ast)
}
