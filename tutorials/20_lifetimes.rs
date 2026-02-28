// Topic 20: Lifetimes in Rust
//
// Lifetimes ensure that references are valid for as long as we need them.
// They prevent dangling references and ensure memory safety.

fn main() {
    println!("=== Lifetimes in Rust ===\n");

    // ===== THE PROBLEM: DANGLING REFERENCES =====

    println!("--- Why Lifetimes Exist ---");

    // This would not compile (dangling reference):
    /*
    let r;
    {
        let x = 5;
        r = &x; // Error! x doesn't live long enough
    }
    println!("r: {}", r); // x is dropped, r is dangling
    */

    println!("Rust prevents dangling references at compile time!");

    // ===== LIFETIME ANNOTATIONS =====

    println!("\n--- Lifetime Annotations ---");

    // Lifetime annotation syntax: &'a T
    // 'a is a lifetime parameter

    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(&string1, string2);
    println!("The longest string is: {}", result);

    // ===== HOW LIFETIMES WORK =====

    println!("\n--- Understanding Lifetimes ---");

    let s1 = String::from("long string is long");

    {
        let s2 = String::from("xyz");
        let result = longest(s1.as_str(), s2.as_str());
        println!("Longest: {}", result);
    } // s2 is dropped, but result is only used inside this scope

    // ===== LIFETIME IN FUNCTION SIGNATURES =====

    println!("\n--- Function Lifetime Annotations ---");

    let str1 = "Hello";
    let str2 = "World!";

    let result = longest(str1, str2);
    println!("Longer: {}", result);

    // The lifetime annotation doesn't change how long values live
    // It just tells Rust about the relationships between lifetimes

    // ===== MULTIPLE LIFETIME PARAMETERS =====

    println!("\n--- Multiple Lifetime Parameters ---");

    let s1 = "first";
    let s2 = "second";

    let result = first_word(s1, s2);
    println!("First word: {}", result);

    // ===== LIFETIME IN STRUCTS =====

    println!("\n--- Lifetimes in Structs ---");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");

    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };

    println!("Excerpt: {}", excerpt.part);

    // ===== LIFETIME ELISION RULES =====

    println!("\n--- Lifetime Elision ---");

    // Sometimes you don't need to write lifetimes explicitly
    // Rust can infer them using three rules:

    // Rule 1: Each parameter gets its own lifetime
    // Rule 2: If there's exactly one input lifetime, it's assigned to all outputs
    // Rule 3: If there's &self or &mut self, its lifetime is assigned to outputs

    let s = "hello";
    let result = first_word_elided(s);
    println!("First word (elided): {}", result);

    // ===== METHODS WITH LIFETIMES =====

    println!("\n--- Lifetimes in Methods ---");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();

    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };

    println!("Level: {}", excerpt.level());
    println!("Announce: {}", excerpt.announce_and_return_part("Breaking news"));

    // ===== STATIC LIFETIME =====

    println!("\n--- Static Lifetime ('static) ---");

    // 'static means the reference can live for the entire program
    let s: &'static str = "I have a static lifetime";
    println!("Static string: {}", s);

    // String literals always have 'static lifetime
    let static_str = "This is static";
    println!("Static literal: {}", static_str);

    // ===== LIFETIME BOUNDS =====

    println!("\n--- Lifetime Bounds in Generics ---");

    let string = String::from("hello");
    let wrapper = Wrapper { value: &string };
    wrapper.print();

    // ===== MULTIPLE LIFETIME ANNOTATIONS =====

    println!("\n--- Complex Lifetime Relationships ---");

    let s1 = "first";
    let s2 = "second";
    let s3 = "third";

    let result = longest_with_an_announcement(s1, s2, s3);
    println!("Result: {}", result);

    // ===== LIFETIME SUBTYPING =====

    println!("\n--- Lifetime Subtyping ---");

    // Lifetimes form a subtyping relationship
    // A longer lifetime is a subtype of a shorter lifetime

    let outer = String::from("outer");
    {
        let inner = String::from("inner");
        // Can use reference with longer lifetime where shorter is expected
        let result = longest(&outer, &inner);
        println!("Longest: {}", result);
    }

    // ===== PRACTICAL EXAMPLES =====

    println!("\n--- Practical Examples ---");

    // Example 1: String splitter
    let text = "Rust is awesome";
    let parts = split_first_word(text);
    if let Some((first, rest)) = parts {
        println!("First: '{}', Rest: '{}'", first, rest);
    }

    // Example 2: Finding largest
    let numbers = vec![1, 5, 3, 2, 4];
    if let Some(largest) = find_largest(&numbers) {
        println!("Largest number: {}", largest);
    }

    // Example 3: Reference holder
    let data = vec![1, 2, 3, 4, 5];
    let holder = RefHolder { data: &data };
    holder.print_data();

    println!("\n=== Key Takeaways ===");
    println!("1. Lifetimes ensure references are valid");
    println!("2. Syntax: &'a T (apostrophe + name + type)");
    println!("3. Don't change how long values live");
    println!("4. Describe relationships between references");
    println!("5. Often elided (inferred) by compiler");
    println!("6. Required in: functions, structs, enums");
    println!("7. 'static means entire program duration");
    println!("8. Prevent dangling references at compile time");

    println!("\n=== End of Lifetimes Tutorial ===");
}

// ===== FUNCTION WITH LIFETIME ANNOTATIONS =====

// The returned reference will be valid for the shorter of the two input lifetimes
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// ===== DIFFERENT LIFETIME PARAMETERS =====

// First parameter's lifetime is used for return value
fn first_word<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    x.split_whitespace().next().unwrap_or("")
}

// ===== STRUCT WITH LIFETIME =====

// This struct holds a reference, so it needs a lifetime annotation
struct ImportantExcerpt<'a> {
    part: &'a str,
}

// ===== METHODS WITH LIFETIMES =====

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    // Lifetime elision: return value gets same lifetime as &self
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("  Attention: {}", announcement);
        self.part
    }
}

// ===== LIFETIME ELISION EXAMPLES =====

// Compiler can infer lifetimes here
fn first_word_elided(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// Without elision, this would be:
// fn first_word<'a>(s: &'a str) -> &'a str

// ===== GENERIC WITH LIFETIME =====

struct Wrapper<'a, T> {
    value: &'a T,
}

impl<'a, T: std::fmt::Display> Wrapper<'a, T> {
    fn print(&self) {
        println!("  Wrapped value: {}", self.value);
    }
}

// ===== MULTIPLE LIFETIMES AND GENERICS =====

use std::fmt::Display;

fn longest_with_an_announcement<'a, 'b>(
    x: &'a str,
    y: &'a str,
    ann: &'b str,
) -> &'a str
where
    'b: 'a, // 'b must outlive 'a
{
    println!("  Announcement: {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// ===== PRACTICAL EXAMPLES =====

// Returns tuple of references with same lifetime as input
fn split_first_word(text: &str) -> Option<(&str, &str)> {
    let mut parts = text.splitn(2, ' ');
    let first = parts.next()?;
    let rest = parts.next().unwrap_or("");
    Some((first, rest))
}

// Find largest element and return reference
fn find_largest<'a>(list: &'a [i32]) -> Option<&'a i32> {
    if list.is_empty() {
        return None;
    }

    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    Some(largest)
}

// Struct holding reference to data
struct RefHolder<'a> {
    data: &'a Vec<i32>,
}

impl<'a> RefHolder<'a> {
    fn print_data(&self) {
        println!("  Data: {:?}", self.data);
    }
}
