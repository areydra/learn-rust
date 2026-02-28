// Topic 14: Error Handling Techniques in Rust
//
// Rust groups errors into two categories: recoverable and unrecoverable errors.
// For recoverable errors, we use Result<T, E>.
// For unrecoverable errors, we use panic!

fn main() {
    println!("=== Error Handling in Rust ===\n");

    // ===== UNRECOVERABLE ERRORS WITH PANIC! =====

    println!("--- Panic (Unrecoverable Errors) ---");

    // panic! macro causes the program to crash
    // Uncomment to see it in action:
    // panic!("Crash and burn!");

    println!("panic! stops execution immediately");
    println!("Use for unrecoverable errors\n");

    // Example: accessing array out of bounds causes panic
    // let v = vec![1, 2, 3];
    // v[99]; // This panics!

    // ===== RECOVERABLE ERRORS WITH RESULT =====

    println!("--- Result<T, E> (Recoverable Errors) ---");

    // Result enum: Ok(T) for success, Err(E) for error
    let success: Result<i32, String> = Ok(42);
    let failure: Result<i32, String> = Err(String::from("Something went wrong"));

    println!("Success: {:?}", success);
    println!("Failure: {:?}", failure);

    // ===== MATCHING ON RESULT =====

    println!("\n--- Matching on Result ---");

    let result = divide(10, 2);
    match result {
        Ok(value) => println!("10 / 2 = {}", value),
        Err(e) => println!("Error: {}", e),
    }

    let result = divide(10, 0);
    match result {
        Ok(value) => println!("10 / 0 = {}", value),
        Err(e) => println!("Error: {}", e),
    }

    // ===== UNWRAP =====

    println!("\n--- Unwrap (Quick but Risky) ---");

    // unwrap() returns the value or panics if error
    let good_result = Ok(10);
    let value = good_result.unwrap();
    println!("Unwrapped value: {}", value);

    // This would panic:
    // let bad_result: Result<i32, &str> = Err("error");
    // bad_result.unwrap(); // Panics!

    println!("Use unwrap() only when you're sure there's no error");

    // ===== EXPECT =====

    println!("\n--- Expect (Unwrap with Custom Message) ---");

    // expect() is like unwrap() but with custom panic message
    let result = Ok(42);
    let value = result.expect("This should not fail");
    println!("Expected value: {}", value);

    // This would panic with custom message:
    // let bad: Result<i32, &str> = Err("failed");
    // bad.expect("Expected this to work!"); // Panics with message

    // ===== UNWRAP_OR =====

    println!("\n--- Unwrap_or (Default Value) ---");

    // Provide default value if error
    let good: Result<i32, &str> = Ok(10);
    let bad: Result<i32, &str> = Err("error");

    println!("Good result: {}", good.unwrap_or(0));
    println!("Bad result (defaulted): {}", bad.unwrap_or(0));

    // ===== UNWRAP_OR_ELSE =====

    println!("\n--- Unwrap_or_else (Lazy Default) ---");

    // Compute default value only if needed
    let result: Result<i32, &str> = Err("error");
    let value = result.unwrap_or_else(|err| {
        println!("  Computing fallback due to: {}", err);
        -1
    });
    println!("Value: {}", value);

    // ===== PROPAGATING ERRORS WITH ? =====

    println!("\n--- The ? Operator ---");

    // ? operator propagates errors up the call stack
    match read_number_from_string("42") {
        Ok(num) => println!("Parsed number: {}", num),
        Err(e) => println!("Error: {}", e),
    }

    match read_number_from_string("not a number") {
        Ok(num) => println!("Parsed number: {}", num),
        Err(e) => println!("Error: {}", e),
    }

    // ===== MULTIPLE ERRORS WITH ? =====

    println!("\n--- Chaining with ? ---");

    match process_data() {
        Ok(result) => println!("Processed: {}", result),
        Err(e) => println!("Processing error: {}", e),
    }

    // ===== IS_OK AND IS_ERR =====

    println!("\n--- Checking Result Status ---");

    let result = divide(10, 2);

    if result.is_ok() {
        println!("Division succeeded!");
    }

    let result = divide(10, 0);

    if result.is_err() {
        println!("Division failed!");
    }

    // ===== CONVERTING ERRORS =====

    println!("\n--- Error Conversion ---");

    let result = parse_and_double("21");
    match result {
        Ok(val) => println!("Result: {}", val),
        Err(e) => println!("Error: {}", e),
    }

    // ===== OPTION VS RESULT =====

    println!("\n--- Option vs Result ---");

    // Option: value might be absent (None)
    let maybe_value: Option<i32> = Some(5);
    let no_value: Option<i32> = None;

    println!("Option Some: {:?}", maybe_value);
    println!("Option None: {:?}", no_value);

    // Result: operation might fail with an error
    let success: Result<i32, &str> = Ok(5);
    let failure: Result<i32, &str> = Err("failed");

    println!("Result Ok: {:?}", success);
    println!("Result Err: {:?}", failure);

    // ===== CUSTOM ERROR TYPES =====

    println!("\n--- Custom Errors ---");

    match check_age(25) {
        Ok(()) => println!("Age is valid"),
        Err(e) => println!("Age error: {}", e),
    }

    match check_age(15) {
        Ok(()) => println!("Age is valid"),
        Err(e) => println!("Age error: {}", e),
    }

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Safe division
    safe_divide_and_print(10, 2);
    safe_divide_and_print(10, 0);

    // Example 2: Multiple operations
    match calculate(5, 3) {
        Ok(result) => println!("Calculation result: {}", result),
        Err(e) => println!("Calculation error: {}", e),
    }

    println!("\n=== Best Practices ===");
    println!("1. Use Result<T, E> for recoverable errors");
    println!("2. Use panic! only for unrecoverable errors");
    println!("3. Prefer ? operator for error propagation");
    println!("4. Use expect() with clear messages for prototyping");
    println!("5. Use unwrap_or() or unwrap_or_else() for defaults");
    println!("6. Match on Result for detailed error handling");
    println!("7. is_ok() and is_err() for quick checks");

    println!("\n=== Key Takeaways ===");
    println!("1. panic! crashes the program (unrecoverable)");
    println!("2. Result<T, E> for recoverable errors");
    println!("3. Ok(value) for success, Err(error) for failure");
    println!("4. ? operator propagates errors upward");
    println!("5. unwrap()/expect() extract value or panic");
    println!("6. unwrap_or() provides fallback values");
    println!("7. Match on Result for complete handling");

    println!("\n=== End of Error Handling Tutorial ===");
}

// Function that returns Result
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

// Using ? operator to propagate errors
fn read_number_from_string(s: &str) -> Result<i32, String> {
    match s.parse::<i32>() {
        Ok(num) => Ok(num),
        Err(_) => Err(String::from("Failed to parse number")),
    }
}

// Chaining operations with ?
fn process_data() -> Result<String, String> {
    let num1 = read_number_from_string("10")?;
    let num2 = read_number_from_string("20")?;
    let sum = num1 + num2;
    Ok(format!("Sum: {}", sum))
}

// Parse and transform
fn parse_and_double(s: &str) -> Result<i32, String> {
    let num = s.parse::<i32>()
        .map_err(|_| String::from("Parse error"))?;
    Ok(num * 2)
}

// Custom error check
fn check_age(age: u32) -> Result<(), String> {
    if age < 18 {
        Err(String::from("Too young"))
    } else if age > 120 {
        Err(String::from("Age seems invalid"))
    } else {
        Ok(())
    }
}

// Safe division with error handling
fn safe_divide_and_print(a: i32, b: i32) {
    match divide(a, b) {
        Ok(result) => println!("  {} / {} = {}", a, b, result),
        Err(e) => println!("  {} / {} -> Error: {}", a, b, e),
    }
}

// Multiple error-prone operations
fn calculate(a: i32, b: i32) -> Result<i32, String> {
    let step1 = divide(a, b)?;
    let step2 = divide(step1, 2)?;
    Ok(step2 + 1)
}
