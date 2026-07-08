// program to classify a number as even or odd

use std::io;

fn main() {
    let mut number = String::new();

    io::stdin()
        .read_line(&mut number)
        .expect("Failed to get a number");

    // shadow to int
    let number: i32 = number.trim().parse()
        .expect("Failed to parse");

    println!("Number is: {number}");

    if number % 2 == 0 {
        println!("The number is even!");
    } else {
        println!("The number is odd!");
    }
}
