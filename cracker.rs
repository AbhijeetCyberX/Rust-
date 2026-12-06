// Import the Digest trait and Sha1 struct from the external `sha1` crate
use sha1::{Digest, Sha1};

// Import standard library modules for CLI args, error handling, and file reading
use std::{
    env,                   // To read command-line arguments
    error::Error,          // Trait for generic error handling
    fs::File,              // To open files from the filesystem
    io::{BufRead, BufReader}, // To read files efficiently line-by-line
};

// Define a constant for the exact character length of a valid SHA-1 hex string
const SHA1_HEX_STRING_LENGTH: usize = 40;

// Main entry point returning a Result so we can use the `?` operator for errors
fn main() -> Result<(), Box<dyn Error>> {
    // Collect all command-line arguments passed to the program into a Vector of Strings
    let args: Vec<String> = env::args().collect();

    // Check if the user provided the exact 2 arguments needed (program name + 2 args = 3)
    if args.len() != 3 {
        // Print usage instructions if the argument count is wrong
        println!("Usage:");
        println!("sha1_cracker: <wordlist.txt> <sha1_hash>");
        // Exit the program cleanly
        return Ok(());
    }

    // Get the 2nd argument (the target hash), remove whitespace, and convert to lowercase
    let hash_to_crack = args[2].trim().to_lowercase();
    
    // Validate that the provided hash is exactly 40 characters long
    if hash_to_crack.len() != SHA1_HEX_STRING_LENGTH {
        // Return a custom error message and exit if the length is invalid
        return Err("sha1 hash is not valid".into());
    }

    // Open the wordlist file specified in the 1st argument (returns an error if file not found)
    let wordlist_file = File::open(&args[1])?;
    
    // Wrap the file in a BufReader to read it line-by-line without loading the whole file into RAM
    let reader = BufReader::new(&wordlist_file);

    // Loop through every line in the wordlist file
    for line in reader.lines() {
        // Unwrap the line result (propagating any file reading errors with `?`)
        let line = line?;
        // Remove leading/trailing whitespace or newline characters from the password guess
        let common_password = line.trim();

        // Create a new SHA-1 hasher instance
        let mut hasher = Sha1::new();
        // Feed the bytes of the current password guess into the hasher
        hasher.update(common_password.as_bytes());
        // Finalize the hash computation and convert the raw bytes into a 40-char hex string
        let result = hex::encode(hasher.finalize());

        // Compare the target hash with our newly computed hash
        if hash_to_crack == result {
            // If they match, print the cracked password to the console
            println!("Password found: {}", common_password);
            // Exit the program immediately since our job is done
            return Ok(());
        }
    }

    // If the loop finishes without finding a match, notify the user
    println!("Password not found in wordlist :(");

    // Return Ok to indicate the program finished without system errors
    Ok(())
}
