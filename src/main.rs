use std::io;

fn main() {
    println!("Hello, world!");
    // let input = String::new();
    // io::stdin().read_line(&mut input).expect("Failed to read line");

    let sum = add(5, 7);
    println!("The sum of 5 and 7 is: {}", sum);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}