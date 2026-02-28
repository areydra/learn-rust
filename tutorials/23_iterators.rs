// Topic 23: Iterators in Rust
//
// Iterators allow you to process sequences of elements.
// They're a zero-cost abstraction - as fast as hand-written loops!

fn main() {
    println!("=== Iterators in Rust ===\n");

    // ===== CREATING ITERATORS =====

    println!("--- Creating Iterators ---");

    let v = vec![1, 2, 3];

    // Create iterator
    let mut iter = v.iter();

    // Manually call next()
    println!("First: {:?}", iter.next());
    println!("Second: {:?}", iter.next());
    println!("Third: {:?}", iter.next());
    println!("Fourth: {:?}", iter.next()); // None

    // ===== ITER METHODS =====

    println!("\n--- Different Iterator Methods ---");

    let v = vec![1, 2, 3];

    // iter() - immutable references
    for item in v.iter() {
        println!("  &item: {}", item);
    }

    // iter_mut() - mutable references
    let mut v = vec![1, 2, 3];
    for item in v.iter_mut() {
        *item *= 2;
    }
    println!("After iter_mut: {:?}", v);

    // into_iter() - takes ownership
    let v = vec![1, 2, 3];
    for item in v.into_iter() {
        println!("  owned item: {}", item);
    }
    // v is no longer accessible here!

    // ===== FOR LOOPS USE ITERATORS =====

    println!("\n--- For Loops and Iterators ---");

    let v = vec![1, 2, 3];

    // This:
    for item in &v {
        println!("  {}", item);
    }

    // Is the same as:
    let mut iter = v.iter();
    while let Some(item) = iter.next() {
        println!("  {}", item);
    }

    // ===== ITERATOR ADAPTERS =====

    println!("\n--- Iterator Adapters (Lazy) ---");

    let v = vec![1, 2, 3];

    // map - transform each element
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("Doubled: {:?}", doubled);

    // filter - keep elements matching predicate
    let evens: Vec<i32> = v.iter()
        .filter(|&x| x % 2 == 0)
        .cloned()
        .collect();
    println!("Evens: {:?}", evens);

    // Chaining adapters
    let result: Vec<i32> = v.iter()
        .map(|x| x * 2)
        .filter(|x| x > &3)
        .cloned()
        .collect();
    println!("Chained: {:?}", result);

    // ===== CONSUMING ADAPTERS =====

    println!("\n--- Consuming Adapters ---");

    let v = vec![1, 2, 3, 4, 5];

    // sum - add all elements
    let sum: i32 = v.iter().sum();
    println!("Sum: {}", sum);

    // collect - gather into collection
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("Collected: {:?}", doubled);

    // count - count elements
    let count = v.iter().count();
    println!("Count: {}", count);

    // any - check if any element matches
    let has_five = v.iter().any(|&x| x == 5);
    println!("Has 5? {}", has_five);

    // all - check if all elements match
    let all_positive = v.iter().all(|&x| x > 0);
    println!("All positive? {}", all_positive);

    // ===== FIND AND POSITION =====

    println!("\n--- Find and Position ---");

    let numbers = vec![1, 2, 3, 4, 5];

    // find - first element matching predicate
    let found = numbers.iter().find(|&&x| x > 3);
    println!("First > 3: {:?}", found);

    // position - index of first match
    let pos = numbers.iter().position(|&x| x == 3);
    println!("Position of 3: {:?}", pos);

    // max and min
    let max = numbers.iter().max();
    let min = numbers.iter().min();
    println!("Max: {:?}, Min: {:?}", max, min);

    // ===== FOLD AND REDUCE =====

    println!("\n--- Fold (Accumulate) ---");

    let numbers = vec![1, 2, 3, 4, 5];

    // fold - accumulate with initial value
    let sum = numbers.iter().fold(0, |acc, x| acc + x);
    println!("Sum (fold): {}", sum);

    // Product
    let product = numbers.iter().fold(1, |acc, x| acc * x);
    println!("Product: {}", product);

    // Building a string
    let words = vec!["Hello", "world", "from", "Rust"];
    let sentence = words.iter()
        .fold(String::new(), |mut acc, word| {
            if !acc.is_empty() {
                acc.push(' ');
            }
            acc.push_str(word);
            acc
        });
    println!("Sentence: {}", sentence);

    // ===== TAKE AND SKIP =====

    println!("\n--- Take and Skip ---");

    let numbers: Vec<i32> = (1..=10).collect();
    println!("Original: {:?}", numbers);

    // take - first n elements
    let first_five: Vec<i32> = numbers.iter().take(5).cloned().collect();
    println!("First 5: {:?}", first_five);

    // skip - skip n elements
    let after_five: Vec<i32> = numbers.iter().skip(5).cloned().collect();
    println!("After 5: {:?}", after_five);

    // Combine take and skip
    let middle: Vec<i32> = numbers.iter()
        .skip(3)
        .take(4)
        .cloned()
        .collect();
    println!("Middle (skip 3, take 4): {:?}", middle);

    // ===== ZIP =====

    println!("\n--- Zip (Combine Iterators) ---");

    let names = vec!["Alice", "Bob", "Charlie"];
    let scores = vec![95, 87, 92];

    let combined: Vec<(&str, i32)> = names.iter()
        .cloned()
        .zip(scores.iter().cloned())
        .collect();

    for (name, score) in combined {
        println!("  {}: {}", name, score);
    }

    // ===== ENUMERATE =====

    println!("\n--- Enumerate (With Index) ---");

    let fruits = vec!["apple", "banana", "cherry"];

    for (i, fruit) in fruits.iter().enumerate() {
        println!("  {}: {}", i, fruit);
    }

    // ===== CYCLE AND REPEAT =====

    println!("\n--- Cycle (Repeat Forever) ---");

    let v = vec![1, 2, 3];
    let first_10: Vec<i32> = v.iter()
        .cycle()
        .take(10)
        .cloned()
        .collect();
    println!("Cycled: {:?}", first_10);

    // ===== FLAT_MAP =====

    println!("\n--- Flat Map (Flatten) ---");

    let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
    let flattened: Vec<i32> = nested.iter()
        .flat_map(|v| v.iter())
        .cloned()
        .collect();
    println!("Flattened: {:?}", flattened);

    // ===== CUSTOM ITERATORS =====

    println!("\n--- Custom Iterator ---");

    let counter = Counter::new(5);
    for n in counter {
        println!("  Count: {}", n);
    }

    // ===== PERFORMANCE =====

    println!("\n--- Iterator Performance ---");

    // Iterators are zero-cost abstractions!
    // This iterator chain:
    let v = vec![1, 2, 3, 4, 5];
    let sum: i32 = v.iter()
        .map(|x| x * 2)
        .filter(|x| x > &5)
        .sum();

    // Is as fast as this hand-written loop:
    let mut sum_manual = 0;
    for x in &v {
        let doubled = x * 2;
        if doubled > 5 {
            sum_manual += doubled;
        }
    }

    println!("Iterator sum: {}", sum);
    println!("Manual sum: {}", sum_manual);

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: Processing strings
    let text = "hello world";
    let uppercase: String = text.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_uppercase().next().unwrap())
        .collect();
    println!("Uppercase (no spaces): {}", uppercase);

    // Example 2: Finding matches
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let even_squares: Vec<i32> = numbers.iter()
        .filter(|&n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("Even squares: {:?}", even_squares);

    // Example 3: Grouping and counting
    let words = vec!["apple", "banana", "apricot", "blueberry", "avocado"];
    let a_words: Vec<&&str> = words.iter()
        .filter(|word| word.starts_with('a'))
        .collect();
    println!("Words starting with 'a': {:?}", a_words);

    println!("\n=== Key Takeaways ===");
    println!("1. Iterators process sequences of elements");
    println!("2. iter(), iter_mut(), into_iter()");
    println!("3. Adapters are lazy (map, filter, etc.)");
    println!("4. Consumers execute the chain (collect, sum, etc.)");
    println!("5. Zero-cost abstraction (no runtime overhead)");
    println!("6. Chainable for expressive code");
    println!("7. Can create custom iterators");
    println!("8. Prefer iterators over manual loops");

    println!("\n=== End of Iterators Tutorial ===");
}

// ===== CUSTOM ITERATOR =====

struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Counter {
        Counter { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}
