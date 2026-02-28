// Topic 21: Modules and Packages in Rust
//
// Modules organize code into namespaces. Packages are collections of crates.
// This helps manage large codebases and reuse code.
//
// Note: This is a single-file demonstration. In real projects, modules
// are often in separate files.

fn main() {
    println!("=== Modules and Packages ===\n");

    // ===== USING MODULES =====

    println!("--- Using Modules ---");

    // Call function from module
    greetings::hello();
    greetings::goodbye();

    // Call nested module
    greetings::formal::good_morning();
    greetings::casual::hey();

    // ===== USE KEYWORD =====

    println!("\n--- Using 'use' to Bring Items into Scope ---");

    // Instead of writing full path every time:
    math::operations::add(5, 3);

    // Use 'use' to bring into scope:
    use math::operations::add;
    println!("  5 + 3 = {}", add(5, 3));

    // Multiple items
    use math::operations::{multiply, divide};
    println!("  6 * 7 = {}", multiply(6, 7));
    println!("  10 / 2 = {}", divide(10, 2));

    // ===== PUB KEYWORD =====

    println!("\n--- Public vs Private ---");

    // Items in modules are private by default
    // Use 'pub' to make them public

    let user = account::User::new(String::from("Alice"));
    user.greet();

    // This would not work (private):
    // user.secret_id; // Error!

    // ===== AS KEYWORD =====

    println!("\n--- Renaming with 'as' ---");

    use math::operations::add as sum;
    println!("  10 + 20 = {}", sum(10, 20));

    // ===== NESTED PATHS =====

    println!("\n--- Nested Paths ---");

    // Instead of:
    // use std::io;
    // use std::fs;

    // Write:
    use std::{io, fs};
    println!("  Imported io and fs modules");

    // Self in nested path
    use math::operations::{self, subtract};
    println!("  operations::add(1, 2) = {}", operations::add(1, 2));
    println!("  subtract(5, 3) = {}", subtract(5, 3));

    // ===== GLOB OPERATOR =====

    println!("\n--- Glob Operator (*) ---");

    // Bring all public items into scope
    // use math::operations::*;
    // Be careful: makes it unclear where names come from

    println!("  Glob (*) brings all public items");

    // ===== RE-EXPORTING =====

    println!("\n--- Re-exporting with pub use ---");

    // Make items from nested modules available at current level
    // Useful for providing convenient API

    use library::display;
    display();

    // ===== MODULE TREE =====

    println!("\n--- Module Tree Structure ---");

    println!("  crate");
    println!("  └── greetings");
    println!("      ├── formal");
    println!("      └── casual");

    // ===== PATHS =====

    println!("\n--- Absolute vs Relative Paths ---");

    // Absolute path (starts with crate::)
    crate::greetings::hello();

    // Relative path (from current module)
    greetings::goodbye();

    // ===== SUPER KEYWORD =====

    println!("\n--- Using 'super' ---");

    // 'super' refers to parent module
    nested::child::call_parent();

    // ===== STRUCT AND ENUM VISIBILITY =====

    println!("\n--- Struct and Enum Visibility ---");

    let mut menu_item = restaurant::MenuItem::new(String::from("Salad"), 5.99);
    println!("  Item: {}, Price: ${:.2}", menu_item.name, menu_item.price);

    // Can modify public field
    menu_item.price = 6.99;
    println!("  Updated price: ${:.2}", menu_item.price);

    // ===== USING EXTERNAL CRATES =====

    println!("\n--- Using External Crates ---");

    // In Cargo.toml, add dependencies:
    // [dependencies]
    // rand = "0.8"

    // Then import and use:
    // use rand::Rng;

    println!("  External crates added in Cargo.toml");

    // ===== PACKAGES AND CRATES =====

    println!("\n--- Packages and Crates ---");

    println!("  Package: Cargo.toml + one or more crates");
    println!("  Crate: Binary or library");
    println!("  Binary crate: has main() function");
    println!("  Library crate: no main(), provides functionality");

    // ===== MODULE FILE STRUCTURE =====

    println!("\n--- Module File Structure ---");

    println!("  In real projects:");
    println!("  src/");
    println!("  ├── main.rs         (binary crate root)");
    println!("  ├── lib.rs          (library crate root)");
    println!("  └── modules/");
    println!("      ├── mod.rs");
    println!("      ├── greetings.rs");
    println!("      └── math.rs");

    println!("\n=== Key Takeaways ===");
    println!("1. Modules organize code into namespaces");
    println!("2. Items are private by default, use 'pub'");
    println!("3. 'use' brings items into scope");
    println!("4. 'as' renames imported items");
    println!("5. 'super' refers to parent module");
    println!("6. 'crate::' is absolute path from crate root");
    println!("7. Packages contain crates (binary or library)");
    println!("8. Modules can be in separate files");

    println!("\n=== End of Modules/Packages Tutorial ===");
}

// ===== MODULE DEFINITIONS =====

mod greetings {
    pub fn hello() {
        println!("  Hello!");
    }

    pub fn goodbye() {
        println!("  Goodbye!");
    }

    // Nested modules
    pub mod formal {
        pub fn good_morning() {
            println!("  Good morning!");
        }

        pub fn good_evening() {
            println!("  Good evening!");
        }
    }

    pub mod casual {
        pub fn hey() {
            println!("  Hey!");
        }

        pub fn bye() {
            println!("  Bye!");
        }
    }
}

// ===== MATH MODULE =====

mod math {
    pub mod operations {
        pub fn add(a: i32, b: i32) -> i32 {
            a + b
        }

        pub fn subtract(a: i32, b: i32) -> i32 {
            a - b
        }

        pub fn multiply(a: i32, b: i32) -> i32 {
            a * b
        }

        pub fn divide(a: i32, b: i32) -> i32 {
            a / b
        }
    }
}

// ===== ACCOUNT MODULE (PRIVACY EXAMPLE) =====

mod account {
    pub struct User {
        pub name: String,
        secret_id: u32, // Private field
    }

    impl User {
        pub fn new(name: String) -> User {
            User {
                name,
                secret_id: rand_id(),
            }
        }

        pub fn greet(&self) {
            println!("  Hello, {}! (ID: {})", self.name, self.secret_id);
        }
    }

    fn rand_id() -> u32 {
        42 // Simplified
    }
}

// ===== NESTED MODULE (SUPER EXAMPLE) =====

mod nested {
    pub fn parent_function() {
        println!("  Called parent_function");
    }

    pub mod child {
        pub fn call_parent() {
            // Use super to call parent module's function
            super::parent_function();
        }
    }
}

// ===== RESTAURANT MODULE (STRUCT VISIBILITY) =====

mod restaurant {
    pub struct MenuItem {
        pub name: String,
        pub price: f64,
    }

    impl MenuItem {
        pub fn new(name: String, price: f64) -> MenuItem {
            MenuItem { name, price }
        }
    }
}

// ===== LIBRARY MODULE (RE-EXPORTING) =====

mod library {
    mod internal {
        pub fn display_internal() {
            println!("  Internal display function");
        }
    }

    // Re-export for convenience
    pub use internal::display_internal as display;
}
