mod scanner;
use scanner::{Scanner, Token};

use crate::node::{Expr, Operator};

pub struct Parser<'a> {
    sc: Scanner<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            sc: Scanner::from(text),
        }
    }
    pub fn run(&mut self) -> Expr {
        self.expr()
    }
    fn expr(&mut self) -> Expr {
        let mut expr = self.term();
        while self.sc.is_match(Token::Add) || self.sc.is_match(Token::Sub) {
            match self.sc.take().unwrap() {
                Token::Add => {
                    expr = Expr::Binary {
                        op: Operator::Add,
                        left: Box::new(expr),
                        right: Box::new(self.term()),
                    };
                }
                Token::Sub => {
                    expr = Expr::Binary {
                        op: Operator::Sub,
                        left: Box::new(expr),
                        right: Box::new(self.term()),
                    };
                }
                _ => (),
            }
        }
        expr
    }
    fn term(&mut self) -> Expr {
        let mut term = self.factor();
        while self.sc.is_match(Token::Mul) || self.sc.is_match(Token::Div) {
            match self.sc.take().unwrap() {
                Token::Mul => {
                    term = Expr::Binary {
                        op: Operator::Mul,
                        left: Box::new(term),
                        right: Box::new(self.factor()),
                    };
                }
                Token::Div => {
                    term = Expr::Binary {
                        op: Operator::Div,
                        left: Box::new(term),
                        right: Box::new(self.factor()),
                    };
                }
                _ => (),
            }
        }
        term
    }
    fn factor(&mut self) -> Expr {
        if let Some(token) = self.sc.peek()
            && token == Token::Paren
        {
            self.sc.take();
            let factor = self.expr();
            self.sc.take();
            return factor;
        }
        self.number()
    }
    fn number(&mut self) -> Expr {
        if let Some(Token::Int(i)) = self.sc.take() {
            Expr::Int(i)
        } else {
            panic!("TypeError");
        }
    }
}
