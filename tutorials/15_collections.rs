// Topic 15: Collection Types in Rust
//
// Rust's standard library includes several collection types.
// The most common are: Vec<T>, HashMap<K, V>, and HashSet<T>

use std::collections::HashMap;
use std::collections::HashSet;

fn main() {
    println!("=== Collection Types in Rust ===\n");

    // ===== VECTORS - Vec<T> =====

    println!("--- Vectors (Dynamic Arrays) ---");

    // Creating vectors
    let mut v1: Vec<i32> = Vec::new();
    let mut v2 = vec![1, 2, 3]; // vec! macro

    println!("Empty vector: {:?}", v1);
    println!("Vector with values: {:?}", v2);

    // Adding elements
    v1.push(10);
    v1.push(20);
    v1.push(30);
    println!("After push: {:?}", v1);

    // Accessing elements
    let first = v2[0];
    println!("First element: {}", first);

    // Safe access with get()
    match v2.get(1) {
        Some(value) => println!("Second element: {}", value),
        None => println!("No element at index 1"),
    }

    // Out of bounds
    match v2.get(10) {
        Some(value) => println!("Element: {}", value),
        None => println!("Index 10 out of bounds"),
    }

    // ===== VECTOR OPERATIONS =====

    println!("\n--- Vector Operations ---");

    let mut nums = vec![1, 2, 3, 4, 5];
    println!("Original: {:?}", nums);

    // Length
    println!("Length: {}", nums.len());

    // Pop (remove last)
    if let Some(last) = nums.pop() {
        println!("Popped: {}", last);
    }
    println!("After pop: {:?}", nums);

    // Insert at index
    nums.insert(2, 99);
    println!("After insert(2, 99): {:?}", nums);

    // Remove at index
    let removed = nums.remove(2);
    println!("Removed: {}", removed);
    println!("After remove: {:?}", nums);

    // Contains
    if nums.contains(&3) {
        println!("Vector contains 3");
    }

    // Clear
    let mut temp = vec![1, 2, 3];
    temp.clear();
    println!("After clear: {:?}", temp);

    // ===== ITERATING OVER VECTORS =====

    println!("\n--- Iterating Over Vectors ---");

    let v = vec![10, 20, 30];

    // Immutable iteration
    for value in &v {
        println!("  Value: {}", value);
    }

    // Mutable iteration
    let mut v = vec![1, 2, 3];
    for value in &mut v {
        *value *= 2; // Dereference and multiply
    }
    println!("Doubled: {:?}", v);

    // With index
    let v = vec!["a", "b", "c"];
    for (i, value) in v.iter().enumerate() {
        println!("  Index {}: {}", i, value);
    }

    // ===== VECTORS WITH ENUMS =====

    println!("\n--- Vectors with Different Types (Using Enums) ---");

    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Float(10.12),
        SpreadsheetCell::Text(String::from("blue")),
    ];

    for cell in &row {
        println!("  Cell: {:?}", cell);
    }

    // ===== HASHMAP - HashMap<K, V> =====

    println!("\n--- HashMap (Key-Value Pairs) ---");

    // Creating HashMap
    let mut scores: HashMap<String, i32> = HashMap::new();

    // Inserting values
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 50);

    println!("Scores: {:?}", scores);

    // Accessing values
    let team = String::from("Blue");
    match scores.get(&team) {
        Some(score) => println!("{} team score: {}", team, score),
        None => println!("Team not found"),
    }

    // ===== HASHMAP OPERATIONS =====

    println!("\n--- HashMap Operations ---");

    let mut map = HashMap::new();
    map.insert("apple", 3);
    map.insert("banana", 5);
    map.insert("orange", 2);

    println!("Map: {:?}", map);

    // Check if key exists
    if map.contains_key("apple") {
        println!("Map contains 'apple'");
    }

    // Update value
    map.insert("apple", 10); // Overwrites
    println!("After update: {:?}", map);

    // Remove
    map.remove("banana");
    println!("After remove: {:?}", map);

    // Length
    println!("Map length: {}", map.len());

    // ===== ITERATING OVER HASHMAP =====

    println!("\n--- Iterating Over HashMap ---");

    let mut scores = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob", 87);
    scores.insert("Charlie", 92);

    for (name, score) in &scores {
        println!("  {}: {}", name, score);
    }

    // ===== ENTRY API =====

    println!("\n--- Entry API (Update or Insert) ---");

    let mut scores = HashMap::new();
    scores.insert("Blue", 10);

    // Only insert if key doesn't exist
    scores.entry("Yellow").or_insert(50);
    scores.entry("Blue").or_insert(50); // Won't overwrite

    println!("Scores: {:?}", scores);

    // Update based on old value
    let text = "hello world wonderful world";
    let mut word_count = HashMap::new();

    for word in text.split_whitespace() {
        let count = word_count.entry(word).or_insert(0);
        *count += 1;
    }

    println!("Word count: {:?}", word_count);

    // ===== HASHSET - HashSet<T> =====

    println!("\n--- HashSet (Unique Values) ---");

    // Creating HashSet
    let mut set: HashSet<i32> = HashSet::new();

    // Inserting values
    set.insert(1);
    set.insert(2);
    set.insert(3);
    set.insert(2); // Duplicate, won't be added

    println!("Set: {:?}", set);
    println!("Length: {}", set.len());

    // Check membership
    if set.contains(&2) {
        println!("Set contains 2");
    }

    // Remove
    set.remove(&2);
    println!("After remove: {:?}", set);

    // ===== HASHSET OPERATIONS =====

    println!("\n--- HashSet Operations ---");

    let set1: HashSet<_> = [1, 2, 3, 4].iter().cloned().collect();
    let set2: HashSet<_> = [3, 4, 5, 6].iter().cloned().collect();

    println!("Set1: {:?}", set1);
    println!("Set2: {:?}", set2);

    // Union
    let union: HashSet<_> = set1.union(&set2).cloned().collect();
    println!("Union: {:?}", union);

    // Intersection
    let intersection: HashSet<_> = set1.intersection(&set2).cloned().collect();
    println!("Intersection: {:?}", intersection);

    // Difference
    let difference: HashSet<_> = set1.difference(&set2).cloned().collect();
    println!("Difference (set1 - set2): {:?}", difference);

    // ===== ITERATING OVER HASHSET =====

    println!("\n--- Iterating Over HashSet ---");

    let set: HashSet<_> = ["apple", "banana", "cherry"].iter().cloned().collect();

    for item in &set {
        println!("  {}", item);
    }

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Example: Student Grades ---");

    let mut grades: HashMap<String, Vec<i32>> = HashMap::new();

    grades.insert(String::from("Alice"), vec![95, 92, 88]);
    grades.insert(String::from("Bob"), vec![78, 85, 90]);

    for (student, scores) in &grades {
        let avg: i32 = scores.iter().sum::<i32>() / scores.len() as i32;
        println!("  {}: {:?} (avg: {})", student, scores, avg);
    }

    println!("\n=== Key Takeaways ===");
    println!("1. Vec<T>: dynamic array, growable");
    println!("2. HashMap<K, V>: key-value pairs");
    println!("3. HashSet<T>: unique values, no duplicates");
    println!("4. push/pop for vector ends");
    println!("5. insert/get for HashMap");
    println!("6. Entry API for conditional insertion");
    println!("7. HashSet for membership testing");
    println!("8. All collections are in std::collections");

    println!("\n=== End of Collections Tutorial ===");
}
