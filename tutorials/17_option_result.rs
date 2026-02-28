// Topic 17: Option and Result - Deep Dive
//
// Option<T> and Result<T, E> are two of the most important types in Rust.
// They make absence and errors explicit in the type system.

fn main() {
    println!("=== Option and Result in Rust ===\n");

    // ===== OPTION<T> BASICS =====

    println!("--- Option<T> - Representing Optional Values ---");

    // Option is defined as: enum Option<T> { Some(T), None }

    let some_number: Option<i32> = Some(5);
    let no_number: Option<i32> = None;

    println!("Some: {:?}", some_number);
    println!("None: {:?}", no_number);

    // Option prevents null pointer errors!
    // There is no 'null' in Rust

    // ===== USING OPTION WITH MATCH =====

    println!("\n--- Matching on Option ---");

    let value = Some(7);

    match value {
        Some(n) => println!("Got value: {}", n),
        None => println!("No value"),
    }

    // Using match to transform
    let doubled = match value {
        Some(n) => Some(n * 2),
        None => None,
    };
    println!("Doubled: {:?}", doubled);

    // ===== OPTION METHODS =====

    println!("\n--- Option Methods ---");

    // is_some() and is_none()
    let x: Option<i32> = Some(2);
    println!("x.is_some(): {}", x.is_some());
    println!("x.is_none(): {}", x.is_none());

    // unwrap() - get value or panic
    let value = Some(10);
    println!("Unwrapped: {}", value.unwrap());
    // None.unwrap() would panic!

    // unwrap_or() - provide default
    let some = Some(5);
    let none: Option<i32> = None;
    println!("some.unwrap_or(0): {}", some.unwrap_or(0));
    println!("none.unwrap_or(0): {}", none.unwrap_or(0));

    // unwrap_or_else() - lazy default
    println!("none.unwrap_or_else: {}", none.unwrap_or_else(|| 42));

    // expect() - unwrap with custom panic message
    let value = Some(100);
    println!("Expected: {}", value.expect("Should have a value"));

    // ===== MAP METHOD =====

    println!("\n--- Option::map() ---");

    // map() applies function if Some, returns None if None
    let number = Some(10);
    let doubled = number.map(|n| n * 2);
    println!("Original: {:?}, Doubled: {:?}", number, doubled);

    let nothing: Option<i32> = None;
    let doubled_nothing = nothing.map(|n| n * 2);
    println!("None mapped: {:?}", doubled_nothing);

    // Chaining maps
    let result = Some(5)
        .map(|n| n * 2)
        .map(|n| n + 1)
        .map(|n| n.to_string());
    println!("Chained: {:?}", result);

    // ===== AND_THEN METHOD =====

    println!("\n--- Option::and_then() ---");

    // and_then() for operations that return Option
    fn sq_then_to_string(x: u32) -> Option<String> {
        if x > 1000 {
            None
        } else {
            Some((x * x).to_string())
        }
    }

    let result = Some(10).and_then(sq_then_to_string);
    println!("10 squared: {:?}", result);

    let result = Some(100).and_then(sq_then_to_string);
    println!("100 squared: {:?}", result);

    // ===== FILTER METHOD =====

    println!("\n--- Option::filter() ---");

    let number = Some(7);
    let even_number = number.filter(|&n| n % 2 == 0);
    let odd_number = number.filter(|&n| n % 2 != 0);

    println!("Filter even: {:?}", even_number);
    println!("Filter odd: {:?}", odd_number);

    // ===== RESULT<T, E> BASICS =====

    println!("\n--- Result<T, E> - Error Handling ---");

    // Result is defined as: enum Result<T, E> { Ok(T), Err(E) }

    let success: Result<i32, &str> = Ok(10);
    let failure: Result<i32, &str> = Err("something went wrong");

    println!("Success: {:?}", success);
    println!("Failure: {:?}", failure);

    // ===== USING RESULT WITH MATCH =====

    println!("\n--- Matching on Result ---");

    let result = divide(10, 2);

    match result {
        Ok(value) => println!("Result: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    let result = divide(10, 0);

    match result {
        Ok(value) => println!("Result: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    // ===== RESULT METHODS =====

    println!("\n--- Result Methods ---");

    let ok: Result<i32, &str> = Ok(10);
    let err: Result<i32, &str> = Err("error");

    // is_ok() and is_err()
    println!("ok.is_ok(): {}", ok.is_ok());
    println!("err.is_err(): {}", err.is_err());

    // unwrap() - get Ok value or panic on Err
    println!("ok.unwrap(): {}", ok.unwrap());
    // err.unwrap() would panic!

    // unwrap_or() - provide default for Err
    println!("err.unwrap_or(0): {}", err.unwrap_or(0));

    // unwrap_or_else() - compute default
    println!("err.unwrap_or_else: {}", err.unwrap_or_else(|e| {
        println!("  Error was: {}", e);
        -1
    }));

    // expect() - unwrap with custom message
    println!("ok.expect(): {}", ok.expect("Should be Ok"));

    // ===== MAP FOR RESULT =====

    println!("\n--- Result::map() ---");

    let result: Result<i32, &str> = Ok(5);
    let doubled = result.map(|n| n * 2);
    println!("Doubled result: {:?}", doubled);

    let error: Result<i32, &str> = Err("failed");
    let doubled_err = error.map(|n| n * 2);
    println!("Doubled error: {:?}", doubled_err);

    // ===== MAP_ERR FOR RESULT =====

    println!("\n--- Result::map_err() ---");

    // Transform the error type
    let result: Result<i32, &str> = Err("parse error");
    let transformed = result.map_err(|e| format!("Error: {}", e));
    println!("Transformed error: {:?}", transformed);

    // ===== THE ? OPERATOR =====

    println!("\n--- The ? Operator ---");

    // ? automatically propagates errors
    match calculate_result(10, 2) {
        Ok(val) => println!("Calculation result: {}", val),
        Err(e) => println!("Calculation error: {}", e),
    }

    match calculate_result(10, 0) {
        Ok(val) => println!("Calculation result: {}", val),
        Err(e) => println!("Calculation error: {}", e),
    }

    // ===== CONVERTING OPTION TO RESULT =====

    println!("\n--- Option ↔ Result Conversion ---");

    // Option to Result with ok_or()
    let some: Option<i32> = Some(5);
    let result: Result<i32, &str> = some.ok_or("No value");
    println!("Some to Result: {:?}", result);

    let none: Option<i32> = None;
    let result: Result<i32, &str> = none.ok_or("No value");
    println!("None to Result: {:?}", result);

    // Result to Option with ok()
    let ok_result: Result<i32, &str> = Ok(10);
    let option: Option<i32> = ok_result.ok();
    println!("Ok to Option: {:?}", option);

    let err_result: Result<i32, &str> = Err("error");
    let option: Option<i32> = err_result.ok();
    println!("Err to Option: {:?}", option);

    // ===== CHAINING OPERATIONS =====

    println!("\n--- Chaining Option/Result ---");

    let result = Some("42")
        .map(|s| s.parse::<i32>())
        .and_then(|r| r.ok())
        .map(|n| n * 2);
    println!("Chained result: {:?}", result);

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Safe division
    println!("Division examples:");
    print_division(10, 2);
    print_division(10, 0);

    // Example 2: Parsing user input
    println!("\nParsing examples:");
    parse_and_print("42");
    parse_and_print("not a number");

    // Example 3: Finding in collection
    println!("\nFind examples:");
    let numbers = vec![1, 2, 3, 4, 5];
    find_and_print(&numbers, 3);
    find_and_print(&numbers, 10);

    println!("\n=== Key Takeaways ===");
    println!("1. Option<T> represents optional values (Some/None)");
    println!("2. Result<T, E> represents success/failure (Ok/Err)");
    println!("3. Both prevent null/exception-related bugs");
    println!("4. Use match for complete handling");
    println!("5. Use unwrap_or() for safe defaults");
    println!("6. map() transforms inner values");
    println!("7. ? operator propagates errors");
    println!("8. Convert between Option and Result");

    println!("\n=== End of Option/Result Tutorial ===");
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

fn calculate_result(a: i32, b: i32) -> Result<i32, String> {
    let step1 = divide(a, b)?;
    let step2 = divide(step1, 2)?;
    Ok(step2 + 1)
}

fn print_division(a: i32, b: i32) {
    match divide(a, b) {
        Ok(result) => println!("  {} / {} = {}", a, b, result),
        Err(e) => println!("  {} / {} -> Error: {}", a, b, e),
    }
}

fn parse_and_print(s: &str) {
    match s.parse::<i32>() {
        Ok(num) => println!("  Parsed '{}' as {}", s, num),
        Err(_) => println!("  Failed to parse '{}'", s),
    }
}

fn find_and_print(vec: &Vec<i32>, target: i32) {
    match vec.iter().find(|&&x| x == target) {
        Some(value) => println!("  Found {} in vector", value),
        None => println!("  {} not found in vector", target),
    }
}
