// Topic 07: Constants in Rust
//
// Constants are values that are bound to a name and are not allowed to change.
// They are similar to immutable variables, but with important differences.

// Constants can be declared in the global scope
const MAX_POINTS: u32 = 100_000;
const PI: f64 = 3.14159265359;
const APP_NAME: &str = "RustApp";

fn main() {
    println!("=== Constants in Rust ===\n");

    // ===== DECLARING CONSTANTS =====

    println!("--- Declaring Constants ---");

    // Constants use 'const' keyword instead of 'let'
    // Must use SCREAMING_SNAKE_CASE naming convention
    // Type MUST be annotated
    const MINUTES_IN_HOUR: u32 = 60;
    const HOURS_IN_DAY: u32 = 24;

    println!("Minutes in hour: {}", MINUTES_IN_HOUR);
    println!("Hours in day: {}", HOURS_IN_DAY);

    // ===== CONSTANTS VS IMMUTABLE VARIABLES =====

    println!("\n--- Constants vs Immutable Variables ---");

    // Immutable variable
    let immutable_var = 42;
    println!("Immutable variable: {}", immutable_var);

    // Constant
    const CONSTANT_VALUE: i32 = 42;
    println!("Constant: {}", CONSTANT_VALUE);

    println!("\nKey Differences:");
    println!("1. Constants use 'const', variables use 'let'");
    println!("2. Type must be annotated for constants");
    println!("3. Constants can be declared in any scope, including global");
    println!("4. Constants can only be set to constant expressions, not runtime values");
    println!("5. Constants cannot use 'mut'");
    println!("6. Constants are inlined at compile time");

    // ===== CONSTANT EXPRESSIONS =====

    println!("\n--- Constant Expressions ---");

    // Constants must be set to constant expressions (compile-time values)
    const SECONDS_IN_MINUTE: u32 = 60;
    const MINUTES_IN_HOUR_CONST: u32 = 60;
    const SECONDS_IN_HOUR: u32 = SECONDS_IN_MINUTE * MINUTES_IN_HOUR_CONST;

    println!("Seconds in hour: {}", SECONDS_IN_HOUR);

    // This is allowed (compile-time computation)
    const MAX_SCORE: u32 = 100 * 1000;
    println!("Max score: {}", MAX_SCORE);

    // This would NOT work (runtime value):
    // const RUNTIME_VALUE: u32 = get_value(); // Error!

    // ===== GLOBAL CONSTANTS =====

    println!("\n--- Global Constants ---");

    // Can access constants declared at module level
    println!("Max points (global): {}", MAX_POINTS);
    println!("Pi (global): {}", PI);
    println!("App name (global): {}", APP_NAME);

    // Global constants are accessible anywhere in the module
    use_global_constants();

    // ===== SCOPE OF CONSTANTS =====

    println!("\n--- Constant Scope ---");

    const OUTER: i32 = 1;

    {
        const INNER: i32 = 2;
        println!("Inner scope - OUTER: {}, INNER: {}", OUTER, INNER);
    }

    println!("Outer scope - OUTER: {}", OUTER);
    // println!("INNER: {}", INNER); // Error: INNER not in scope

    // ===== SHADOWING CONSTANTS =====

    println!("\n--- Shadowing Constants ---");

    const VALUE: i32 = 5;
    println!("Original VALUE: {}", VALUE);

    {
        const VALUE: i32 = 10;  // Shadows the outer constant in this scope
        println!("Shadowed VALUE: {}", VALUE);
    }

    println!("Back to original VALUE: {}", VALUE);

    // ===== NAMING CONVENTION =====

    println!("\n--- Naming Convention ---");

    // SCREAMING_SNAKE_CASE is mandatory for constants
    const THIS_IS_CORRECT: i32 = 1;
    println!("Correct naming: THIS_IS_CORRECT = {}", THIS_IS_CORRECT);

    // These would work but violate conventions:
    // const NotRecommended: i32 = 2;  // Not screaming snake case
    // const also_not_recommended: i32 = 3;  // lowercase

    // ===== COMMON USE CASES =====

    println!("\n--- Common Use Cases ---");

    // 1. Mathematical constants
    const E: f64 = 2.71828;
    println!("Euler's number: {}", E);

    // 2. Configuration values
    const MAX_CONNECTIONS: usize = 1000;
    const TIMEOUT_SECONDS: u64 = 30;
    println!("Max connections: {}", MAX_CONNECTIONS);
    println!("Timeout: {} seconds", TIMEOUT_SECONDS);

    // 3. Magic numbers (give meaning to literals)
    const HTTP_OK: u16 = 200;
    const HTTP_NOT_FOUND: u16 = 404;
    const HTTP_SERVER_ERROR: u16 = 500;

    let status = HTTP_OK;
    println!("HTTP Status: {}", status);

    // 4. Size limits
    const MAX_USERNAME_LENGTH: usize = 50;
    const MIN_PASSWORD_LENGTH: usize = 8;
    println!("Max username length: {}", MAX_USERNAME_LENGTH);
    println!("Min password length: {}", MIN_PASSWORD_LENGTH);

    // ===== USING CONSTANTS IN EXPRESSIONS =====

    println!("\n--- Using Constants ---");

    const BASE_PRICE: f64 = 100.0;
    const TAX_RATE: f64 = 0.08;

    let price = BASE_PRICE;
    let tax = price * TAX_RATE;
    let total = price + tax;

    println!("Base price: ${:.2}", BASE_PRICE);
    println!("Tax rate: {:.0}%", TAX_RATE * 100.0);
    println!("Total: ${:.2}", total);

    // ===== ARRAY SIZES =====

    println!("\n--- Constants for Array Sizes ---");

    // Constants can be used to define array sizes
    const ARRAY_SIZE: usize = 5;
    let array: [i32; ARRAY_SIZE] = [1, 2, 3, 4, 5];

    println!("Array of size {}: {:?}", ARRAY_SIZE, array);

    // This is very useful for fixed-size buffers
    const BUFFER_SIZE: usize = 1024;
    let buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
    println!("Buffer of size {}: initialized", BUFFER_SIZE);

    // ===== TYPE ANNOTATIONS REQUIRED =====

    println!("\n--- Type Annotations ---");

    // Constants MUST have type annotations
    const WITH_TYPE: i32 = 42;
    println!("With type annotation: {}", WITH_TYPE);

    // This would not compile:
    // const WITHOUT_TYPE = 42; // Error: missing type annotation

    // Even when it seems obvious
    const EXPLICIT_STRING: &str = "hello";
    const EXPLICIT_BOOL: bool = true;
    const EXPLICIT_FLOAT: f64 = 3.14;

    println!("String const: {}", EXPLICIT_STRING);
    println!("Bool const: {}", EXPLICIT_BOOL);
    println!("Float const: {}", EXPLICIT_FLOAT);

    // ===== STATIC VS CONST =====

    println!("\n--- Const vs Static (Preview) ---");

    // const: value is inlined at each use
    // static: value has a fixed memory address

    const CONST_VALUE: i32 = 100;
    static STATIC_VALUE: i32 = 100;

    println!("Const value: {}", CONST_VALUE);
    println!("Static value: {}", STATIC_VALUE);

    // Main difference: static has a fixed memory location
    // We'll learn more about static in advanced topics

    println!("\n=== Best Practices ===");
    println!("1. Use constants for compile-time known values");
    println!("2. Use SCREAMING_SNAKE_CASE naming");
    println!("3. Always annotate types");
    println!("4. Prefer constants over magic numbers");
    println!("5. Use for configuration, limits, and mathematical constants");
    println!("6. Constants make code self-documenting");

    println!("\n=== Key Takeaways ===");
    println!("1. Constants use 'const' keyword");
    println!("2. Type annotation is mandatory");
    println!("3. Must be set to constant expressions (compile-time)");
    println!("4. Cannot use 'mut' with constants");
    println!("5. Use SCREAMING_SNAKE_CASE naming convention");
    println!("6. Can be declared in any scope, including global");
    println!("7. Values are inlined at compile time");

    println!("\n=== End of Constants Tutorial ===");
}

fn use_global_constants() {
    println!("\nInside function:");
    println!("  MAX_POINTS: {}", MAX_POINTS);
    println!("  PI: {}", PI);
    println!("  APP_NAME: {}", APP_NAME);
}

// More global constants
const DAYS_IN_WEEK: u8 = 7;
const MONTHS_IN_YEAR: u8 = 12;

// Computed constants
const HOURS_PER_WEEK: u32 = 24 * 7;
const MINUTES_PER_DAY: u32 = 60 * 24;
