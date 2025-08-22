mod scanner;
use scanner::Scanner;

pub struct Evaluate<'a> {
    sc: Scanner<'a>,
}

impl<'a> Evaluate<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            sc: Scanner::from(text),
        }
    }
    pub fn run(&mut self) -> i32 {
        self.expr()
    }
    fn expr(&mut self) -> i32 {
        let mut x = self.term();
        while let Some(token) = self.sc.peek() {
            match token {
                "+" => {
                    self.sc.next();
                    x += self.term();
                }
                "-" => {
                    self.sc.next();
                    x -= self.term();
                }
                _ => return x,
            }
        }
        x
    }
    fn term(&mut self) -> i32 {
        let mut x = self.factor();
        while let Some(token) = self.sc.peek() {
            match token {
                "*" => {
                    self.sc.next();
                    x *= self.factor();
                }
                "/" => {
                    self.sc.next();
                    x /= self.factor();
                }
                _ => return x,
            }
        }
        x
    }
    fn factor(&mut self) -> i32 {
        if self.sc.peek().unwrap() == "(" {
            self.sc.next();
            let r = self.expr();
            if self.sc.peek().unwrap() == ")" {
                self.sc.next();
            }
            return r;
        }
        self.number()
    }
    fn number(&mut self) -> i32 {
        let r = self.sc.peek().unwrap().parse().unwrap();
        self.sc.next();
        r
    }
}
