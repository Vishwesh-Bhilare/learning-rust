// simple calculator
use std::io;

fn main() {
    let mut num1 = String::new();
    let mut num2 = String::new();
    let mut choice = String::new();

    println!("1. Addition\n2. Substraction\n3. Multiply\n4. Divide\n5. Exit");

    io::stdin()
        .read_line(&mut choice)
        .expect("Didnt get a valid number!");

    let choice: i32 = choice.trim().parse()
        .expect("Failed to parse choice");

    // consider the exit condition
    if choice == 5 {
        std::process::exit(1);
    }

    println!("Enter the first number: ");
    io::stdin()
        .read_line(&mut num1)
        .expect("Accepting number 1 failed");

    println!("Enter the second number: ");
    io::stdin()
        .read_line(&mut num2)
        .expect("Accepting number 2 failed");

    // shadow numbers into int
    let num1: i32 = num1.trim().parse()
        .expect("Failed to parse num1");

    let num2: i32 = num2.trim().parse()
        .expect("Failed to parse num2");

    // call the appropriate fucntion
    if choice == 1 {
        println!("Addition: {}", addition(num1, num2));
    } else if choice == 2 {
        println!("Substraction: {}", substract(num1, num2));
    } else if choice == 3 {
        println!("Multiplication: {}", multiply(num1, num2));
    } else if choice == 4 {
        println!("Division: {}", divide (num1, num2));
    } else {
        println!("Non-valid choice entered!");
    }
}

fn addition(x: i32, y: i32) -> i32 {
    x + y
}

fn substract (x: i32, y: i32) -> i32 {
    x - y
}

fn multiply (x: i32, y: i32) -> i32 {
    x * y
}

fn divide (x: i32, y: i32) -> i32 {
    x / y
}
