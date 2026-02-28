// Exercise 03: Functions
//
// Practice defining and calling functions.

fn main() {
    println!("=== Functions Exercises ===\n");

    // Exercise 1: Simple function
    println!("--- Exercise 1: No Parameters ---");
    // TODO: Create function print_hello() that prints "Hello from function!"
    // Call it

    // YOUR CODE HERE

    // Exercise 2: Function with parameters
    println!("\n--- Exercise 2: Parameters ---");
    // TODO: Create function greet(name: &str) that prints "Hello, {name}!"
    // Call it with your name

    // YOUR CODE HERE

    // Exercise 3: Function with return value
    println!("\n--- Exercise 3: Return Value ---");
    // TODO: Create function square(x: i32) -> i32 that returns x squared
    // Call it with 5 and print result

    // YOUR CODE HERE

    // Exercise 4: Multiple parameters
    println!("\n--- Exercise 4: Multiple Params ---");
    // TODO: Create function calc_area(width: f64, height: f64) -> f64
    // Returns area of rectangle
    // Test with 5.0 and 3.0

    // YOUR CODE HERE

    // Exercise 5: Early return
    println!("\n--- Exercise 5: Early Return ---");
    // TODO: Create function is_positive(x: i32) -> bool
    // Returns true if x > 0, false otherwise
    // Use early return with if

    // YOUR CODE HERE

    // Exercise 6: Returning tuples
    println!("\n--- Exercise 6: Return Tuple ---");
    // TODO: Create function swap(a: i32, b: i32) -> (i32, i32)
    // Returns (b, a)
    // Test with (1, 2)

    // YOUR CODE HERE

    // Exercise 7: Expression vs statement
    println!("\n--- Exercise 7: Expressions ---");
    // TODO: Create function double_or_zero(x: i32) -> i32
    // If x > 0, return x * 2 (as expression, no semicolon)
    // Otherwise return 0
    // Test with 5 and -5

    // YOUR CODE HERE

    // Challenge: FizzBuzz function
    println!("\n--- Challenge: FizzBuzz ---");
    // TODO: Create function fizzbuzz(n: i32) -> String
    // If n divisible by 15, return "FizzBuzz"
    // If divisible by 3, return "Fizz"
    // If divisible by 5, return "Buzz"
    // Otherwise return n as string
    // Test with numbers 1-15

    // YOUR CODE HERE

    println!("\n=== Exercises Complete! ===");
}
