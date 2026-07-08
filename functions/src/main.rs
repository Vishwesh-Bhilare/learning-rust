use std::io;

fn main() {
    println!("Hello, world!");

    another_function();
    third_function(5, "abc");
    
    let mut text = String::new();

    io::stdin()
        .read_line(&mut text)
        .expect("Failed to get a string");

    forth_function(text);
}

fn another_function() {
    println!("Print from second");
}

fn third_function(x: u32, y: &str) {        // rust literals expect a &str data type, instead of normal String
    println!("From third, x = {x}\ny = {y}");
}

fn forth_function(text: String) {
    println!("Text is: {text}");
}
