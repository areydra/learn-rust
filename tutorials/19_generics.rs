// Topic 19: Generics in Rust
//
// Generics allow you to write code that works with multiple types
// while maintaining type safety.

fn main() {
    println!("=== Generics in Rust ===\n");

    // ===== GENERIC FUNCTIONS =====

    println!("--- Generic Functions ---");

    let int_largest = largest(&[1, 5, 3, 2, 4]);
    println!("Largest integer: {}", int_largest);

    let char_largest = largest(&['a', 'z', 'm', 'b']);
    println!("Largest char: {}", char_largest);

    // Another example
    println!("Max of 5 and 10: {}", max(5, 10));
    println!("Max of 3.14 and 2.71: {}", max(3.14, 2.71));

    // ===== GENERIC STRUCTS =====

    println!("\n--- Generic Structs ---");

    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.0 };

    println!("Integer point: ({}, {})", integer_point.x, integer_point.y);
    println!("Float point: ({}, {})", float_point.x, float_point.y);

    // Multiple generic types
    let mixed_point = PointMixed { x: 5, y: 4.0 };
    println!("Mixed point: ({}, {})", mixed_point.x, mixed_point.y);

    // ===== GENERIC METHODS =====

    println!("\n--- Generic Methods ---");

    let p = Point { x: 5, y: 10 };
    println!("Point x value: {}", p.x());

    let p2 = Point { x: 3.0, y: 4.0 };
    println!("Distance from origin: {:.2}", p2.distance_from_origin());

    // ===== METHODS WITH MULTIPLE GENERICS =====

    println!("\n--- Methods with Different Type Parameters ---");

    let p1 = PointMixed { x: 5, y: 10.4 };
    let p2 = PointMixed { x: "Hello", y: 'c' };

    let p3 = p1.mixup(p2);
    println!("Mixed up point: ({}, {})", p3.x, p3.y);

    // ===== GENERIC ENUMS =====

    println!("\n--- Generic Enums ---");

    // Option<T> is a generic enum
    let some_number: Option<i32> = Some(5);
    let some_string: Option<&str> = Some("hello");

    println!("Some number: {:?}", some_number);
    println!("Some string: {:?}", some_string);

    // Result<T, E> is also generic
    let success: Result<i32, &str> = Ok(10);
    let failure: Result<i32, &str> = Err("error");

    println!("Success: {:?}", success);
    println!("Failure: {:?}", failure);

    // Custom generic enum
    let wrapper_int = Wrapper::Value(42);
    let wrapper_str = Wrapper::Value("wrapped");

    match wrapper_int {
        Wrapper::Value(v) => println!("Wrapped integer: {}", v),
        Wrapper::Empty => println!("Empty"),
    }

    match wrapper_str {
        Wrapper::Value(v) => println!("Wrapped string: {}", v),
        Wrapper::Empty => println!("Empty"),
    }

    // ===== CONSTRAINTS (TRAIT BOUNDS) =====

    println!("\n--- Constraints with Trait Bounds ---");

    let list = vec![1, 5, 3, 2, 4];
    println!("Largest in list: {}", largest_with_display(&list));

    // Won't compile without Display trait:
    // struct NoDisplay;
    // let nd_list = vec![NoDisplay, NoDisplay];
    // largest_with_display(&nd_list); // Error!

    // ===== MULTIPLE TRAIT BOUNDS =====

    println!("\n--- Multiple Trait Bounds ---");

    let x = 5;
    let y = 10;
    compare_and_display(x, y);

    // ===== WHERE CLAUSES =====

    println!("\n--- Where Clauses for Readability ---");

    print_info(42, "hello");

    // ===== GENERIC WITH IMPLEMENTATIONS =====

    println!("\n--- Generic Implementations ---");

    let int_pair = Pair::new(5, 10);
    int_pair.print();

    // Only available for types that implement PartialOrd + Display
    let cmp_pair = Pair::new(5, 3);
    cmp_pair.cmp_display();

    // ===== MONOMORPHIZATION =====

    println!("\n--- Monomorphization (No Runtime Cost) ---");

    // Rust generates specific versions for each type used
    // At compile time, this creates:
    // - largest_i32(&[i32]) -> i32
    // - largest_char(&[char]) -> char

    println!("Generics have zero runtime cost!");
    println!("Compiler generates specific functions for each type");

    // ===== GENERIC CONSTANTS =====

    println!("\n--- Generic Arrays ---");

    let arr1 = [1, 2, 3, 4, 5];
    let arr2 = [10, 20, 30];

    print_array(&arr1);
    print_array(&arr2);

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Example: Generic Container ---");

    let int_container = Container::new(42);
    println!("Container value: {}", int_container.get());

    let string_container = Container::new(String::from("hello"));
    println!("Container value: {}", string_container.get());

    // Example: Generic swap
    let mut a = 5;
    let mut b = 10;
    println!("Before swap: a={}, b={}", a, b);
    swap(&mut a, &mut b);
    println!("After swap: a={}, b={}", a, b);

    let mut x = "hello";
    let mut y = "world";
    println!("Before swap: x={}, y={}", x, y);
    swap(&mut x, &mut y);
    println!("After swap: x={}, y={}", x, y);

    println!("\n=== Key Takeaways ===");
    println!("1. Generics work with multiple types");
    println!("2. Use <T> syntax for type parameters");
    println!("3. Add trait bounds with T: Trait");
    println!("4. Multiple bounds: T: Trait1 + Trait2");
    println!("5. Use where clause for complex bounds");
    println!("6. Generics have zero runtime cost");
    println!("7. Can use generics in functions, structs, enums");
    println!("8. Compiler generates specific code for each type");

    println!("\n=== End of Generics Tutorial ===");
}

// ===== GENERIC FUNCTIONS =====

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

// ===== GENERIC STRUCTS =====

struct Point<T> {
    x: T,
    y: T,
}

// Multiple type parameters
struct PointMixed<T, U> {
    x: T,
    y: U,
}

// ===== GENERIC METHODS =====

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Method only for specific type
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// Methods with different generics
impl<T, U> PointMixed<T, U> {
    fn mixup<V, W>(self, other: PointMixed<V, W>) -> PointMixed<T, W> {
        PointMixed {
            x: self.x,
            y: other.y,
        }
    }
}

// ===== GENERIC ENUMS =====

enum Wrapper<T> {
    Value(T),
    Empty,
}

// ===== TRAIT BOUNDS =====

use std::fmt::Display;

fn largest_with_display<T: PartialOrd + Display>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    println!("  The largest value is: {}", largest);
    largest
}

// ===== MULTIPLE TRAIT BOUNDS =====

fn compare_and_display<T: PartialOrd + Display>(a: T, b: T) {
    if a > b {
        println!("  {} is greater than {}", a, b);
    } else {
        println!("  {} is less than or equal to {}", a, b);
    }
}

// ===== WHERE CLAUSE =====

fn print_info<T, U>(t: T, u: U)
where
    T: Display + Clone,
    U: Display + Clone,
{
    println!("  t: {}, u: {}", t, u);
}

// ===== CONDITIONAL IMPLEMENTATIONS =====

struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }

    fn print(&self)
    where
        T: Display,
    {
        println!("  Pair: ({}, {})", self.first, self.second);
    }
}

// Only implement this method if T implements PartialOrd + Display
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.first >= self.second {
            println!("  The largest member is first = {}", self.first);
        } else {
            println!("  The largest member is second = {}", self.second);
        }
    }
}

// ===== GENERIC ARRAYS =====

fn print_array<T: Display>(arr: &[T]) {
    print!("  Array: [");
    for (i, item) in arr.iter().enumerate() {
        if i > 0 {
            print!(", ");
        }
        print!("{}", item);
    }
    println!("]");
}

// ===== PRACTICAL EXAMPLES =====

struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Self {
        Container { value }
    }

    fn get(&self) -> &T {
        &self.value
    }
}

fn swap<T>(a: &mut T, b: &mut T) {
    std::mem::swap(a, b);
}
