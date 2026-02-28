// Exercise 04: Ownership
//
// Practice Rust's ownership rules.

fn main() {
    println!("=== Ownership Exercises ===\n");

    // Exercise 1: Move semantics
    println!("--- Exercise 1: Move ---");
    // TODO: Create String s1 with value "hello"
    // Move it to s2
    // Try to print s2 (should work)
    // Uncomment line below to see error:
    // println!("{}", s1); // Error: value moved

    // YOUR CODE HERE

    // Exercise 2: Clone
    println!("\n--- Exercise 2: Clone ---");
    // TODO: Create String s1
    // Clone it to s2
    // Print both (should work!)

    // YOUR CODE HERE

    // Exercise 3: Copy types
    println!("\n--- Exercise 3: Copy Types ---");
    // TODO: Create i32 variable x = 5
    // Assign to y
    // Print both (both should work, integers implement Copy)

    // YOUR CODE HERE

    // Exercise 4: Ownership and functions
    println!("\n--- Exercise 4: Functions ---");
    // TODO: Create function takes_ownership(s: String)
    // Create String, pass to function
    // Try to use string after (won't work!)

    // YOUR CODE HERE

    // Exercise 5: Returning ownership
    println!("\n--- Exercise 5: Return Ownership ---");
    // TODO: Create function gives_ownership() -> String
    // Returns a new String
    // Call it and store result

    // YOUR CODE HERE

    // Exercise 6: Taking and returning
    println!("\n--- Exercise 6: Take and Give Back ---");
    // TODO: Create function takes_and_gives(s: String) -> String
    // Just returns the string back
    // Use it to keep using the same string

    // YOUR CODE HERE

    // Challenge: String processor
    println!("\n--- Challenge ---");
    // TODO: Create function process_string(s: String) -> (String, usize)
    // Returns the string and its length
    // This way caller gets ownership back plus info

    // YOUR CODE HERE

    println!("\n=== Exercises Complete! ===");
}
