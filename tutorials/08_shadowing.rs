// Topic 08: Shadowing in Rust
//
// Shadowing allows you to declare a new variable with the same name as a previous variable.
// The new variable "shadows" the previous one.

fn main() {
    println!("=== Shadowing in Rust ===\n");

    // ===== BASIC SHADOWING =====

    println!("--- Basic Shadowing ---");

    let x = 5;
    println!("First x: {}", x);

    let x = x + 1;  // Shadows the first x
    println!("Second x: {}", x);

    let x = x * 2;  // Shadows the second x
    println!("Third x: {}", x);

    // Each 'let' creates a new variable, shadowing the previous one

    // ===== SHADOWING VS MUTABILITY =====

    println!("\n--- Shadowing vs Mutability ---");

    // With mutability: same variable, changed value
    let mut mut_value = 5;
    println!("Mutable value: {}", mut_value);
    mut_value = 10;
    println!("Mutable value changed: {}", mut_value);
    // mut_value = "hello"; // Error! Type cannot change

    // With shadowing: new variable, can change type!
    let shadow_value = 5;
    println!("Shadow value (i32): {}", shadow_value);
    let shadow_value = "hello";  // Completely new variable, different type!
    println!("Shadow value (str): {}", shadow_value);

    // ===== CHANGING TYPES WITH SHADOWING =====

    println!("\n--- Changing Types ---");

    // Original variable
    let spaces = "   ";
    println!("Spaces as string: '{}'", spaces);
    println!("Length: {}", spaces.len());

    // Shadow with different type
    let spaces = spaces.len();
    println!("Spaces as number: {}", spaces);

    // Another example
    let data = "42";
    println!("Data as string: {}", data);

    let data: i32 = data.parse().unwrap();
    println!("Data as integer: {}", data);

    let data = data * 2;
    println!("Data doubled: {}", data);

    // ===== TRANSFORMING VALUES =====

    println!("\n--- Transforming Values ---");

    // Common pattern: parse user input
    let input = "100";
    println!("Input (string): {}", input);

    let input: u32 = input.parse().expect("Not a number");
    println!("Input (number): {}", input);

    let input = input + 50;
    println!("Input + 50: {}", input);

    // Another transformation chain
    let result = "hello world";
    println!("Start: {}", result);

    let result = result.to_uppercase();
    println!("Uppercase: {}", result);

    let result = result.len();
    println!("Length: {}", result);

    // ===== SCOPE AND SHADOWING =====

    println!("\n--- Scope and Shadowing ---");

    let x = 1;
    println!("Outer x: {}", x);

    {
        let x = 2;  // Shadows in this scope only
        println!("Inner x: {}", x);

        let x = x + 10;  // Shadows again in this scope
        println!("Modified inner x: {}", x);
    } // Inner scope ends

    println!("Back to outer x: {}", x); // Original x is back!

    // More complex scope example
    let value = 5;
    println!("\nOuter value: {}", value);

    {
        println!("  Inner scope - value: {}", value); // Can see outer

        let value = 10; // Shadow in inner scope
        println!("  Shadowed in inner: {}", value);

        {
            let value = 20; // Shadow in even deeper scope
            println!("    Deepest scope - value: {}", value);
        }

        println!("  Back to middle scope: {}", value);
    }

    println!("Back to outer: {}", value);

    // ===== IMMUTABILITY WITH SHADOWING =====

    println!("\n--- Immutability with Shadowing ---");

    // Each shadowed variable can be immutable
    let count = 0;
    // count = 1; // Error! count is immutable

    let count = count + 1; // But we can shadow it
    println!("Count: {}", count);

    let count = count + 1; // Shadow again
    println!("Count: {}", count);

    // count is still immutable at each step
    // count = count + 1; // Error!

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Processing user input
    println!("\nExample 1: Processing input");
    let user_input = "  42  ";
    println!("Raw input: '{}'", user_input);

    let user_input = user_input.trim();
    println!("Trimmed: '{}'", user_input);

    let user_input: i32 = user_input.parse().unwrap_or(0);
    println!("Parsed: {}", user_input);

    // Example 2: Building up a value
    println!("\nExample 2: Building a value");
    let price = 100;
    println!("Base price: ${}", price);

    let price = price as f64;  // Convert to float
    let price = price * 1.08;   // Add tax
    let price = (price * 100.0).round() / 100.0;  // Round to 2 decimals
    println!("Final price: ${:.2}", price);

    // Example 3: Progressive calculation
    println!("\nExample 3: Progressive calculation");
    let x = 5;
    println!("x = {}", x);

    let x = x + 5;
    println!("x = x + 5 = {}", x);

    let x = x * 2;
    println!("x = x * 2 = {}", x);

    let x = x - 3;
    println!("x = x - 3 = {}", x);

    // ===== SHADOWING IN FUNCTIONS =====

    println!("\n--- Shadowing in Functions ---");

    let initial = 10;
    let final_result = process_value(initial);
    println!("Initial: {}, Final: {}", initial, final_result);

    // ===== SHADOWING WITH PATTERN MATCHING =====

    println!("\n--- Shadowing with Patterns ---");

    let tuple = (1, 2, 3);
    println!("Tuple: {:?}", tuple);

    // Shadow by destructuring
    let (tuple, y, z) = tuple;
    // Now 'tuple' refers to the first element!
    println!("tuple is now: {}", tuple);
    println!("y: {}, z: {}", y, z);

    // ===== WHEN TO USE SHADOWING =====

    println!("\n--- When to Use Shadowing ---");

    println!("\nUse shadowing when:");
    println!("1. Converting types (string -> number)");
    println!("2. Transforming values (raw input -> processed)");
    println!("3. You want immutability but need to update");
    println!("4. Different stages of computation need same name");

    println!("\nUse mutability when:");
    println!("1. Same type, just updating value");
    println!("2. Performance critical (avoid allocations)");
    println!("3. Clear that it's the 'same' variable being modified");

    // ===== SHADOWING AND CLARITY =====

    println!("\n--- Code Clarity ---");

    // Sometimes shadowing makes code clearer
    let temperature_f = 72;
    let temperature_c = (temperature_f - 32) * 5 / 9;
    println!("Temperature: {}°F = {}°C", temperature_f, temperature_c);

    // With shadowing (reusing name for converted value)
    let temperature = 72;
    println!("Temperature: {}°F", temperature);
    let temperature = (temperature - 32) * 5 / 9;
    println!("Temperature: {}°C", temperature);

    // ===== MULTIPLE SHADOWS IN CHAIN =====

    println!("\n--- Chaining Shadows ---");

    let value = "123";
    let value = value.trim();
    let value: i32 = value.parse().unwrap();
    let value = value * 2;
    let value = format!("Result: {}", value);
    println!("{}", value);

    println!("\n=== Key Takeaways ===");
    println!("1. Shadowing creates a new variable with the same name");
    println!("2. Use 'let' to shadow (creates new variable)");
    println!("3. Can change type when shadowing");
    println!("4. Each shadow can have different mutability");
    println!("5. Shadowing is scope-based");
    println!("6. Different from mutability (mut)");
    println!("7. Useful for transformations and type conversions");

    println!("\n=== End of Shadowing Tutorial ===");
}

fn process_value(val: i32) -> i32 {
    // Shadowing within function
    let val = val * 2;
    println!("  Doubled: {}", val);

    let val = val + 10;
    println!("  Added 10: {}", val);

    let val = val / 2;
    println!("  Halved: {}", val);

    val  // Return final shadowed value
}
