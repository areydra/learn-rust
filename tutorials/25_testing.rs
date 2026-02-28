// Topic 25: Testing in Rust
//
// Rust has excellent built-in support for testing.
// Tests are functions annotated with #[test]

fn main() {
    println!("=== Testing in Rust ===\n");

    println!("--- How to Run Tests ---");
    println!("Run tests with: cargo test");
    println!("Run specific test: cargo test test_name");
    println!("Run with output: cargo test -- --show-output");
    println!("Run ignored tests: cargo test -- --ignored\n");

    println!("--- Test Organization ---");
    println!("1. Unit tests: in the same file as code");
    println!("2. Integration tests: in tests/ directory");
    println!("3. Doc tests: in documentation comments\n");

    println!("--- Test Assertions ---");
    println!("assert!(expression)");
    println!("assert_eq!(left, right)");
    println!("assert_ne!(left, right)");
    println!("panic!(\"message\")\n");

    println!("--- Example Functions ---");

    let result = add(2, 3);
    println!("add(2, 3) = {}", result);

    let greeting = greet("Alice");
    println!("{}", greeting);

    let rect = Rectangle { width: 30, height: 50 };
    println!("Rectangle can hold smaller: {}", rect.can_hold(&Rectangle { width: 20, height: 40 }));

    println!("\n=== See tests below! ===");
    println!("Run 'rustc --test 25_testing.rs && ./25_testing' to run tests");
}

// ===== FUNCTIONS TO TEST =====

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

pub struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    pub fn area(&self) -> u32 {
        self.width * self.height
    }
}

// ===== UNIT TESTS =====

#[cfg(test)]
mod tests {
    use super::*;

    // ===== BASIC TESTS =====

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(10, 5), 5);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(multiply(4, 5), 20);
    }

    // ===== TESTING WITH ASSERT =====

    #[test]
    fn test_with_assert() {
        let result = add(2, 2);
        assert!(result == 4);
        assert!(result > 0);
        assert!(result < 10);
    }

    // ===== TESTING EQUALITY =====

    #[test]
    fn test_equality() {
        assert_eq!(add(5, 5), 10);
        assert_ne!(add(5, 5), 11);
    }

    // ===== CUSTOM FAILURE MESSAGES =====

    #[test]
    fn test_with_message() {
        let result = add(2, 2);
        assert_eq!(result, 4, "Expected 2 + 2 to equal 4, got {}", result);
    }

    // ===== TESTING PANICS =====

    #[test]
    #[should_panic]
    fn test_divide_by_zero() {
        divide(10, 0).unwrap(); // Should panic
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_divide_by_zero_with_message() {
        divide(10, 0).unwrap();
    }

    // ===== TESTING RESULT =====

    #[test]
    fn test_divide_ok() -> Result<(), String> {
        let result = divide(10, 2)?;
        assert_eq!(result, 5);
        Ok(())
    }

    #[test]
    fn test_divide_err() {
        let result = divide(10, 0);
        assert!(result.is_err());
    }

    // ===== TESTING STRUCTS =====

    #[test]
    fn test_rectangle_can_hold() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(larger.can_hold(&smaller));
        assert!(!smaller.can_hold(&larger));
    }

    #[test]
    fn test_rectangle_area() {
        let rect = Rectangle {
            width: 5,
            height: 10,
        };

        assert_eq!(rect.area(), 50);
    }

    // ===== TESTING STRINGS =====

    #[test]
    fn test_greet() {
        let greeting = greet("Alice");
        assert!(greeting.contains("Alice"));
        assert!(greeting.starts_with("Hello"));
        assert!(greeting.ends_with("!"));
    }

    // ===== TESTING COLLECTIONS =====

    #[test]
    fn test_vectors() {
        let mut v = vec![1, 2, 3];
        v.push(4);

        assert_eq!(v.len(), 4);
        assert_eq!(v[0], 1);
        assert_eq!(v[3], 4);
    }

    // ===== IGNORED TESTS =====

    #[test]
    #[ignore]
    fn expensive_test() {
        // This test is ignored by default
        // Run with: cargo test -- --ignored
        assert_eq!(1 + 1, 2);
    }

    // ===== TESTING PRIVATE FUNCTIONS =====

    // In Rust, tests in the same file can test private functions

    fn private_add(a: i32, b: i32) -> i32 {
        a + b
    }

    #[test]
    fn test_private_function() {
        assert_eq!(private_add(2, 3), 5);
    }

    // ===== MULTIPLE ASSERTIONS =====

    #[test]
    fn test_multiple_assertions() {
        let x = 10;

        assert!(x > 0, "x should be positive");
        assert!(x < 100, "x should be less than 100");
        assert_eq!(x, 10, "x should equal 10");
    }

    // ===== TESTING OPTIONS =====

    #[test]
    fn test_option_some() {
        let x: Option<i32> = Some(5);
        assert!(x.is_some());
        assert_eq!(x.unwrap(), 5);
    }

    #[test]
    fn test_option_none() {
        let x: Option<i32> = None;
        assert!(x.is_none());
    }

    // ===== TEST ORGANIZATION =====

    mod addition_tests {
        use super::*;

        #[test]
        fn test_add_positive() {
            assert_eq!(add(2, 3), 5);
        }

        #[test]
        fn test_add_negative() {
            assert_eq!(add(-2, -3), -5);
        }

        #[test]
        fn test_add_zero() {
            assert_eq!(add(0, 0), 0);
        }
    }

    mod multiplication_tests {
        use super::*;

        #[test]
        fn test_multiply_positive() {
            assert_eq!(multiply(3, 4), 12);
        }

        #[test]
        fn test_multiply_by_zero() {
            assert_eq!(multiply(5, 0), 0);
        }

        #[test]
        fn test_multiply_negative() {
            assert_eq!(multiply(-2, 3), -6);
        }
    }

    // ===== BENCHMARKING (PREVIEW) =====

    // Note: Benchmarks require nightly Rust
    // #[bench]
    // fn bench_add(b: &mut Bencher) {
    //     b.iter(|| add(2, 3));
    // }
}

// ===== INTEGRATION TESTS INFO =====

// Integration tests go in tests/ directory:
//
// tests/
// └── integration_test.rs
//
// Example integration test:
/*
use my_crate::add;

#[test]
fn test_add_integration() {
    assert_eq!(add(2, 3), 5);
}
*/

// ===== DOC TESTS INFO =====

/// Adds two numbers together.
///
/// # Examples
///
/// ```
/// let result = add(2, 3);
/// assert_eq!(result, 5);
/// ```
///
/// Doc tests run with `cargo test`
pub fn documented_add(a: i32, b: i32) -> i32 {
    a + b
}

// ===== TEST-DRIVEN DEVELOPMENT =====

// TDD Process:
// 1. Write a failing test
// 2. Write minimal code to pass
// 3. Refactor
// 4. Repeat

/*
Example TDD workflow:

// Step 1: Write failing test
#[test]
fn test_new_feature() {
    assert_eq!(new_function(5), 10);
}

// Step 2: Write minimal implementation
fn new_function(x: i32) -> i32 {
    x * 2
}

// Step 3: Test passes!

// Step 4: Refactor if needed
fn new_function(x: i32) -> i32 {
    const MULTIPLIER: i32 = 2;
    x * MULTIPLIER
}
*/
