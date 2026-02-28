// Topic 03: Functions in Rust
//
// Functions are the building blocks of Rust code.
// They let you organize code into reusable pieces.

fn main() {
    println!("=== Functions in Rust ===\n");

    // ===== CALLING FUNCTIONS =====

    println!("--- Basic Function Calls ---");

    // Simple function call
    greet();

    // Function with parameters
    greet_person("Alice");

    // Function with multiple parameters
    introduce("Bob", 25);

    // ===== PARAMETERS =====

    println!("\n--- Function Parameters ---");

    // Parameters must have type annotations
    add_numbers(5, 7);

    // Multiple parameters with different types
    display_info("Rust", 2015, true);

    // ===== RETURN VALUES =====

    println!("\n--- Return Values ---");

    // Functions can return values
    let sum = add(10, 20);
    println!("10 + 20 = {}", sum);

    // Return type must be specified with ->
    let product = multiply(6, 7);
    println!("6 * 7 = {}", product);

    // Using return values in expressions
    let result = add(5, 3) * multiply(2, 4);
    println!("(5 + 3) * (2 * 4) = {}", result);

    // ===== RETURN STATEMENT =====

    println!("\n--- Explicit Return ---");

    // Early return with 'return' keyword
    let max_value = max(15, 23);
    println!("Max of 15 and 23: {}", max_value);

    // ===== EXPRESSION VS STATEMENT =====

    println!("\n--- Expressions vs Statements ---");

    // In Rust, most things are expressions (return a value)
    // Statements do not return values

    let y = {
        let x = 3;
        x + 1  // No semicolon = expression = returned value
    };
    println!("Value from block expression: {}", y);

    // This is how functions return values
    let doubled = double(5);
    println!("Double of 5: {}", doubled);

    // ===== MULTIPLE RETURN VALUES (TUPLES) =====

    println!("\n--- Returning Multiple Values ---");

    let (quotient, remainder) = divide_with_remainder(17, 5);
    println!("17 / 5 = {} remainder {}", quotient, remainder);

    let (min, max) = min_max(42, 17);
    println!("Min: {}, Max: {}", min, max);

    // ===== UNIT TYPE (NO RETURN VALUE) =====

    println!("\n--- Functions Without Return Values ---");

    // Functions that don't return anything implicitly return ()
    print_separator();

    // Explicitly returning unit type
    let nothing = returns_nothing();
    println!("Returned value: {:?}", nothing); // Prints ()

    // ===== FUNCTION SCOPE =====

    println!("\n--- Variable Scope ---");

    scope_example();

    // ===== PASS BY VALUE =====

    println!("\n--- Passing Arguments ---");

    let number = 42;
    takes_ownership(number); // Integers are Copy, so this is fine
    println!("Number still available: {}", number);

    // ===== NESTED FUNCTIONS =====

    println!("\n--- Nested Functions ---");

    outer_function();

    // ===== FUNCTION NAMING CONVENTION =====

    println!("\n--- Naming Conventions ---");

    // Rust uses snake_case for function names
    this_is_snake_case();
    calculate_total_sum();

    println!("\n=== End of Functions Tutorial ===");
}

// ===== BASIC FUNCTION DEFINITIONS =====

// Function with no parameters and no return value
fn greet() {
    println!("Hello, World!");
}

// Function with one parameter
fn greet_person(name: &str) {
    println!("Hello, {}!", name);
}

// Function with multiple parameters
fn introduce(name: &str, age: i32) {
    println!("My name is {} and I'm {} years old.", name, age);
}

fn add_numbers(a: i32, b: i32) {
    let sum = a + b;
    println!("{} + {} = {}", a, b, sum);
}

fn display_info(language: &str, year: i32, is_cool: bool) {
    println!("Language: {}", language);
    println!("Released in: {}", year);
    println!("Is it cool? {}", is_cool);
}

// ===== FUNCTIONS WITH RETURN VALUES =====

// Function that returns a value
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon: this is an expression that returns the value
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

// Function with explicit return statement
fn max(a: i32, b: i32) -> i32 {
    if a > b {
        return a;  // Early return
    }
    b  // Implicit return
}

// Function that returns the last expression
fn double(x: i32) -> i32 {
    x * 2  // No semicolon = returned value
}

// ===== RETURNING MULTIPLE VALUES =====

fn divide_with_remainder(dividend: i32, divisor: i32) -> (i32, i32) {
    let quotient = dividend / divisor;
    let remainder = dividend % divisor;
    (quotient, remainder)  // Return tuple
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

// ===== UNIT TYPE RETURN =====

fn print_separator() {
    println!("----------------------------");
    // Implicitly returns ()
}

fn returns_nothing() -> () {
    println!("This function returns unit type");
    // Explicitly returns (), though this is the same as no return type
}

// ===== SCOPE EXAMPLE =====

fn scope_example() {
    let outer_var = "I'm outer";
    println!("{}", outer_var);

    {
        let inner_var = "I'm inner";
        println!("{}", inner_var);
        println!("Can access outer: {}", outer_var);
    }

    // inner_var is not accessible here
    // println!("{}", inner_var); // This would error!

    println!("Still can access outer: {}", outer_var);
}

// ===== TAKING OWNERSHIP EXAMPLE =====

fn takes_ownership(x: i32) {
    println!("Received: {}", x);
}

// ===== NESTED FUNCTIONS =====

fn outer_function() {
    println!("This is the outer function");

    fn inner_function() {
        println!("  This is the inner function");
    }

    inner_function();
    inner_function(); // Can call multiple times
}

// ===== NAMING CONVENTION EXAMPLES =====

fn this_is_snake_case() {
    println!("Functions use snake_case naming");
}

fn calculate_total_sum() {
    let total = 100;
    println!("Total sum: {}", total);
}

// ===== ADDITIONAL EXAMPLES =====

// Function that demonstrates multiple concepts
fn complex_calculation(base: i32, multiplier: i32, add: i32) -> i32 {
    let result = {
        let temp = base * multiplier;
        temp + add
    };
    result
}

// Function with boolean return
fn is_even(number: i32) -> bool {
    number % 2 == 0
}

// Function with multiple conditions
fn classify_number(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    } else if n == 0 {
        return "zero";
    } else if n > 0 && n <= 10 {
        return "small positive";
    } else {
        "large positive"
    }
}
