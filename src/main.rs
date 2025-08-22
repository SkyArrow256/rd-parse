use std::io::{self, Write};

fn main() {
    let mut text = String::new();
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        text.clear();
        io::stdin().read_line(&mut text).unwrap();
        println!("\x1b[1m{}\x1b[0m", rd_parse::evaluate(&text));
    }
}