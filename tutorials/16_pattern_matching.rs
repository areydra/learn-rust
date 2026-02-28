// Topic 16: Pattern Matching in Rust
//
// Pattern matching is a powerful feature in Rust that allows you to
// compare a value against a series of patterns and execute code based
// on which pattern matches.

fn main() {
    println!("=== Pattern Matching in Rust ===\n");

    // ===== BASIC MATCH =====

    println!("--- Basic Match Expression ---");

    let number = 3;

    match number {
        1 => println!("One!"),
        2 => println!("Two!"),
        3 => println!("Three!"),
        4 => println!("Four!"),
        5 => println!("Five!"),
        _ => println!("Something else"), // _ is catch-all
    }

    // Match is an expression (returns a value)
    let description = match number {
        1 => "one",
        2 => "two",
        3 => "three",
        _ => "other",
    };
    println!("Description: {}\n", description);

    // ===== MATCHING WITH GUARDS =====

    println!("--- Match Guards ---");

    let number = 4;

    match number {
        n if n < 0 => println!("{} is negative", n),
        n if n == 0 => println!("{} is zero", n),
        n if n < 10 => println!("{} is between 1 and 9", n),
        _ => println!("10 or greater"),
    }

    // ===== MATCHING RANGES =====

    println!("\n--- Matching Ranges ---");

    let age = 25;

    match age {
        0..=12 => println!("Child"),
        13..=19 => println!("Teenager"),
        20..=64 => println!("Adult"),
        _ => println!("Senior"),
    }

    let letter = 'c';
    match letter {
        'a'..='z' => println!("Lowercase letter"),
        'A'..='Z' => println!("Uppercase letter"),
        _ => println!("Not a letter"),
    }

    // ===== MATCHING MULTIPLE PATTERNS =====

    println!("\n--- Multiple Patterns with | ---");

    let number = 4;

    match number {
        1 | 2 => println!("One or two"),
        3 | 4 | 5 => println!("Three, four, or five"),
        _ => println!("Something else"),
    }

    // ===== DESTRUCTURING TUPLES =====

    println!("\n--- Destructuring Tuples ---");

    let point = (3, 5);

    match point {
        (0, 0) => println!("Origin"),
        (x, 0) => println!("On x-axis at x={}", x),
        (0, y) => println!("On y-axis at y={}", y),
        (x, y) => println!("Point at ({}, {})", x, y),
    }

    // Nested tuples
    let nested = ((1, 2), (3, 4));
    match nested {
        ((a, b), (c, d)) => {
            println!("Matched: a={}, b={}, c={}, d={}", a, b, c, d);
        }
    }

    // ===== DESTRUCTURING STRUCTS =====

    println!("\n--- Destructuring Structs ---");

    struct Point {
        x: i32,
        y: i32,
    }

    let p = Point { x: 0, y: 7 };

    match p {
        Point { x: 0, y: 0 } => println!("Origin"),
        Point { x: 0, y } => println!("On y-axis at {}", y),
        Point { x, y: 0 } => println!("On x-axis at {}", x),
        Point { x, y } => println!("Point at ({}, {})", x, y),
    }

    // Shorthand destructuring
    let Point { x, y } = p;
    println!("Destructured: x={}, y={}", x, y);

    // ===== DESTRUCTURING ENUMS =====

    println!("\n--- Destructuring Enums ---");

    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }

    let msg = Message::Move { x: 10, y: 20 };

    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(text) => println!("Write: {}", text),
        Message::ChangeColor(r, g, b) => println!("Color: ({}, {}, {})", r, g, b),
    }

    // ===== IGNORING VALUES =====

    println!("\n--- Ignoring Values with _ ---");

    let triple = (1, 2, 3);

    match triple {
        (first, _, third) => {
            println!("First: {}, Third: {} (middle ignored)", first, third);
        }
    }

    // Ignore entire value
    let _unused = 5; // _ prefix silences unused warning

    // ===== MATCHING OPTION =====

    println!("\n--- Matching Option<T> ---");

    let some_number = Some(5);

    match some_number {
        Some(n) => println!("Got a number: {}", n),
        None => println!("Got nothing"),
    }

    let nothing: Option<i32> = None;

    match nothing {
        Some(n) => println!("Got a number: {}", n),
        None => println!("Got nothing"),
    }

    // ===== IF LET =====

    println!("\n--- If Let (Concise Pattern Matching) ---");

    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    // Instead of match, use if let
    if let Some(color) = favorite_color {
        println!("Using favorite color: {}", color);
    } else if is_tuesday {
        println!("Tuesday is green day!");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("Using purple as the color");
        } else {
            println!("Using orange as the color");
        }
    } else {
        println!("Using blue as the color");
    }

    // ===== WHILE LET =====

    println!("\n--- While Let ---");

    let mut stack = vec![1, 2, 3];

    while let Some(top) = stack.pop() {
        println!("  Popped: {}", top);
    }
    println!("Stack is empty");

    // ===== LET PATTERNS =====

    println!("\n--- Let Patterns ---");

    // let itself is a pattern!
    let (x, y, z) = (1, 2, 3);
    println!("x={}, y={}, z={}", x, y, z);

    // Function parameters are patterns too
    let point = (3, 5);
    print_coordinates(&point);

    // ===== @ BINDINGS =====

    println!("\n--- @ Bindings (Named Patterns) ---");

    let number = 5;

    match number {
        n @ 1..=5 => println!("{} is in range 1-5", n),
        n @ 6..=10 => println!("{} is in range 6-10", n),
        _ => println!("Out of range"),
    }

    // ===== NESTED DESTRUCTURING =====

    println!("\n--- Complex Nested Destructuring ---");

    enum Color {
        Rgb(i32, i32, i32),
        Hsv(i32, i32, i32),
    }

    enum AdvancedMessage {
        ChangeColor(Color),
        Move { x: i32, y: i32 },
    }

    let msg = AdvancedMessage::ChangeColor(Color::Rgb(0, 160, 255));

    match msg {
        AdvancedMessage::ChangeColor(Color::Rgb(r, g, b)) => {
            println!("Change color to RGB({}, {}, {})", r, g, b);
        }
        AdvancedMessage::ChangeColor(Color::Hsv(h, s, v)) => {
            println!("Change color to HSV({}, {}, {})", h, s, v);
        }
        AdvancedMessage::Move { x, y } => {
            println!("Move to ({}, {})", x, y);
        }
    }

    // ===== MATCHING REFERENCES =====

    println!("\n--- Matching References ---");

    let reference = &4;

    match reference {
        &val => println!("Got value via destructuring: {}", val),
    }

    // Or use ref
    match reference {
        ref r => println!("Got reference: {}", r),
    }

    // ===== EXHAUSTIVENESS =====

    println!("\n--- Match Must Be Exhaustive ---");

    // Match must cover all possible values
    let number = 3;

    match number {
        1 => println!("one"),
        2 => println!("two"),
        _ => println!("many"), // Must have catch-all or cover all cases
    }

    println!("\n=== Key Takeaways ===");
    println!("1. match compares value against patterns");
    println!("2. _ is catch-all pattern");
    println!("3. Use guards (if) for extra conditions");
    println!("4. Can match ranges with ..=");
    println!("5. Destructure tuples, structs, and enums");
    println!("6. if let for single pattern matching");
    println!("7. while let for conditional loops");
    println!("8. @ binds name to matched value");

    println!("\n=== End of Pattern Matching Tutorial ===");
}

fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("  Current location: ({}, {})", x, y);
}
