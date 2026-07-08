use std::io;        // '::' is used to access stuff inside stuff
use rand::RngExt;
use std::cmp::Ordering;     // used for comparing values

fn main() {
    //println!("Hello, world!");
    println!("Welcome to the guessing game!");
    
    loop {
        println!("\n\nGuess a number between  1-100 ('quit' to exit the program)");

        let mut rng = rand::rng();
        let secret_number = rng.random_range(1..=100);

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)      // read the line into 'guess' - appends the string
            .expect("Failed to get a value");       // error handling
        
        // quit condition
        if guess.to_lowercase().trim() == "quit" {
            break;
        }

        // shadowing guess var into int
        let guess: u32 = guess.trim().parse()
            .expect("Enter a valid nummber");

        println!("The secret no. is: {secret_number}");
        println!("Your guess is: {guess}"); 


        if guess == secret_number {
            println!("Correct guess!");
        } else if guess < secret_number {
            println!("Guessed too low!");
        } else {
            println!("Guessed too high!");
        }

        // OR using the cmp enum

        match guess.cmp(&secret_number)  {
            Ordering::Less => println!("Guessed too low!"),
            Ordering::Greater => println!("Guesssed too high!"),
            Ordering::Equal => println!("Correct guess!"),
        }
    }

    println!("\n\nThanks for playing!");
}
