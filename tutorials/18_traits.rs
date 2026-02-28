// Topic 18: Traits in Rust
//
// Traits define shared behavior across types. They're similar to interfaces
// in other languages but more powerful.

fn main() {
    println!("=== Traits in Rust ===\n");

    // ===== USING TRAITS =====

    println!("--- Using Traits ---");

    let dog = Dog {
        name: String::from("Buddy"),
    };

    let cat = Cat {
        name: String::from("Whiskers"),
    };

    // Call trait methods
    dog.speak();
    cat.speak();

    println!("Dog's name: {}", dog.name());
    println!("Cat's name: {}", cat.name());

    // ===== TRAIT BOUNDS =====

    println!("\n--- Trait Bounds ---");

    // Functions can require traits
    make_noise(&dog);
    make_noise(&cat);

    // ===== DEFAULT IMPLEMENTATIONS =====

    println!("\n--- Default Implementations ---");

    let article = NewsArticle {
        headline: String::from("Breaking News!"),
        content: String::from("Something important happened."),
    };

    let tweet = Tweet {
        username: String::from("@rustlang"),
        content: String::from("Rust is awesome!"),
    };

    // Use summarize method
    println!("{}", article.summarize());
    println!("{}", tweet.summarize());

    // Default method
    println!("{}", article.author());

    // ===== DERIVING TRAITS =====

    println!("\n--- Deriving Common Traits ---");

    #[derive(Debug, Clone, PartialEq)]
    struct Point {
        x: i32,
        y: i32,
    }

    let p1 = Point { x: 5, y: 10 };
    let p2 = p1.clone();

    println!("Point 1: {:?}", p1); // Debug
    println!("Point 2: {:?}", p2); // Debug
    println!("Equal? {}", p1 == p2); // PartialEq

    // ===== TRAIT AS PARAMETER =====

    println!("\n--- Traits as Parameters ---");

    notify(&article);
    notify(&tweet);

    // Trait bound syntax
    notify_bound(&article);

    // ===== MULTIPLE TRAIT BOUNDS =====

    println!("\n--- Multiple Trait Bounds ---");

    print_summary(&article);

    // ===== WHERE CLAUSE =====

    println!("\n--- Where Clause for Complex Bounds ---");

    let result = complex_function(&article, &tweet);
    println!("{}", result);

    // ===== RETURNING TRAITS =====

    println!("\n--- Returning Trait Types ---");

    let summarizable = returns_summarizable();
    println!("{}", summarizable.summarize());

    // ===== TRAIT OBJECTS =====

    println!("\n--- Trait Objects (Dynamic Dispatch) ---");

    let items: Vec<Box<dyn Summary>> = vec![
        Box::new(article),
        Box::new(tweet),
    ];

    for item in items.iter() {
        println!("  {}", item.summarize());
    }

    // ===== ASSOCIATED TYPES =====

    println!("\n--- Associated Types ---");

    let container = Container { value: 42 };
    println!("Container value: {}", container.get());

    // ===== OPERATOR OVERLOADING =====

    println!("\n--- Operator Overloading with Traits ---");

    let p1 = Coordinates { x: 1, y: 2 };
    let p2 = Coordinates { x: 3, y: 4 };
    let p3 = p1 + p2;

    println!("({}, {}) + ({}, {}) = ({}, {})",
             p1.x, p1.y, p2.x, p2.y, p3.x, p3.y);

    // ===== IMPLEMENTING STANDARD TRAITS =====

    println!("\n--- Implementing Standard Traits ---");

    let num1 = MyNumber(10);
    let num2 = MyNumber(10);

    println!("num1: {}", num1); // Display
    println!("num1 == num2: {}", num1 == num2); // PartialEq

    // ===== SUPERTRAITS =====

    println!("\n--- Supertraits ---");

    let person = Person {
        name: String::from("Alice"),
    };

    person.print_name();
    person.greet();

    // ===== ORPHAN RULE =====

    println!("\n--- Orphan Rule ---");

    // Can implement trait on type if:
    // - The trait is defined in your crate, OR
    // - The type is defined in your crate

    // Can't implement foreign trait on foreign type
    // Example: Can't implement Display for Vec<T>

    println!("Orphan rule prevents conflicts");

    println!("\n=== Key Takeaways ===");
    println!("1. Traits define shared behavior");
    println!("2. Types implement traits");
    println!("3. Use trait bounds to constrain generics");
    println!("4. Derive common traits (#[derive])");
    println!("5. Default implementations are optional");
    println!("6. impl Trait for parameters and returns");
    println!("7. Trait objects enable runtime polymorphism");
    println!("8. Traits enable operator overloading");

    println!("\n=== End of Traits Tutorial ===");
}

// ===== DEFINING TRAITS =====

trait Animal {
    fn speak(&self);
    fn name(&self) -> &str;
}

struct Dog {
    name: String,
}

struct Cat {
    name: String,
}

// Implementing trait for Dog
impl Animal for Dog {
    fn speak(&self) {
        println!("  {} says: Woof!", self.name);
    }

    fn name(&self) -> &str {
        &self.name
    }
}

// Implementing trait for Cat
impl Animal for Cat {
    fn speak(&self) {
        println!("  {} says: Meow!", self.name);
    }

    fn name(&self) -> &str {
        &self.name
    }
}

// ===== USING TRAITS AS PARAMETERS =====

fn make_noise(animal: &impl Animal) {
    println!("  Making noise:");
    animal.speak();
}

// ===== TRAIT WITH DEFAULT IMPLEMENTATION =====

trait Summary {
    fn summarize(&self) -> String;

    // Default implementation
    fn author(&self) -> String {
        String::from("Unknown author")
    }
}

struct NewsArticle {
    headline: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}: {}", self.headline, self.content)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }

    // Override default
    fn author(&self) -> String {
        format!("@{}", self.username)
    }
}

// ===== TRAIT BOUNDS =====

fn notify(item: &impl Summary) {
    println!("  Breaking news! {}", item.summarize());
}

// Alternative syntax (trait bound)
fn notify_bound<T: Summary>(item: &T) {
    println!("  Notification: {}", item.summarize());
}

// ===== MULTIPLE TRAIT BOUNDS =====

use std::fmt::{Display, Debug};

fn print_summary<T: Summary + Display>(item: &T) {
    println!("  Summary: {}", item.summarize());
}

impl Display for NewsArticle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.headline)
    }
}

impl Display for Tweet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.username)
    }
}

// ===== WHERE CLAUSE =====

fn complex_function<T, U>(t: &T, u: &U) -> String
where
    T: Summary + Display,
    U: Summary + Display,
{
    format!("{} and {}", t.summarize(), u.summarize())
}

// ===== RETURNING TRAIT TYPES =====

fn returns_summarizable() -> impl Summary {
    NewsArticle {
        headline: String::from("Returned Article"),
        content: String::from("Content here"),
    }
}

// ===== ASSOCIATED TYPES =====

trait Container {
    type Item;
    fn get(&self) -> Self::Item;
}

struct Container {
    value: i32,
}

impl Container for Container {
    type Item = i32;

    fn get(&self) -> Self::Item {
        self.value
    }
}

// ===== OPERATOR OVERLOADING =====

use std::ops::Add;

#[derive(Debug, Copy, Clone)]
struct Coordinates {
    x: i32,
    y: i32,
}

impl Add for Coordinates {
    type Output = Coordinates;

    fn add(self, other: Coordinates) -> Coordinates {
        Coordinates {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// ===== IMPLEMENTING STANDARD TRAITS =====

struct MyNumber(i32);

impl Display for MyNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PartialEq for MyNumber {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

// ===== SUPERTRAITS =====

trait Named {
    fn name(&self) -> &str;
}

trait Greet: Named {
    fn greet(&self) {
        println!("  Hello, {}!", self.name());
    }
}

struct Person {
    name: String,
}

impl Named for Person {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Greet for Person {}

impl Person {
    fn print_name(&self) {
        println!("  Name: {}", self.name());
    }
}
