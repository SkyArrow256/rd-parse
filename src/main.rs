fn main() {
    let text = "( 4 + 4 ) * 2";
    let mut eval = rd_parse::Evaluate::new(text);
    let result = eval.run();
    println!("{text} = {result}");
}
