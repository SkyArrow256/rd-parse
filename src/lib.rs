mod scanner;
use scanner::Scanner;

pub fn evaluate(text: &str) -> String {
	let mut sc = Scanner::from(text);

	let r;
	let num1: i32 = sc.peek().parse().unwrap();
	let op = sc.next().chars().next().unwrap();
	let num2: i32 = sc.next().parse().unwrap();

	match op {
		'+' => r = num1 + num2,
		'-' => r = num1 - num2,
		'*' => r = num1 * num2,
		'/' => r = num1 / num2,
		_ => panic!(),
	}

	r.to_string()
}