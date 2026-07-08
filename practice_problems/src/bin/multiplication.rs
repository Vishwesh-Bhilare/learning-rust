use std::io;

fn main() {
    let mut number = String::new();

    io::stdin()
        .read_line(&mut number)
        .expect("Failed to input number!");

    // shadow to int
    let number: i32 = number.trim().parse()
        .expect("Failed to parse number");

    for i in 1..11 {        // excluding last number
        println!("{number} x {i} = {}", number * i);
    }
}
