fn main() {
    let text = "8 / 4";
    let result = rd_parse::evaluate(text);
    println!("{text} = {result}");
}
