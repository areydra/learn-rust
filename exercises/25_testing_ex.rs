// Exercise 25: Testing

// TODO: Add functions to test here
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("Run with: rustc --test 25_testing_ex.rs");
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: Write test for add function
    // TODO: Test with assert_eq!
    // TODO: Test that should_panic
    // TODO: Test returning Result
    // Challenge: Write comprehensive test suite
}
