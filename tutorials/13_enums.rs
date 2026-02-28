// Topic 13: Introduction to Enums in Rust
//
// Enums (enumerations) let you define a type by enumerating its possible variants.
// They're incredibly powerful in Rust and can hold data.

// Simple enum
enum Direction {
    North,
    South,
    East,
    West,
}

// Enum with data
enum Message {
    Quit,                       // No data
    Move { x: i32, y: i32 },   // Named fields (like struct)
    Write(String),              // Single value
    ChangeColor(i32, i32, i32), // Tuple values
}

// Enum for IP addresses
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main() {
    println!("=== Enums in Rust ===\n");

    // ===== CREATING ENUM VALUES =====

    println!("--- Creating Enum Values ---");

    let north = Direction::North;
    let east = Direction::East;

    println!("Created direction values");
    move_direction(north);
    move_direction(east);

    // ===== ENUMS WITH DATA =====

    println!("\n--- Enums with Data ---");

    let quit = Message::Quit;
    let move_msg = Message::Move { x: 10, y: 20 };
    let write_msg = Message::Write(String::from("Hello"));
    let color_msg = Message::ChangeColor(255, 0, 0);

    process_message(quit);
    process_message(move_msg);
    process_message(write_msg);
    process_message(color_msg);

    // ===== ENUM VARIANTS AS TYPES =====

    println!("\n--- Enum Variants ---");

    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));

    print_ip(home);
    print_ip(loopback);

    // ===== THE OPTION ENUM =====

    println!("\n--- Option Enum (Built-in) ---");

    // Option is defined as: enum Option<T> { Some(T), None }
    // Used when a value might be present or absent

    let some_number = Some(5);
    let some_string = Some("hello");
    let absent_number: Option<i32> = None;

    println!("Some number: {:?}", some_number);
    println!("Some string: {:?}", some_string);
    println!("Absent number: {:?}", absent_number);

    // Option prevents null pointer errors!
    let x = 5;
    let y = Some(5);

    // Can use x directly
    println!("x = {}", x);

    // Must handle Option before using
    // println!("y = {}", y); // Error! Can't use Option<i32> as i32

    // ===== MATCHING ENUMS =====

    println!("\n--- Matching Enums ---");

    let dir = Direction::South;
    match dir {
        Direction::North => println!("Going north!"),
        Direction::South => println!("Going south!"),
        Direction::East => println!("Going east!"),
        Direction::West => println!("Going west!"),
    }

    // Match with return value
    let result = match dir {
        Direction::North => "north",
        Direction::South => "south",
        Direction::East => "east",
        Direction::West => "west",
    };
    println!("Result: {}", result);

    // ===== MATCHING WITH DATA =====

    println!("\n--- Matching Enums with Data ---");

    let ip = IpAddr::V4(192, 168, 1, 1);

    match ip {
        IpAddr::V4(a, b, c, d) => {
            println!("IPv4 address: {}.{}.{}.{}", a, b, c, d);
        }
        IpAddr::V6(addr) => {
            println!("IPv6 address: {}", addr);
        }
    }

    // ===== MATCHING OPTION =====

    println!("\n--- Matching Option ---");

    let number = Some(7);
    match number {
        Some(val) => println!("Got a value: {}", val),
        None => println!("No value!"),
    }

    let nothing: Option<i32> = None;
    match nothing {
        Some(val) => println!("Got a value: {}", val),
        None => println!("No value!"),
    }

    // ===== IF LET =====

    println!("\n--- If Let (Concise Matching) ---");

    let some_value = Some(3);

    // Instead of:
    match some_value {
        Some(3) => println!("three from match"),
        _ => (),
    }

    // Use if let:
    if let Some(3) = some_value {
        println!("three from if let");
    }

    // With else
    let number = Some(7);
    if let Some(7) = number {
        println!("lucky seven!");
    } else {
        println!("not seven");
    }

    // ===== METHODS ON ENUMS =====

    println!("\n--- Methods on Enums ---");

    let msg = Message::Write(String::from("Hello!"));
    msg.call();

    let move_msg = Message::Move { x: 5, y: 10 };
    move_msg.call();

    // ===== ENUM WITH DIFFERENT DATA TYPES =====

    println!("\n--- Complex Enum Example ---");

    let order1 = OrderStatus::Pending;
    let order2 = OrderStatus::Shipped(String::from("ABC123"));
    let order3 = OrderStatus::Delivered { date: String::from("2024-01-15") };

    check_order(order1);
    check_order(order2);
    check_order(order3);

    // ===== PRACTICAL EXAMPLE: RESULT =====

    println!("\n--- Result Enum (Preview) ---");

    // Result is like Option but for errors
    // enum Result<T, E> { Ok(T), Err(E) }

    let success: Result<i32, String> = Ok(42);
    let failure: Result<i32, String> = Err(String::from("Error!"));

    match success {
        Ok(value) => println!("Success: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    match failure {
        Ok(value) => println!("Success: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    println!("\n=== Key Takeaways ===");
    println!("1. Enums define types with multiple variants");
    println!("2. Variants can hold different types of data");
    println!("3. Use match to handle all variants");
    println!("4. Option<T> represents optional values (Some/None)");
    println!("5. Result<T, E> represents success/failure (Ok/Err)");
    println!("6. if let provides concise matching");
    println!("7. Enums can have methods (impl blocks)");
    println!("8. Enums prevent null-related bugs");

    println!("\n=== End of Enums Tutorial ===");
}

fn move_direction(dir: Direction) {
    match dir {
        Direction::North => println!("  Moving north ↑"),
        Direction::South => println!("  Moving south ↓"),
        Direction::East => println!("  Moving east →"),
        Direction::West => println!("  Moving west ←"),
    }
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => {
            println!("  Quit message received");
        }
        Message::Move { x, y } => {
            println!("  Move to coordinates: ({}, {})", x, y);
        }
        Message::Write(text) => {
            println!("  Write message: {}", text);
        }
        Message::ChangeColor(r, g, b) => {
            println!("  Change color to RGB({}, {}, {})", r, g, b);
        }
    }
}

fn print_ip(ip: IpAddr) {
    match ip {
        IpAddr::V4(a, b, c, d) => {
            println!("  IPv4: {}.{}.{}.{}", a, b, c, d);
        }
        IpAddr::V6(addr) => {
            println!("  IPv6: {}", addr);
        }
    }
}

// Implementing methods on enum
impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("  Calling quit"),
            Message::Move { x, y } => println!("  Calling move({}, {})", x, y),
            Message::Write(s) => println!("  Calling write: {}", s),
            Message::ChangeColor(r, g, b) => println!("  Calling color({}, {}, {})", r, g, b),
        }
    }
}

// Another practical enum
enum OrderStatus {
    Pending,
    Shipped(String),  // Tracking number
    Delivered { date: String },
    Cancelled,
}

fn check_order(status: OrderStatus) {
    match status {
        OrderStatus::Pending => {
            println!("  Order is pending");
        }
        OrderStatus::Shipped(tracking) => {
            println!("  Order shipped! Tracking: {}", tracking);
        }
        OrderStatus::Delivered { date } => {
            println!("  Order delivered on {}", date);
        }
        OrderStatus::Cancelled => {
            println!("  Order was cancelled");
        }
    }
}
