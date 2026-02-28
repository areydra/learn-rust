// Topic 12: Defining Structs in Rust
//
// Structs (structures) let you create custom data types by grouping
// related values together. They're similar to objects in other languages.

// Define a struct (can be outside main)
struct User {
    username: String,
    email: String,
    age: u32,
    active: bool,
}

// Struct with different field types
struct Rectangle {
    width: u32,
    height: u32,
}

// Tuple struct (struct without named fields)
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// Unit struct (no fields)
struct AlwaysEqual;

fn main() {
    println!("=== Structs in Rust ===\n");

    // ===== CREATING STRUCT INSTANCES =====

    println!("--- Creating Struct Instances ---");

    let user1 = User {
        email: String::from("alice@example.com"),
        username: String::from("alice123"),
        age: 28,
        active: true,
    };

    println!("User: {}", user1.username);
    println!("Email: {}", user1.email);
    println!("Age: {}", user1.age);
    println!("Active: {}", user1.active);

    // ===== ACCESSING STRUCT FIELDS =====

    println!("\n--- Accessing Fields ---");

    let rect = Rectangle {
        width: 30,
        height: 50,
    };

    println!("Rectangle width: {}", rect.width);
    println!("Rectangle height: {}", rect.height);

    // ===== MUTABLE STRUCTS =====

    println!("\n--- Mutable Structs ---");

    let mut user2 = User {
        email: String::from("bob@example.com"),
        username: String::from("bob456"),
        age: 25,
        active: true,
    };

    println!("Before: {}", user2.email);
    user2.email = String::from("bob.new@example.com");
    println!("After: {}", user2.email);

    // Note: entire instance must be mutable, not individual fields

    // ===== FIELD INIT SHORTHAND =====

    println!("\n--- Field Init Shorthand ---");

    let username = String::from("charlie");
    let email = String::from("charlie@example.com");

    // When variable name matches field name, you can use shorthand
    let user3 = User {
        username,  // Same as username: username
        email,     // Same as email: email
        age: 30,
        active: true,
    };

    println!("User3: {}", user3.username);

    // ===== STRUCT UPDATE SYNTAX =====

    println!("\n--- Struct Update Syntax ---");

    // Create new instance using values from another instance
    let user4 = User {
        email: String::from("dave@example.com"),
        ..user1  // Use remaining fields from user1
    };

    println!("User4 email: {}", user4.email);
    println!("User4 username (from user1): {}", user4.username);

    // Note: user1 is no longer valid if non-Copy fields were moved!
    // println!("{}", user1.username); // Error! username was moved

    // ===== TUPLE STRUCTS =====

    println!("\n--- Tuple Structs ---");

    let black = Color(0, 0, 0);
    let white = Color(255, 255, 255);
    let origin = Point(0, 0, 0);

    println!("Black RGB: ({}, {}, {})", black.0, black.1, black.2);
    println!("White RGB: ({}, {}, {})", white.0, white.1, white.2);
    println!("Origin: ({}, {}, {})", origin.0, origin.1, origin.2);

    // Color and Point are different types even though structure is same!
    // let mixed: Point = black; // Error! Different types

    // ===== UNIT-LIKE STRUCTS =====

    println!("\n--- Unit-Like Structs ---");

    let subject = AlwaysEqual;
    // Useful for implementing traits without data
    println!("Created unit-like struct instance");

    // ===== METHODS ON STRUCTS =====

    println!("\n--- Methods on Structs ---");

    // Methods are defined in impl blocks
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("Rectangle: {}x{}", rect1.width, rect1.height);
    println!("Area: {}", rect1.area());
    println!("Is square? {}", rect1.is_square());

    // ===== METHODS WITH PARAMETERS =====

    println!("\n--- Methods with Parameters ---");

    let rect2 = Rectangle {
        width: 20,
        height: 40,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));

    let rect3 = Rectangle {
        width: 40,
        height: 60,
    };

    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    // ===== ASSOCIATED FUNCTIONS =====

    println!("\n--- Associated Functions ---");

    // Associated functions don't take self (like static methods)
    let square = Rectangle::square(25);
    println!("Square: {}x{}", square.width, square.height);
    println!("Square area: {}", square.area());

    // ===== MULTIPLE IMPL BLOCKS =====

    println!("\n--- Multiple Impl Blocks ---");

    // You can have multiple impl blocks for the same struct
    let rect4 = Rectangle {
        width: 10,
        height: 20,
    };

    println!("Perimeter: {}", rect4.perimeter());

    // ===== DESTRUCTURING STRUCTS =====

    println!("\n--- Destructuring Structs ---");

    let person = User {
        username: String::from("eve"),
        email: String::from("eve@example.com"),
        age: 22,
        active: true,
    };

    // Destructure to get individual fields
    let User { username, email, age, active } = person;
    println!("Username: {}, Age: {}", username, age);

    // Partial destructuring
    let user5 = User {
        username: String::from("frank"),
        email: String::from("frank@example.com"),
        age: 35,
        active: false,
    };

    let User { username: name, age: user_age, .. } = user5;
    println!("Name: {}, Age: {}", name, user_age);

    // ===== PRACTICAL EXAMPLE =====

    println!("\n--- Practical Example: Book ---");

    let book = Book::new(
        String::from("The Rust Programming Language"),
        String::from("Steve Klabnik"),
        2018,
    );

    book.display();
    println!("Is recent? {}", book.is_recent(2020));

    println!("\n=== Key Takeaways ===");
    println!("1. Structs group related data together");
    println!("2. Define with 'struct' keyword");
    println!("3. Access fields with dot notation");
    println!("4. Entire struct must be mutable to modify fields");
    println!("5. Use field init shorthand when names match");
    println!("6. Use struct update syntax (..) to copy fields");
    println!("7. Methods use 'impl' blocks and take '&self'");
    println!("8. Associated functions don't take 'self'");

    println!("\n=== End of Structs Tutorial ===");
}

// Implementing methods for Rectangle
impl Rectangle {
    // Method (takes &self)
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Another method
    fn is_square(&self) -> bool {
        self.width == self.height
    }

    // Method with parameters
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    // Associated function (no self)
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// Another impl block for Rectangle (separate concerns)
impl Rectangle {
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}

// A more complete example
struct Book {
    title: String,
    author: String,
    year: u32,
}

impl Book {
    // Constructor-like associated function
    fn new(title: String, author: String, year: u32) -> Book {
        Book {
            title,
            author,
            year,
        }
    }

    // Display method
    fn display(&self) {
        println!("'{}' by {} ({})", self.title, self.author, self.year);
    }

    // Check if book is recent
    fn is_recent(&self, current_year: u32) -> bool {
        current_year - self.year < 5
    }
}
