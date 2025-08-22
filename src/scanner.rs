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
    /// 現在の値を取り出します
    pub fn peek(&self) -> Option<&str> {
        if self.pos < self.tokens.len() {
            Some(self.tokens[self.pos])
        } else {
            None
        }
    }
    /// 次の値を取り出します
    pub fn next(&mut self) -> Option<&str> {
        self.pos += 1;
        self.peek()
    }
}
