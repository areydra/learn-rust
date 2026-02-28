// Topic 01: Primitive Data Types in Rust
//
// Rust has several primitive data types that are built into the language.
// These are the building blocks for all data manipulation in Rust.

fn main() {
    println!("=== Primitive Data Types in Rust ===\n");

    // ===== INTEGER TYPES =====
    // Integers are whole numbers without decimal points
    // Signed integers (can be positive or negative): i8, i16, i32, i64, i128, isize
    // Unsigned integers (only positive): u8, u16, u32, u64, u128, usize

    println!("--- Integers ---");

    // i32 is the default integer type (signed 32-bit)
    let default_int = 42;
    println!("Default integer: {}", default_int);

    // Explicitly typed integers
    let small_signed: i8 = -128;      // Range: -128 to 127
    let small_unsigned: u8 = 255;     // Range: 0 to 255
    let normal_signed: i32 = -1000;   // Range: -2,147,483,648 to 2,147,483,647
    let large_unsigned: u64 = 10_000; // Using _ for readability

    println!("i8 (signed 8-bit): {}", small_signed);
    println!("u8 (unsigned 8-bit): {}", small_unsigned);
    println!("i32 (signed 32-bit): {}", normal_signed);
    println!("u64 (unsigned 64-bit): {}", large_unsigned);

    // isize and usize depend on computer architecture (32-bit or 64-bit)
    let arch_size: usize = 100; // Used for indexing collections
    println!("usize (arch-dependent): {}", arch_size);

    // Number literals with different bases
    let decimal = 98_222;        // Decimal
    let hex = 0xff;              // Hexadecimal
    let octal = 0o77;            // Octal
    let binary = 0b1111_0000;    // Binary
    let byte = b'A';             // Byte (u8 only)

    println!("\nNumber literals:");
    println!("Decimal: {}", decimal);
    println!("Hex: {}", hex);
    println!("Octal: {}", octal);
    println!("Binary: {}", binary);
    println!("Byte (u8): {}", byte);

    // ===== FLOATING-POINT TYPES =====
    // Numbers with decimal points
    // f32: 32-bit floating point
    // f64: 64-bit floating point (default, more precise)

    println!("\n--- Floating-Point Numbers ---");

    let default_float = 3.14;       // f64 by default
    let explicit_f32: f32 = 2.718;
    let explicit_f64: f64 = 1.414;

    println!("Default float (f64): {}", default_float);
    println!("f32: {}", explicit_f32);
    println!("f64: {}", explicit_f64);

    // Scientific notation
    let scientific = 1.5e10; // 1.5 * 10^10
    println!("Scientific notation: {}", scientific);

    // ===== BOOLEAN TYPE =====
    // bool can be true or false

    println!("\n--- Boolean ---");

    let is_rust_fun: bool = true;
    let is_learning_hard = false; // Type inference

    println!("Is Rust fun? {}", is_rust_fun);
    println!("Is learning hard? {}", is_learning_hard);

    // Booleans are often used in conditionals
    let comparison = 5 > 3;
    println!("5 > 3 is: {}", comparison);

    // ===== CHARACTER TYPE =====
    // char represents a single Unicode character (4 bytes)
    // Uses single quotes (unlike strings which use double quotes)

    println!("\n--- Characters ---");

    let letter: char = 'A';
    let emoji: char = '😊';
    let chinese: char = '中';
    let number_char: char = '7';

    println!("Letter: {}", letter);
    println!("Emoji: {}", emoji);
    println!("Chinese character: {}", chinese);
    println!("Number as char: {}", number_char);

    // Note: char is 4 bytes because it can represent any Unicode scalar value
    println!("Size of char: {} bytes", std::mem::size_of::<char>());

    // ===== NUMERIC OPERATIONS =====

    println!("\n--- Numeric Operations ---");

    // Addition
    let sum = 5 + 10;
    println!("5 + 10 = {}", sum);

    // Subtraction
    let difference = 95 - 5;
    println!("95 - 5 = {}", difference);

    // Multiplication
    let product = 4 * 30;
    println!("4 * 30 = {}", product);

    // Division
    let quotient = 56 / 2;
    let quotient_float = 56.0 / 2.0;
    println!("56 / 2 = {} (integer division)", quotient);
    println!("56.0 / 2.0 = {} (float division)", quotient_float);

    // Integer division truncates
    let truncated = 5 / 2;  // Results in 2, not 2.5
    println!("5 / 2 = {} (truncated)", truncated);

    // Remainder (modulo)
    let remainder = 43 % 5;
    println!("43 % 5 = {}", remainder);

    // ===== TYPE CONVERSION =====

    println!("\n--- Type Conversion ---");

    // Rust doesn't do automatic type conversion (no implicit coercion)
    // You must explicitly convert (cast) between types

    let integer = 65;
    let float = integer as f64;
    let character = integer as u8 as char; // 65 is 'A' in ASCII

    println!("Integer: {}", integer);
    println!("As float: {}", float);
    println!("As char: {}", character);

    // Float to integer (truncates decimal part)
    let pi = 3.14159;
    let truncated_pi = pi as i32;
    println!("Pi: {} -> Truncated: {}", pi, truncated_pi);

    // ===== MAX AND MIN VALUES =====

    println!("\n--- Type Limits ---");

    println!("i8 min: {}, max: {}", i8::MIN, i8::MAX);
    println!("u8 min: {}, max: {}", u8::MIN, u8::MAX);
    println!("i32 min: {}, max: {}", i32::MIN, i32::MAX);
    println!("u32 min: {}, max: {}", u32::MIN, u32::MAX);
    println!("f32 min: {}, max: {}", f32::MIN, f32::MAX);
    println!("f64 min: {}, max: {}", f64::MIN, f64::MAX);

    println!("\n=== End of Primitive Types Tutorial ===");
}
