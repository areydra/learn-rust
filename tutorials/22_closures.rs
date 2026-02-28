// Topic 22: Closures in Rust
//
// Closures are anonymous functions that can capture values from
// their environment. They're similar to lambdas in other languages.

fn main() {
    println!("=== Closures in Rust ===\n");

    // ===== BASIC CLOSURE SYNTAX =====

    println!("--- Basic Closure Syntax ---");

    // Closure stored in variable
    let add_one = |x| x + 1;
    println!("5 + 1 = {}", add_one(5));

    // Closure with type annotations
    let add_two = |x: i32| -> i32 { x + 2 };
    println!("5 + 2 = {}", add_two(5));

    // Closure with multiple statements
    let multiply = |x, y| {
        let result = x * y;
        result
    };
    println!("3 * 4 = {}", multiply(3, 4));

    // ===== CLOSURE TYPE INFERENCE =====

    println!("\n--- Type Inference ---");

    // Types are inferred from first use
    let double = |x| x * 2;
    println!("Double 10: {}", double(10));

    // Once inferred, type is fixed
    // double(3.14); // Error! Already inferred as integer

    // ===== CAPTURING ENVIRONMENT =====

    println!("\n--- Capturing Environment ---");

    let x = 5;

    // Closure captures x from environment
    let add_to_x = |y| x + y;
    println!("x + 3 = {}", add_to_x(3));

    // Multiple captures
    let a = 10;
    let b = 20;
    let sum_with_ab = |x| a + b + x;
    println!("10 + 20 + 5 = {}", sum_with_ab(5));

    // ===== CAPTURING BY REFERENCE =====

    println!("\n--- Capturing by Immutable Reference ---");

    let list = vec![1, 2, 3];

    // Closure borrows list immutably
    let only_borrows = || println!("  List: {:?}", list);

    println!("Before closure:");
    only_borrows();
    println!("After closure:");
    println!("  List still accessible: {:?}", list);

    // ===== CAPTURING BY MUTABLE REFERENCE =====

    println!("\n--- Capturing by Mutable Reference ---");

    let mut list = vec![1, 2, 3];

    // Closure borrows list mutably
    let mut borrows_mutably = || list.push(4);

    borrows_mutably();
    println!("  After closure: {:?}", list);

    // ===== TAKING OWNERSHIP =====

    println!("\n--- Taking Ownership with 'move' ---");

    let list = vec![1, 2, 3];

    // 'move' keyword forces closure to take ownership
    let consume = move || {
        println!("  Consumed: {:?}", list);
    };

    consume();
    // list is no longer accessible here!
    // println!("{:?}", list); // Error!

    // ===== FN TRAITS =====

    println!("\n--- Fn Traits ---");

    // Closures implement one or more traits:
    // - FnOnce: consumes captured variables (can only be called once)
    // - FnMut: mutably borrows captured variables
    // - Fn: immutably borrows captured variables

    let x = String::from("hello");

    // FnOnce: takes ownership
    let consume = move || {
        println!("  Consumed: {}", x);
        drop(x); // Explicitly consume x
    };
    consume();
    // consume(); // Error! Can only call FnOnce once

    // ===== CLOSURES AS PARAMETERS =====

    println!("\n--- Closures as Function Parameters ---");

    let double = |x| x * 2;
    let result = apply_operation(5, double);
    println!("Operation result: {}", result);

    // Inline closure
    let result = apply_operation(10, |x| x + 5);
    println!("Inline operation: {}", result);

    // ===== RETURNING CLOSURES =====

    println!("\n--- Returning Closures ---");

    let add_n = make_adder(10);
    println!("5 + 10 = {}", add_n(5));

    let multiply_n = make_multiplier(3);
    println!("4 * 3 = {}", multiply_n(4));

    // ===== CLOSURES WITH ITERATORS =====

    println!("\n--- Closures with Iterators ---");

    let numbers = vec![1, 2, 3, 4, 5];

    // map with closure
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("Doubled: {:?}", doubled);

    // filter with closure
    let evens: Vec<i32> = numbers.iter().filter(|&x| x % 2 == 0).cloned().collect();
    println!("Evens: {:?}", evens);

    // for_each with closure
    numbers.iter().for_each(|x| print!("{} ", x));
    println!();

    // ===== CLOSURE EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Sorting with custom closure
    let mut words = vec!["banana", "apple", "cherry"];
    words.sort_by(|a, b| a.cmp(b));
    println!("Sorted: {:?}", words);

    // Example 2: Custom comparison
    let mut numbers = vec![5, 2, 8, 1, 9];
    numbers.sort_by(|a, b| b.cmp(a)); // Reverse sort
    println!("Reverse sorted: {:?}", numbers);

    // Example 3: Find with closure
    let numbers = vec![1, 2, 3, 4, 5];
    let found = numbers.iter().find(|&&x| x > 3);
    println!("First > 3: {:?}", found);

    // Example 4: Accumulate with fold
    let sum: i32 = numbers.iter().fold(0, |acc, x| acc + x);
    println!("Sum: {}", sum);

    // ===== COMPLEX CAPTURES =====

    println!("\n--- Complex Capturing ---");

    let mut count = 0;

    // Closure captures and modifies count
    let mut increment = || {
        count += 1;
        println!("  Count: {}", count);
    };

    increment();
    increment();
    increment();

    println!("Final count: {}", count);

    // ===== CLOSURE PERFORMANCE =====

    println!("\n--- Closure Performance ---");

    // Closures are as fast as regular functions
    // Compiler optimizes them (often inlines)

    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter()
        .map(|x| x * 2)
        .filter(|x| x > &5)
        .sum();

    println!("Filtered sum: {}", sum);

    // ===== CACHING WITH CLOSURES =====

    println!("\n--- Caching Example ---");

    let mut expensive = Cacher::new(|x| {
        println!("  Calculating expensive operation...");
        x * x
    });

    println!("First call:");
    println!("Result: {}", expensive.value(5));

    println!("Second call (cached):");
    println!("Result: {}", expensive.value(5));

    println!("\n=== Key Takeaways ===");
    println!("1. Closures are anonymous functions");
    println!("2. Syntax: |params| expression");
    println!("3. Can capture environment variables");
    println!("4. Types are inferred from usage");
    println!("5. 'move' keyword takes ownership");
    println!("6. Implement Fn, FnMut, or FnOnce traits");
    println!("7. Common with iterators");
    println!("8. Zero-cost abstraction (no runtime overhead)");

    println!("\n=== End of Closures Tutorial ===");
}

// ===== CLOSURES AS PARAMETERS =====

fn apply_operation<F>(x: i32, operation: F) -> i32
where
    F: Fn(i32) -> i32,
{
    operation(x)
}

// ===== RETURNING CLOSURES =====

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_multiplier(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x * n
}

// ===== CACHER STRUCT =====

struct Cacher<T>
where
    T: Fn(i32) -> i32,
{
    calculation: T,
    value: Option<i32>,
}

impl<T> Cacher<T>
where
    T: Fn(i32) -> i32,
{
    fn new(calculation: T) -> Cacher<T> {
        Cacher {
            calculation,
            value: None,
        }
    }

    fn value(&mut self, arg: i32) -> i32 {
        match self.value {
            Some(v) => v,
            None => {
                let v = (self.calculation)(arg);
                self.value = Some(v);
                v
            }
        }
    }
}
