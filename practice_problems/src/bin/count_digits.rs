use std::io;

fn main () {
    let mut number = String::new();

    io::stdin()
        .read_line(&mut number)
        .expect("Failed to accept number");

    println!("Digits (using str): {}", number.trim().len());
    // str.len() considers the trailing new line character
    // either trim() or do -1 to handle it

    // shadow into int
    let mut number: i32 = number.trim().parse()
        .expect("Could not parse into int");
    
    let mut count: i32 = 0;

    while number % 10 != 0 {
        number = number / 10;
        count = count + 1;
    }

    println!("Digits (using int): {count}");
}
