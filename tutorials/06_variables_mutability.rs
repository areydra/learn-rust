// Topic 06: Variables and Mutability in Rust
//
// By default, variables in Rust are IMMUTABLE (cannot be changed).
// This is a key safety feature. You must explicitly opt-in to mutability.

fn main() {
    println!("=== Variables and Mutability ===\n");

    // ===== IMMUTABLE VARIABLES =====

    println!("--- Immutable Variables (Default) ---");

    let x = 5;
    println!("The value of x is: {}", x);

    // Cannot change x!
    // x = 6; // Error: cannot assign twice to immutable variable

    println!("x remains: {}", x);

    // Immutability helps prevent bugs
    let age = 25;
    println!("Age: {}", age);
    // age = 26; // Error!

    // ===== MUTABLE VARIABLES =====

    println!("\n--- Mutable Variables (with mut) ---");

    // Use 'mut' keyword to make a variable mutable
    let mut y = 5;
    println!("Initial value of y: {}", y);

    y = 6; // This is allowed!
    println!("Changed value of y: {}", y);

    y = y + 10;
    println!("Modified value of y: {}", y);

    // Practical example: counter
    let mut count = 0;
    println!("Count: {}", count);

    count += 1;
    println!("Count: {}", count);

    count += 1;
    println!("Count: {}", count);

    // ===== WHY IMMUTABILITY BY DEFAULT? =====

    println!("\n--- Benefits of Immutability ---");

    // 1. Prevents accidental changes
    let important_value = 42;
    // Later in code... we know it's still 42!
    println!("Important value (guaranteed): {}", important_value);

    // 2. Easier to reason about code
    let price = 100;
    let tax = price * 0.1;
    let total = price + tax;
    // price is still 100, we know nothing changed it
    println!("Price: {}, Tax: {}, Total: {}", price, tax, total);

    // 3. Better for concurrent programming (we'll learn later)
    // Immutable data can be safely shared across threads

    // ===== WHEN TO USE MUTABILITY =====

    println!("\n--- When to Use Mutability ---");

    // Use mut when you need to change a value
    let mut sum = 0;
    for i in 1..=5 {
        sum += i;
    }
    println!("Sum of 1 to 5: {}", sum);

    // Building up a string
    let mut message = String::from("Hello");
    message.push_str(", ");
    message.push_str("World");
    message.push('!');
    println!("Built message: {}", message);

    // Modifying through a loop
    let mut number = 1;
    println!("\nDoubling numbers:");
    for _ in 0..5 {
        println!("  {}", number);
        number *= 2;
    }

    // ===== TYPE MUST STAY THE SAME =====

    println!("\n--- Type Cannot Change ---");

    let mut value = 5;
    println!("Value: {}", value);

    value = 10; // OK: same type (i32)
    println!("Value: {}", value);

    // value = "hello"; // Error: expected i32, found &str
    // Mutability allows changing the VALUE, not the TYPE

    // ===== REASSIGNMENT VS MUTATION =====

    println!("\n--- Reassignment vs Mutation ---");

    // Immutable: cannot reassign
    let a = 5;
    // a = 10; // Error!

    // Mutable: can reassign
    let mut b = 5;
    b = 10; // OK
    println!("b = {}", b);

    // Mutable String: can mutate
    let mut s = String::from("hello");
    s.push_str(" world"); // Mutates the string in place
    println!("s = {}", s);

    // ===== MUTABLE REFERENCES =====

    println!("\n--- Mutable References ---");

    let mut x = 5;
    println!("x before: {}", x);

    // Pass mutable reference to function
    add_five(&mut x);
    println!("x after: {}", x);

    let mut text = String::from("Hello");
    uppercase_first_char(&mut text);
    println!("Modified text: {}", text);

    // ===== PATTERNS WITH MUTABILITY =====

    println!("\n--- Common Patterns ---");

    // Pattern 1: Accumulator
    let mut total = 0;
    let numbers = [1, 2, 3, 4, 5];
    for num in numbers.iter() {
        total += num;
    }
    println!("Total: {}", total);

    // Pattern 2: Builder pattern
    let mut builder = String::new();
    builder.push_str("Rust ");
    builder.push_str("is ");
    builder.push_str("awesome!");
    println!("Built: {}", builder);

    // Pattern 3: Update based on condition
    let mut score = 50;
    println!("Initial score: {}", score);

    if score < 100 {
        score += 10;
        println!("Bonus applied! Score: {}", score);
    }

    // Pattern 4: State machine
    let mut state = "start";
    println!("State: {}", state);

    state = "processing";
    println!("State: {}", state);

    state = "complete";
    println!("State: {}", state);

    // ===== DESTRUCTURING WITH MUTABILITY =====

    println!("\n--- Destructuring with mut ---");

    // Mutable tuple destructuring
    let (mut x, mut y) = (1, 2);
    println!("x: {}, y: {}", x, y);

    x += 10;
    y += 20;
    println!("x: {}, y: {}", x, y);

    // Partially mutable destructuring
    let (a, mut b) = (5, 10);
    // a = 6; // Error: a is immutable
    b = 20; // OK: b is mutable
    println!("a: {} (immutable), b: {} (mutable)", a, b);

    // ===== SHADOWING VS MUTABILITY =====

    println!("\n--- Difference from Shadowing ---");

    // Mutability: same variable, same type, different value
    let mut num = 5;
    println!("num: {}", num);
    num = 10;
    println!("num: {}", num);

    // Shadowing: new variable, can change type (see next topic!)
    let value = 5;
    let value = value + 5;  // This is shadowing, not mutation
    let value = "now a string"; // Can even change type with shadowing
    println!("value (shadowed): {}", value);

    // ===== BEST PRACTICES =====

    println!("\n--- Best Practices ---");

    // 1. Default to immutable
    let config = "production";
    println!("Config (immutable): {}", config);

    // 2. Use mut only when necessary
    let mut counter = 0;
    counter += 1;
    println!("Counter (needs mut): {}", counter);

    // 3. Smaller scope for mutable variables
    {
        let mut temp = vec![1, 2, 3];
        temp.push(4);
        println!("Temp vec: {:?}", temp);
    } // temp goes out of scope

    // 4. Consider if you need mutability or shadowing
    // Mutability: when updating the same value
    // Shadowing: when transforming to new value/type

    println!("\n=== Key Takeaways ===");
    println!("1. Variables are immutable by default");
    println!("2. Use 'mut' to make a variable mutable");
    println!("3. Immutability prevents bugs and aids reasoning");
    println!("4. Type cannot change, even with mut");
    println!("5. Use mutability when you need to update values");
    println!("6. Prefer immutability when possible");

    println!("\n=== End of Variables and Mutability Tutorial ===");
}

// Function that takes mutable reference
fn add_five(num: &mut i32) {
    *num += 5;
}

fn uppercase_first_char(s: &mut String) {
    if let Some(first) = s.chars().next() {
        let rest: String = s.chars().skip(1).collect();
        *s = format!("{}{}", first.to_uppercase(), rest);
    }
}
