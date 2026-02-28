// Topic 05: Borrowing and References in Rust
//
// Borrowing allows you to refer to a value without taking ownership.
// This is done through references.
//
// Rules of References:
// 1. At any given time, you can have either ONE mutable reference
//    OR any number of immutable references
// 2. References must always be valid (no dangling references)

fn main() {
    println!("=== Borrowing and References ===\n");

    // ===== THE PROBLEM: WITHOUT BORROWING =====

    println!("--- Without Borrowing (Ownership Issues) ---");

    let s1 = String::from("hello");
    let len = calculate_length_ownership(s1);
    // s1 is no longer valid here!
    // println!("The length of '{}' is {}", s1, len); // Error!
    println!("Length calculated: {}", len);
    println!("But we lost access to the string!\n");

    // ===== THE SOLUTION: REFERENCES =====

    println!("--- With Borrowing (References) ---");

    let s1 = String::from("hello");
    let len = calculate_length(&s1);  // & creates a reference
    println!("The length of '{}' is {}", s1, len); // s1 is still valid!

    // ===== IMMUTABLE REFERENCES =====

    println!("\n--- Immutable References ---");

    let s = String::from("hello");

    // Multiple immutable references are allowed
    let r1 = &s;
    let r2 = &s;
    let r3 = &s;

    println!("r1: {}, r2: {}, r3: {}", r1, r2, r3);
    println!("Original s: {}", s); // Still accessible!

    // References don't take ownership
    print_string(&s);
    print_string(&s);  // Can use s multiple times
    println!("s is still valid: {}", s);

    // ===== MUTABLE REFERENCES =====

    println!("\n--- Mutable References ---");

    let mut s = String::from("hello");
    println!("Before: {}", s);

    // Create a mutable reference with &mut
    change(&mut s);
    println!("After: {}", s);

    // Mutable references can modify the value
    let mut num = 5;
    println!("Before: {}", num);
    increment(&mut num);
    println!("After: {}", num);

    // ===== REFERENCE RULES: ONE MUTABLE OR MANY IMMUTABLE =====

    println!("\n--- Reference Rules ---");

    let mut s = String::from("hello");

    // Rule 1: Only ONE mutable reference at a time
    let r1 = &mut s;
    r1.push_str(" world");
    println!("Modified: {}", r1);

    // Can't have another mutable reference while r1 exists
    // let r2 = &mut s; // Error! Can't borrow as mutable more than once

    // But we can after r1's scope ends
    let r2 = &mut s;
    r2.push_str("!");
    println!("Modified again: {}", r2);

    // ===== MIXING IMMUTABLE AND MUTABLE REFERENCES =====

    println!("\n--- Cannot Mix Mutable and Immutable ---");

    let mut s = String::from("hello");

    let r1 = &s; // Immutable reference
    let r2 = &s; // Another immutable reference
    println!("r1: {}, r2: {}", r1, r2);

    // Can't create mutable reference while immutable ones exist
    // let r3 = &mut s; // Error!
    // println!("{}, {}, {}", r1, r2, r3);

    // But this works (immutable refs are no longer used after this)
    // Now we can create a mutable reference
    let r3 = &mut s;
    r3.push_str(" world");
    println!("r3: {}", r3);

    // ===== REFERENCE SCOPE =====

    println!("\n--- Reference Scope ---");

    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{} and {}", r1, r2);
    // r1 and r2 are no longer used after this point

    let r3 = &mut s; // This is OK! r1 and r2 are out of scope
    r3.push_str("!");
    println!("{}", r3);

    // ===== DANGLING REFERENCES (PREVENTED) =====

    println!("\n--- No Dangling References ---");

    // Rust prevents dangling references at compile time
    let reference = no_dangle();
    println!("Safe reference: {}", reference);

    // This would not compile:
    // let reference = dangle(); // Error! Returns reference to dropped value

    // ===== DEREFERENCING =====

    println!("\n--- Dereferencing ---");

    let x = 5;
    let r = &x;  // Reference to x

    // Access value through reference (automatic dereferencing in many cases)
    println!("Reference: {}", r);

    // Explicit dereference with *
    println!("Dereferenced: {}", *r);

    // Comparing references
    assert_eq!(5, *r);
    println!("Assertion passed: *r equals 5");

    // ===== REFERENCES WITH FUNCTIONS =====

    println!("\n--- References with Functions ---");

    let s = String::from("hello");

    // Pass by immutable reference
    let len = length(&s);
    let first = first_char(&s);

    println!("String: '{}', Length: {}, First: {}", s, len, first);

    // Pass by mutable reference
    let mut text = String::from("hello");
    append_exclamation(&mut text);
    println!("Modified: {}", text);

    // ===== MULTIPLE PARAMETERS =====

    println!("\n--- Multiple References ---");

    let s1 = String::from("hello");
    let s2 = String::from("world");

    let longer = longest(&s1, &s2);
    println!("Longer string: {}", longer);

    // Both original strings still valid
    println!("s1: {}, s2: {}", s1, s2);

    // ===== RETURNING REFERENCES =====

    println!("\n--- Returning References ---");

    let s1 = String::from("hello");
    let s2 = String::from("world!");

    let result = longest(&s1, &s2);
    println!("Longest: {}", result);

    println!("\n=== Key Takeaways ===");
    println!("1. & creates a reference (borrows without taking ownership)");
    println!("2. &mut creates a mutable reference");
    println!("3. Can have multiple immutable references OR one mutable reference");
    println!("4. Cannot mix mutable and immutable references");
    println!("5. References must always be valid (no dangling references)");
    println!("6. References don't own the data they point to");

    println!("\n=== End of Borrowing Tutorial ===");
}

// Takes ownership (not ideal)
fn calculate_length_ownership(s: String) -> usize {
    s.len()
} // s is dropped here

// Uses borrowing (better!)
fn calculate_length(s: &String) -> usize {
    s.len()
} // s is not dropped because we don't own it

// Takes immutable reference
fn print_string(s: &String) {
    println!("Printing: {}", s);
}

// Takes mutable reference
fn change(s: &mut String) {
    s.push_str(" world");
}

fn increment(num: &mut i32) {
    *num += 1;  // Dereference to modify
}

// This function is safe - returns owned String, not a reference
fn no_dangle() -> String {
    let s = String::from("hello");
    s  // Transfer ownership out
}

// This would not compile! Uncomment to see the error:
/*
fn dangle() -> &String {
    let s = String::from("hello");
    &s  // Error! Returns reference to s, which will be dropped
}  // s is dropped, reference would be dangling
*/

// Function taking immutable reference
fn length(s: &String) -> usize {
    s.len()
}

fn first_char(s: &String) -> char {
    s.chars().next().unwrap_or(' ')
}

// Function taking mutable reference
fn append_exclamation(s: &mut String) {
    s.push_str("!!!");
}

// Function taking multiple references
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}
