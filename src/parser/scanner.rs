#[derive(Debug)]
pub struct Scanner<'a> {
    tokens: Vec<&'a str>,
    pos: usize,
}

impl<'a> From<&'a str> for Scanner<'a> {
    fn from(string: &'a str) -> Self {
        let tokens: Vec<&'a str> = string.split_whitespace().collect();
        Self { tokens, pos: 0 }
    }
}

impl<'a> Scanner<'a> {
    /// 現在のトークンを取得します。
    pub fn peek(&self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            //トークンにパース
            let token = match self.tokens[self.pos] {
                "+" => Token::Add,
                "-" => Token::Sub,
                "*" => Token::Mul,
                "/" => Token::Div,
                "(" | ")" => Token::Paren,
                i @ _ => Token::Int(i.parse().unwrap()),
            };
            Some(token)
        } else {
            None
        }
    }
    /// 今のトークンを取り出して次に進めます。
    pub fn take(&mut self) -> Option<Token> {
        let item = self.peek();
        self.pos += 1;
        item
    }
    /// 取り出そうとしている型が今のトークンと一致しているか確認します。一致しなかった時、または今のトークンがなかった時falseを返します。
    pub fn is_match(&self, t: Token) -> bool {
        if let Some(token) = self.peek() {
            t == token
        } else {
            false
        }
    }
}

/// 字句解析用のトークン。
#[derive(PartialEq, Debug)]
pub enum Token {
    Add,
    Sub,
    Mul,
    Div,
    Paren,
    Int(i32),
}
