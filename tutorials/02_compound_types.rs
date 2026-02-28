// Topic 02: Compound Data Types in Rust
//
// Compound types can group multiple values into one type.
// Rust has two primitive compound types: tuples and arrays.

fn main() {
    println!("=== Compound Data Types in Rust ===\n");

    // ===== TUPLES =====
    // A tuple groups together values of different types
    // Fixed length: cannot grow or shrink after creation
    // Access elements using dot notation with index

    println!("--- Tuples ---");

    // Creating tuples
    let person: (&str, i32, f64) = ("Alice", 30, 5.6);
    println!("Person tuple: {:?}", person);

    // Accessing tuple elements (zero-indexed)
    let name = person.0;
    let age = person.1;
    let height = person.2;

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Height: {} feet", height);

    // Destructuring tuples
    let (n, a, h) = person;
    println!("\nDestructured - Name: {}, Age: {}, Height: {}", n, a, h);

    // Tuple with different types
    let mixed = (42, 3.14, 'X', true, "Hello");
    println!("\nMixed tuple: {:?}", mixed);

    // Nested tuples
    let nested = ((1, 2), (3, 4));
    println!("Nested tuple: {:?}", nested);
    println!("Accessing nested: {}", nested.0.1); // Prints 2

    // Single element tuple (needs comma!)
    let single = (5,); // With comma: tuple
    let not_tuple = (5); // Without comma: just a number in parentheses
    println!("Single element tuple: {:?}", single);
    println!("Not a tuple: {}", not_tuple);

    // Empty tuple (called "unit")
    let unit = ();
    println!("Unit type: {:?}", unit);
    // Functions that don't return anything implicitly return ()

    // Returning multiple values from a function using tuples
    let (min, max) = find_min_max(vec![4, 2, 9, 1, 7]);
    println!("\nMin: {}, Max: {}", min, max);

    // ===== ARRAYS =====
    // Arrays group values of the SAME type
    // Fixed length: size must be known at compile time
    // Stored on the stack (unlike vectors which are on the heap)
    // Access elements using square brackets with index

    println!("\n--- Arrays ---");

    // Creating arrays
    let numbers = [1, 2, 3, 4, 5];
    println!("Array: {:?}", numbers);

    // Array with explicit type and size
    let explicit: [i32; 5] = [10, 20, 30, 40, 50];
    println!("Explicit array: {:?}", explicit);

    // Create array with same value repeated
    let zeros = [0; 10]; // [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    println!("Array of zeros: {:?}", zeros);

    let threes = [3; 5]; // [3, 3, 3, 3, 3]
    println!("Array of threes: {:?}", threes);

    // Accessing array elements (zero-indexed)
    let first = numbers[0];
    let second = numbers[1];
    let last = numbers[4];

    println!("\nFirst element: {}", first);
    println!("Second element: {}", second);
    println!("Last element: {}", last);

    // Array length
    let length = numbers.len();
    println!("Array length: {}", length);

    // Arrays are bounds-checked at runtime
    // This would panic at runtime if uncommented:
    // let out_of_bounds = numbers[10]; // panic: index out of bounds

    // Iterating over arrays
    println!("\nIterating over array:");
    for element in numbers.iter() {
        println!("  {}", element);
    }

    // Iterating with index
    println!("\nIterating with index:");
    for (index, element) in numbers.iter().enumerate() {
        println!("  Index {}: {}", index, element);
    }

    // Multi-dimensional arrays
    let matrix: [[i32; 3]; 2] = [
        [1, 2, 3],
        [4, 5, 6],
    ];
    println!("\n2D Array (matrix):");
    for row in matrix.iter() {
        println!("  {:?}", row);
    }
    println!("Element at [1][2]: {}", matrix[1][2]); // Prints 6

    // Array of different types using tuples
    let mixed_array: [(i32, &str); 3] = [
        (1, "one"),
        (2, "two"),
        (3, "three"),
    ];
    println!("\nArray of tuples:");
    for (num, word) in mixed_array.iter() {
        println!("  {}: {}", num, word);
    }

    // ===== SLICES (Preview) =====
    // Slices are references to a portion of an array
    // We'll cover them more in borrowing, but here's a preview

    println!("\n--- Array Slices (Preview) ---");

    let full_array = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let slice = &full_array[2..5]; // Elements at index 2, 3, 4
    println!("Full array: {:?}", full_array);
    println!("Slice [2..5]: {:?}", slice);

    let first_three = &full_array[..3]; // Elements 0, 1, 2
    let last_three = &full_array[7..]; // Elements 7, 8, 9
    println!("First three: {:?}", first_three);
    println!("Last three: {:?}", last_three);

    // ===== TUPLES VS ARRAYS =====

    println!("\n--- Tuples vs Arrays Summary ---");
    println!("Tuples:");
    println!("  - Can hold different types");
    println!("  - Fixed size");
    println!("  - Access with .0, .1, etc.");
    println!("  - Destructure with let (a, b, c) = tuple;");

    println!("\nArrays:");
    println!("  - Must hold same type");
    println!("  - Fixed size (use Vec for dynamic)");
    println!("  - Access with [index]");
    println!("  - Iterate with .iter()");

    println!("\n=== End of Compound Types Tutorial ===");
}

// Helper function that returns a tuple
fn find_min_max(numbers: Vec<i32>) -> (i32, i32) {
    let mut min = numbers[0];
    let mut max = numbers[0];

    for &num in numbers.iter() {
        if num < min {
            min = num;
        }
        if num > max {
            max = num;
        }
    }

    (min, max) // Return tuple
}
