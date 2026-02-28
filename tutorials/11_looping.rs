// Topic 11: Looping Mechanisms in Rust
//
// Rust provides three kinds of loops: loop, while, and for.
// Each serves different purposes and use cases.

fn main() {
    println!("=== Looping Mechanisms in Rust ===\n");

    // ===== LOOP - INFINITE LOOP =====

    println!("--- Loop (Infinite Loop) ---");

    // 'loop' creates an infinite loop
    // You must explicitly break out of it

    let mut counter = 0;
    loop {
        counter += 1;
        println!("  Counter: {}", counter);

        if counter >= 3 {
            break; // Exit the loop
        }
    }
    println!("Broke out of loop when counter = {}\n", counter);

    // ===== RETURNING VALUES FROM LOOP =====

    println!("--- Returning Values from Loop ---");

    let mut count = 0;
    let result = loop {
        count += 1;

        if count == 10 {
            break count * 2; // Return value when breaking
        }
    };
    println!("Result from loop: {}\n", result);

    // ===== WHILE LOOPS =====

    println!("--- While Loops ---");

    // while loops continue while condition is true
    let mut number = 3;

    while number != 0 {
        println!("  {}!", number);
        number -= 1;
    }
    println!("  Liftoff!\n");

    // Another example
    let mut countdown = 5;
    while countdown > 0 {
        println!("  Countdown: {}", countdown);
        countdown -= 1;
    }
    println!("  Done!\n");

    // ===== FOR LOOPS =====

    println!("--- For Loops ---");

    // for loops iterate over collections and ranges
    let numbers = [10, 20, 30, 40, 50];

    for number in numbers.iter() {
        println!("  Value: {}", number);
    }

    // Iterating over a range
    println!("\nCounting 1 to 5:");
    for i in 1..=5 {
        println!("  {}", i);
    }

    // Exclusive range (doesn't include end)
    println!("\nExclusive range 1..5:");
    for i in 1..5 {
        println!("  {}", i); // Prints 1, 2, 3, 4 (not 5)
    }

    // ===== BREAK STATEMENT =====

    println!("\n--- Break Statement ---");

    // break exits the loop immediately
    for i in 1..=10 {
        if i == 5 {
            println!("  Breaking at {}", i);
            break;
        }
        println!("  {}", i);
    }

    // break with value (only in loop, not for/while)
    let result = loop {
        break 42;
    };
    println!("Break with value: {}\n", result);

    // ===== CONTINUE STATEMENT =====

    println!("--- Continue Statement ---");

    // continue skips the rest of current iteration
    println!("Odd numbers from 1 to 10:");
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // Skip even numbers
        }
        println!("  {}", i);
    }

    // ===== NESTED LOOPS =====

    println!("\n--- Nested Loops ---");

    // Loops inside loops
    for i in 1..=3 {
        for j in 1..=3 {
            print!("  ({}, {}) ", i, j);
        }
        println!();
    }

    // Multiplication table
    println!("\nMultiplication table:");
    for i in 1..=5 {
        for j in 1..=5 {
            print!("{:4}", i * j);
        }
        println!();
    }

    // ===== LOOP LABELS =====

    println!("\n--- Loop Labels ---");

    // Use labels to break/continue outer loops
    'outer: for i in 1..=3 {
        for j in 1..=3 {
            println!("  i={}, j={}", i, j);

            if i == 2 && j == 2 {
                break 'outer; // Break out of outer loop
            }
        }
    }
    println!("Broke out of outer loop\n");

    // Another example with continue
    'outer: loop {
        println!("  Entered outer loop");

        'inner: loop {
            println!("    Entered inner loop");
            break 'outer; // Break outer loop from inner loop
        }

        println!("  This won't print");
    }
    println!("Exited both loops\n");

    // ===== ITERATING OVER COLLECTIONS =====

    println!("--- Iterating Over Collections ---");

    // Array
    let array = [1, 2, 3, 4, 5];
    println!("Array:");
    for element in array.iter() {
        println!("  {}", element);
    }

    // Vector
    let vec = vec![10, 20, 30];
    println!("\nVector:");
    for element in vec.iter() {
        println!("  {}", element);
    }

    // String characters
    let text = "Rust";
    println!("\nCharacters in 'Rust':");
    for ch in text.chars() {
        println!("  {}", ch);
    }

    // ===== ENUMERATE (INDEX + VALUE) =====

    println!("\n--- Enumerate (Index + Value) ---");

    let languages = ["Rust", "Python", "JavaScript"];

    for (index, language) in languages.iter().enumerate() {
        println!("  {}: {}", index, language);
    }

    // ===== REV (REVERSE ITERATION) =====

    println!("\n--- Reverse Iteration ---");

    println!("Counting down:");
    for i in (1..=5).rev() {
        println!("  {}", i);
    }

    // ===== STEP_BY (CUSTOM STEP) =====

    println!("\n--- Custom Step ---");

    println!("Even numbers 0 to 10:");
    for i in (0..=10).step_by(2) {
        println!("  {}", i);
    }

    println!("\nEvery third number:");
    for i in (0..15).step_by(3) {
        println!("  {}", i);
    }

    // ===== WHILE LET (PATTERN MATCHING) =====

    println!("\n--- While Let (Preview) ---");

    let mut stack = vec![1, 2, 3];

    while let Some(top) = stack.pop() {
        println!("  Popped: {}", top);
    }

    // ===== LOOP VS WHILE TRUE =====

    println!("\n--- Loop vs While True ---");

    // These are equivalent, but 'loop' is preferred
    // loop {
    //     if condition { break; }
    // }
    //
    // while true {
    //     if condition { break; }
    // }

    println!("Prefer 'loop' over 'while true' for clarity");

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Sum of numbers
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    println!("Sum of 1 to 10: {}", sum);

    // Example 2: Finding an element
    let numbers = [5, 10, 15, 20, 25];
    let target = 15;
    let mut found = false;

    for &num in numbers.iter() {
        if num == target {
            println!("Found {} in array!", target);
            found = true;
            break;
        }
    }

    if !found {
        println!("{} not found", target);
    }

    // Example 3: Building a string
    let mut result = String::new();
    for i in 1..=5 {
        result.push_str(&i.to_string());
        if i < 5 {
            result.push_str(", ");
        }
    }
    println!("Built string: {}", result);

    // Example 4: FizzBuzz
    println!("\nFizzBuzz (1 to 15):");
    for i in 1..=15 {
        if i % 15 == 0 {
            println!("  FizzBuzz");
        } else if i % 3 == 0 {
            println!("  Fizz");
        } else if i % 5 == 0 {
            println!("  Buzz");
        } else {
            println!("  {}", i);
        }
    }

    // Example 5: Filtering with continue
    println!("\nNumbers divisible by 3:");
    for i in 1..=20 {
        if i % 3 != 0 {
            continue;
        }
        print!("{} ", i);
    }
    println!();

    println!("\n=== Key Takeaways ===");
    println!("1. loop: infinite loop, must break explicitly");
    println!("2. while: loop while condition is true");
    println!("3. for: iterate over collections and ranges");
    println!("4. break: exit loop immediately");
    println!("5. continue: skip to next iteration");
    println!("6. Use labels ('label:) for nested loops");
    println!("7. for is most common for iteration");
    println!("8. loop can return values with break");

    println!("\n=== End of Looping Tutorial ===");
}
