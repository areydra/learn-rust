// Topic 09: Comments in Rust
//
// Comments are essential for documenting code and making it understandable.
// Rust has several types of comments for different purposes.

fn main() {
    println!("=== Comments in Rust ===\n");

    // ===== LINE COMMENTS =====

    println!("--- Line Comments ---");

    // This is a line comment
    // It starts with two slashes and continues to the end of the line
    println!("Line comments use //");

    let x = 5; // Comments can also go at the end of lines

    // You can have multiple line comments
    // one after another
    // to create a comment block
    println!("x = {}", x);

    // ===== BLOCK COMMENTS =====

    println!("\n--- Block Comments ---");

    /* This is a block comment.
       It can span multiple lines.
       Block comments start with /* and end with */
    */

    println!("Block comments use /* */");

    /* Block comments can also be on one line */
    let y = 10;

    /*
     * Some people like to format block comments
     * with asterisks on each line
     * for better visual structure
     */
    println!("y = {}", y);

    // Block comments can be nested (unlike many languages!)
    /* This is the outer comment
       /* This is a nested comment */
       Back to outer comment
    */

    // ===== DOCUMENTATION COMMENTS =====

    println!("\n--- Documentation Comments ---");

    // Documentation comments use three slashes: ///
    // They support Markdown formatting
    // Used for documenting items (functions, structs, etc.)

    // Example of documented function (see below main)
    let sum = add_numbers(5, 3);
    println!("5 + 3 = {}", sum);

    let greeting = greet("Alice");
    println!("{}", greeting);

    // ===== MODULE/CRATE DOCUMENTATION =====

    println!("\n--- Module Documentation ---");

    // For documenting modules or crates, use //!
    // These go at the top of the file (see very top)

    println!("Module-level docs use //! at the file start");

    // ===== WHEN TO COMMENT =====

    println!("\n--- When to Comment ---");

    // Good: Explain WHY, not WHAT
    // Bad:  let x = 5; // Set x to 5 (obvious from code!)
    // Good: let retry_limit = 5; // Retry 5 times before giving up

    // Comment to explain non-obvious logic
    let temperature_c = 20;
    // Convert Celsius to Fahrenheit using the formula: F = C * 9/5 + 32
    let temperature_f = temperature_c * 9 / 5 + 32;
    println!("{}°C = {}°F", temperature_c, temperature_f);

    // Comment to explain workarounds or fixes
    // Adding small delay to prevent rate limiting from API
    let delay_ms = 100;
    println!("Delay: {}ms", delay_ms);

    // ===== COMMENTING OUT CODE =====

    println!("\n--- Commenting Out Code ---");

    // You can temporarily disable code by commenting it out
    let active = 42;
    // let disabled = 100;  // This line won't execute

    println!("Active: {}", active);
    // println!("Disabled: {}", disabled);  // This would error

    // For multiple lines, block comments are handy:
    /*
    let temp1 = 1;
    let temp2 = 2;
    let temp3 = 3;
    */

    // ===== TODO COMMENTS =====

    println!("\n--- TODO and FIXME Comments ---");

    // TODO: Implement error handling here
    // FIXME: This calculation might overflow for large numbers
    // HACK: Temporary workaround until API is fixed
    // NOTE: This behavior is intentional
    // SAFETY: Unsafe code explained

    println!("Special comment markers help track issues");

    // ===== COMMENT STYLE GUIDELINES =====

    println!("\n--- Comment Style ---");

    // 1. Keep comments up-to-date with code
    let max_users = 100; // Updated from 50 to 100 on 2024-01-01

    // 2. Use proper grammar and punctuation
    // This is a well-formatted comment with proper punctuation.

    // 3. Add space after // for readability
    //This is harder to read
    // This is easier to read

    // 4. Comments should add value, not state the obvious
    // Bad:  let count = 0; // Initialize count to zero
    // Good: let count = 0; // Track number of successful retries

    // ===== EXAMPLES IN COMMENTS =====

    println!("\n--- Examples in Comments ---");

    // You can include examples in comments:
    // Example: calculate_total(100, 0.08) returns 108.0
    let total = calculate_total(100.0, 0.08);
    println!("Total with tax: ${:.2}", total);

    // ===== MULTI-LINE DOCUMENTATION =====

    println!("\n--- Multi-line Documentation ---");

    // See the example of multiply_numbers function below
    let product = multiply_numbers(4, 7);
    println!("Product: {}", product);

    println!("\n=== Best Practices ===");
    println!("1. Use // for line comments");
    println!("2. Use /// for documentation comments");
    println!("3. Use //! for module/crate documentation");
    println!("4. Explain WHY, not WHAT");
    println!("5. Keep comments up-to-date");
    println!("6. Use TODO, FIXME for tracking");
    println!("7. Make code self-documenting when possible");

    println!("\n=== End of Comments Tutorial ===");
}

/// Adds two numbers together and returns the result.
///
/// # Arguments
///
/// * `a` - The first number to add
/// * `b` - The second number to add
///
/// # Examples
///
/// ```
/// let result = add_numbers(2, 3);
/// assert_eq!(result, 5);
/// ```
fn add_numbers(a: i32, b: i32) -> i32 {
    a + b
}

/// Generates a greeting message for the given name.
///
/// # Arguments
///
/// * `name` - The name to greet
///
/// # Returns
///
/// A String containing the greeting message
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

// Helper function to calculate total with tax
fn calculate_total(price: f64, tax_rate: f64) -> f64 {
    price + (price * tax_rate)
}

/// Multiplies two numbers together.
///
/// This function takes two integers and returns their product.
///
/// # Arguments
///
/// * `a` - The first number
/// * `b` - The second number
///
/// # Returns
///
/// The product of `a` and `b`
///
/// # Examples
///
/// ```
/// let result = multiply_numbers(3, 4);
/// assert_eq!(result, 12);
/// ```
fn multiply_numbers(a: i32, b: i32) -> i32 {
    a * b
}

/*
 * This is an example of a well-formatted
 * multi-line block comment.
 *
 * Each line starts with an asterisk
 * for visual consistency.
 */

/// This struct demonstrates documentation
///
/// It shows how to document types, not just functions
struct Example {
    /// The value field stores an integer
    value: i32,
}

// TODO: Add more advanced comment examples
// FIXME: Update examples when Rust doc features change
// NOTE: Comments are for humans, not the compiler
