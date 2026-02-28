// Topic 04: Ownership in Rust
//
// Ownership is Rust's most unique feature. It enables memory safety
// without a garbage collector. Understanding ownership is key to mastering Rust.
//
// Three Rules of Ownership:
// 1. Each value in Rust has a variable that's called its owner
// 2. There can only be one owner at a time
// 3. When the owner goes out of scope, the value will be dropped

fn main() {
    println!("=== Ownership in Rust ===\n");

    // ===== THE STACK AND THE HEAP =====

    println!("--- Stack vs Heap ---");

    // Simple types (known size) are stored on the stack
    let x = 5;  // Stored on stack
    let y = x;  // Copy of value on stack
    println!("x = {}, y = {}", x, y); // Both are still valid!

    // Stack data: Fixed size, fast, LIFO (Last In First Out)
    // Heap data: Dynamic size, slower, allocated at runtime

    // ===== OWNERSHIP WITH HEAP DATA =====

    println!("\n--- Ownership Transfer (Move) ---");

    // String is stored on the heap (dynamic size)
    let s1 = String::from("hello");
    println!("s1 = {}", s1);

    // This MOVES ownership from s1 to s2
    let s2 = s1;
    println!("s2 = {}", s2);

    // s1 is no longer valid! This would error:
    // println!("s1 = {}", s1); // Error: value borrowed after move

    println!("s1 has been moved to s2, s1 is no longer valid");

    // ===== WHY MOVE HAPPENS =====

    println!("\n--- Why Ownership Transfer? ---");

    // When we do s2 = s1, Rust doesn't deep copy the heap data
    // Instead, it transfers ownership to prevent double-free errors
    // This is called a "move"

    let original = String::from("Rust");
    let moved = original;
    // original is now invalid
    println!("Ownership moved: {}", moved);

    // ===== CLONE FOR DEEP COPY =====

    println!("\n--- Deep Copy with Clone ---");

    // If you really need a deep copy, use clone()
    let s1 = String::from("hello");
    let s2 = s1.clone();  // Explicitly copy heap data

    println!("s1 = {}, s2 = {}", s1, s2); // Both are valid!
    println!("Both strings exist independently");

    // ===== COPY TRAIT =====

    println!("\n--- Copy Trait ---");

    // Simple types implement the Copy trait
    // They are copied instead of moved

    let x = 5;
    let y = x;  // x is copied to y
    println!("x = {}, y = {}", x, y); // Both valid!

    // Types that implement Copy:
    // - All integer types (i32, u64, etc.)
    // - Boolean (bool)
    // - Floating point (f32, f64)
    // - Character (char)
    // - Tuples containing only Copy types

    let tuple = (5, true, 'a');
    let tuple_copy = tuple;
    println!("Original tuple: {:?}", tuple); // Still valid!
    println!("Copied tuple: {:?}", tuple_copy);

    // ===== OWNERSHIP AND FUNCTIONS =====

    println!("\n--- Ownership and Functions ---");

    let s = String::from("hello");
    takes_ownership(s);  // s's ownership is moved into the function
    // s is no longer valid here!
    // println!("{}", s); // Error!

    println!("String ownership was moved to function");

    let x = 5;
    makes_copy(x);  // x is copied (i32 implements Copy)
    println!("x is still valid: {}", x); // Still works!

    // ===== RETURN VALUES AND OWNERSHIP =====

    println!("\n--- Return Values Transfer Ownership ---");

    let s1 = gives_ownership();  // Function returns and transfers ownership
    println!("Received ownership: {}", s1);

    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);  // s2 moved in, return value moved to s3
    // s2 is invalid, s3 is valid
    println!("Returned ownership: {}", s3);

    // ===== OWNERSHIP PATTERNS =====

    println!("\n--- Common Ownership Patterns ---");

    // Pattern 1: Create and immediately pass ownership
    process_string(String::from("immediate"));

    // Pattern 2: Return ownership after processing
    let result = create_and_return();
    println!("Created: {}", result);

    // Pattern 3: Take and return (to keep using the value)
    let mut text = String::from("hello");
    text = append_world(text);
    println!("Modified: {}", text);

    // ===== SCOPE AND DROP =====

    println!("\n--- Scope and Automatic Cleanup ---");

    {
        let s = String::from("inner scope");
        println!("Inside scope: {}", s);
    } // s goes out of scope and is dropped here (memory freed)

    // s is not valid here

    demonstrate_scope();

    // ===== MULTIPLE OWNERSHIP TRANSFERS =====

    println!("\n--- Chaining Ownership Transfers ---");

    let s = String::from("start");
    let s = process_and_return(s);
    let s = process_and_return(s);
    let s = process_and_return(s);
    println!("After multiple transfers: {}", s);

    println!("\n=== Key Takeaways ===");
    println!("1. Stack data (fixed size) is COPIED");
    println!("2. Heap data (dynamic size) is MOVED");
    println!("3. Use clone() for deep copy of heap data");
    println!("4. Passing to functions transfers ownership (unless Copy)");
    println!("5. Returning from functions transfers ownership");
    println!("6. Values are dropped when they go out of scope");

    println!("\n=== End of Ownership Tutorial ===");
}

// Function that takes ownership
fn takes_ownership(some_string: String) {
    println!("Inside function: {}", some_string);
} // some_string goes out of scope and is dropped

// Function that copies (because i32 implements Copy)
fn makes_copy(some_integer: i32) {
    println!("Inside function: {}", some_integer);
} // some_integer goes out of scope, but nothing special happens (it's just a copy)

// Function that gives ownership
fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string  // Return value transfers ownership to caller
}

// Function that takes and gives back ownership
fn takes_and_gives_back(a_string: String) -> String {
    println!("Processing: {}", a_string);
    a_string  // Return value transfers ownership back
}

// Process string (takes ownership, doesn't return)
fn process_string(s: String) {
    println!("Processing: {}", s);
    // s is dropped here
}

// Create and return
fn create_and_return() -> String {
    String::from("created")
}

// Take, modify, and return
fn append_world(mut s: String) -> String {
    s.push_str(" world");
    s
}

// Demonstrate scope
fn demonstrate_scope() {
    let outer = String::from("outer");

    {
        let inner = String::from("inner");
        println!("Can access both - outer: {}, inner: {}", outer, inner);
    } // inner is dropped here

    println!("Only outer accessible: {}", outer);
} // outer is dropped here

// Process and return (for chaining)
fn process_and_return(s: String) -> String {
    println!("  Processing: {}", s);
    s // Return ownership
}
