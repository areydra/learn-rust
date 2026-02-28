// Topic 10: Introduction to Control Flow in Rust
//
// Control flow lets you control which code runs based on conditions.
// Rust provides if/else expressions and other conditional constructs.

fn main() {
    println!("=== Control Flow in Rust ===\n");

    // ===== IF EXPRESSIONS =====

    println!("--- If Expressions ---");

    let number = 7;

    if number < 5 {
        println!("{} is less than 5", number);
    }

    // Note: condition must be a bool, not truthy/falsy
    // if number { } // Error! number is not a bool

    if number > 5 {
        println!("{} is greater than 5", number);
    }

    // ===== IF-ELSE =====

    println!("\n--- If-Else ---");

    let temperature = 25;

    if temperature > 30 {
        println!("It's hot outside!");
    } else {
        println!("It's not too hot");
    }

    let age = 18;
    if age >= 18 {
        println!("You can vote!");
    } else {
        println!("Too young to vote");
    }

    // ===== ELSE IF =====

    println!("\n--- Else If (Multiple Conditions) ---");

    let score = 85;

    if score >= 90 {
        println!("Grade: A");
    } else if score >= 80 {
        println!("Grade: B");
    } else if score >= 70 {
        println!("Grade: C");
    } else if score >= 60 {
        println!("Grade: D");
    } else {
        println!("Grade: F");
    }

    // Another example
    let number = 0;

    if number > 0 {
        println!("{} is positive", number);
    } else if number < 0 {
        println!("{} is negative", number);
    } else {
        println!("{} is zero", number);
    }

    // ===== IF AS AN EXPRESSION =====

    println!("\n--- If as Expression (Returns Value) ---");

    // if can return a value (it's an expression, not just a statement)
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("Number is: {}", number);

    // Practical example
    let is_raining = true;
    let activity = if is_raining {
        "Stay inside"
    } else {
        "Go outside"
    };
    println!("Weather advice: {}", activity);

    // Both branches must return same type
    let x = if true { 5 } else { 6 }; // Both i32 - OK
    // let y = if true { 5 } else { "six" }; // Error! Different types

    // ===== COMBINING CONDITIONS =====

    println!("\n--- Logical Operators ---");

    let age = 25;
    let has_license = true;

    // && (AND): both conditions must be true
    if age >= 18 && has_license {
        println!("You can drive!");
    }

    // || (OR): at least one condition must be true
    let is_weekend = true;
    let is_holiday = false;

    if is_weekend || is_holiday {
        println!("No work today!");
    }

    // ! (NOT): negates a boolean
    let is_raining = false;
    if !is_raining {
        println!("It's not raining, let's go out!");
    }

    // Complex conditions
    let temperature = 25;
    let is_sunny = true;

    if temperature > 20 && temperature < 30 && is_sunny {
        println!("Perfect weather for a picnic!");
    }

    // ===== COMPARISON OPERATORS =====

    println!("\n--- Comparison Operators ---");

    let x = 10;
    let y = 20;

    // Equal to
    if x == 10 {
        println!("x equals 10");
    }

    // Not equal to
    if x != y {
        println!("x and y are different");
    }

    // Greater than
    if y > x {
        println!("{} is greater than {}", y, x);
    }

    // Less than
    if x < y {
        println!("{} is less than {}", x, y);
    }

    // Greater than or equal to
    if x >= 10 {
        println!("x is at least 10");
    }

    // Less than or equal to
    if y <= 20 {
        println!("y is at most 20");
    }

    // ===== NESTED IF =====

    println!("\n--- Nested If Statements ---");

    let age = 25;
    let has_ticket = true;

    if age >= 18 {
        if has_ticket {
            println!("You can enter the concert!");
        } else {
            println!("You need a ticket");
        }
    } else {
        println!("You're too young");
    }

    // Can be rewritten with &&
    if age >= 18 && has_ticket {
        println!("Welcome to the concert!");
    }

    // ===== EARLY RETURNS =====

    println!("\n--- Early Returns with If ---");

    let value = check_value(15);
    println!("Check result: {}", value);

    let value2 = check_value(-5);
    println!("Check result: {}", value2);

    // ===== MULTIPLE CONDITIONS EXAMPLE =====

    println!("\n--- Practical Example: User Access ---");

    check_access("admin", 30);
    check_access("user", 16);
    check_access("guest", 25);

    // ===== IF LET (PREVIEW) =====

    println!("\n--- If Let (Preview) ---");

    // if let is used with pattern matching (we'll cover this more later)
    let some_number = Some(7);

    if let Some(value) = some_number {
        println!("Got a value: {}", value);
    } else {
        println!("No value");
    }

    // ===== TERNARY-LIKE EXPRESSION =====

    println!("\n--- Ternary-like Expression ---");

    // Rust doesn't have ternary operator (condition ? true : false)
    // But you can use if-else expression on one line

    let a = 5;
    let b = 10;
    let max = if a > b { a } else { b };
    println!("Max of {} and {}: {}", a, b, max);

    let is_even = if 10 % 2 == 0 { true } else { false };
    // Or more simply:
    let is_even = 10 % 2 == 0;
    println!("10 is even: {}", is_even);

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Discount calculator
    let price = 100.0;
    let is_member = true;

    let final_price = if is_member {
        price * 0.9 // 10% discount
    } else {
        price
    };
    println!("Final price: ${:.2}", final_price);

    // Example 2: Status message
    let battery_level = 15;

    if battery_level < 10 {
        println!("Battery critical!");
    } else if battery_level < 20 {
        println!("Battery low");
    } else if battery_level < 50 {
        println!("Battery moderate");
    } else {
        println!("Battery good");
    }

    // Example 3: Temperature warning
    let temp = 35;

    if temp < 0 {
        println!("Freezing!");
    } else if temp >= 0 && temp < 15 {
        println!("Cold");
    } else if temp >= 15 && temp < 25 {
        println!("Comfortable");
    } else {
        println!("Hot!");
    }

    println!("\n=== Key Takeaways ===");
    println!("1. if conditions must be boolean (true/false)");
    println!("2. if is an expression and can return values");
    println!("3. Use else if for multiple conditions");
    println!("4. Combine conditions with && (and), || (or), ! (not)");
    println!("5. Comparison: ==, !=, <, >, <=, >=");
    println!("6. Both branches of if-else must return same type");
    println!("7. Use if expressions for concise conditional assignment");

    println!("\n=== End of Control Flow Tutorial ===");
}

// Function demonstrating early return
fn check_value(num: i32) -> &'static str {
    if num < 0 {
        return "Negative";  // Early return
    }

    if num == 0 {
        return "Zero";
    }

    if num > 100 {
        return "Too large";
    }

    "Valid"  // Default return
}

// Function with multiple conditions
fn check_access(role: &str, age: u32) {
    println!("\nChecking access for {} (age {})", role, age);

    if age < 18 {
        println!("  Access denied: Too young");
    } else if role == "admin" {
        println!("  Full access granted (Admin)");
    } else if role == "user" && age >= 18 {
        println!("  Limited access granted (User)");
    } else if role == "guest" {
        println!("  Guest access granted");
    } else {
        println!("  Access denied: Unknown role");
    }
}
