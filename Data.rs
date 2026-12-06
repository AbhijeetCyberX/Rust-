use std::io;

fn main() {
    // 1. Ask for name
    println!("Enter your name: ");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read line");
    // .trim() removes the 'Enter' newline so it prints cleanly
    let name = name.trim(); 

    // 2. Ask for age separately (FIX for Bug #1 & #2)
    println!("Enter your age: ");
    let mut age_input = String::new();
    io::stdin().read_line(&mut age_input).expect("Failed to read line");
    // Changed '_age' to 'age' and used 'age_input' instead of missing 'input'
    let age: i32 = age_input.trim().parse().expect("Please enter a valid number!");

    // -- Examples of other Data types in Rust --
    // Added space between 'let' and '_price' (FIX for Bug #3)
    let _price: f64 = 19.99; // Floating point number
    let _is_active: bool = true; // Boolean value
    // Added '_' before 'letter' to silence unused variable warning
    let _letter: char = 'A'; // Character
    let _string: String = String::from("Creating programs using Rust!"); // String type

    // 3. Conditions in Rust (FIX for Bug #4 & #5)
    println!("Hello, {}!", name);
    
    if age >= 18 { // Changed '<' to '>=' because 18+ is an adult
        println!("You are an adult.");
    } else if age >= 13 && age < 18 {
        println!("You are a minor.");
    } else {
        // Added missing semicolon ';' at the end of println!
        println!("You are able to learn the Rust programming language.");
    }
}