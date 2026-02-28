// Topic 24: Smart Pointers in Rust
//
// Smart pointers are data structures that act like pointers but have
// additional metadata and capabilities. The most common are:
// Box<T>, Rc<T>, RefCell<T>, Arc<T>

use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    println!("=== Smart Pointers in Rust ===\n");

    // ===== BOX<T> - HEAP ALLOCATION =====

    println!("--- Box<T> (Heap Allocation) ---");

    // Box stores data on the heap
    let b = Box::new(5);
    println!("Boxed value: {}", b);

    // Use case 1: Recursive types
    let list = List::Cons(1,
        Box::new(List::Cons(2,
            Box::new(List::Cons(3,
                Box::new(List::Nil))))));

    print_list(&list);

    // Use case 2: Large data
    let large_data = Box::new([0; 1000]);
    println!("Boxed large array (1000 elements)");

    // Use case 3: Trait objects
    let shape: Box<dyn Shape> = Box::new(Circle { radius: 5.0 });
    println!("Circle area: {:.2}", shape.area());

    // ===== DEREF TRAIT =====

    println!("\n--- Deref Trait (Automatic Dereferencing) ---");

    let x = 5;
    let y = Box::new(x);

    // Can use Box like a reference
    println!("x = {}", x);
    println!("*y = {}", *y);

    if x == *y {
        println!("x and *y are equal");
    }

    // Deref coercion
    let s = Box::new(String::from("hello"));
    print_string(&s); // Box<String> -> &String -> &str

    // ===== RC<T> - REFERENCE COUNTING =====

    println!("\n--- Rc<T> (Multiple Ownership) ---");

    // Rc allows multiple owners
    let a = Rc::new(String::from("Hello"));
    println!("Rc count: {}", Rc::strong_count(&a));

    let b = Rc::clone(&a);
    println!("Rc count after clone: {}", Rc::strong_count(&a));

    {
        let c = Rc::clone(&a);
        println!("Rc count in scope: {}", Rc::strong_count(&a));
    }

    println!("Rc count after scope: {}", Rc::strong_count(&a));

    // Rc with shared data
    let shared = Rc::new(vec![1, 2, 3]);
    let owner1 = Rc::clone(&shared);
    let owner2 = Rc::clone(&shared);

    println!("Shared vec: {:?}", shared);
    println!("Owner1: {:?}", owner1);
    println!("Owner2: {:?}", owner2);

    // ===== REFCELL<T> - INTERIOR MUTABILITY =====

    println!("\n--- RefCell<T> (Interior Mutability) ---");

    // RefCell allows mutation even when immutable
    let data = RefCell::new(5);

    *data.borrow_mut() += 10;
    println!("RefCell value: {}", data.borrow());

    // borrow() - immutable borrow
    let borrowed = data.borrow();
    println!("Borrowed: {}", borrowed);
    drop(borrowed); // Must drop before mut borrow

    // borrow_mut() - mutable borrow
    let mut borrowed_mut = data.borrow_mut();
    *borrowed_mut += 5;
    drop(borrowed_mut);

    println!("After mutation: {}", data.borrow());

    // ===== RC + REFCELL =====

    println!("\n--- Rc<RefCell<T>> (Shared Mutable Data) ---");

    let value = Rc::new(RefCell::new(5));

    let a = Rc::clone(&value);
    let b = Rc::clone(&value);

    *a.borrow_mut() += 10;
    *b.borrow_mut() += 20;

    println!("Final value: {}", value.borrow());

    // ===== WEAK<T> - PREVENTING CYCLES =====

    println!("\n--- Weak<T> (Prevent Reference Cycles) ---");

    let owner = Rc::new(RefCell::new(Node {
        value: 10,
        parent: RefCell::new(None),
        children: RefCell::new(vec![]),
    }));

    let child = Rc::new(RefCell::new(Node {
        value: 5,
        parent: RefCell::new(Some(Rc::downgrade(&owner))),
        children: RefCell::new(vec![]),
    }));

    owner.borrow_mut().children.borrow_mut().push(Rc::clone(&child));

    println!("Owner value: {}", owner.borrow().value);
    println!("Child value: {}", child.borrow().value);

    // ===== CELL<T> =====

    println!("\n--- Cell<T> (Copy Types) ---");

    use std::cell::Cell;

    // Cell for Copy types
    let c = Cell::new(5);

    println!("Cell value: {}", c.get());
    c.set(10);
    println!("After set: {}", c.get());

    // ===== SMART POINTER COMPARISON =====

    println!("\n--- When to Use Each ---");

    println!("Box<T>:");
    println!("  - Single ownership");
    println!("  - Heap allocation");
    println!("  - Recursive types");

    println!("\nRc<T>:");
    println!("  - Multiple ownership");
    println!("  - Immutable data");
    println!("  - Single-threaded");

    println!("\nRefCell<T>:");
    println!("  - Interior mutability");
    println!("  - Runtime borrow checking");
    println!("  - Single-threaded");

    println!("\nRc<RefCell<T>>:");
    println!("  - Multiple owners");
    println!("  - Mutable data");
    println!("  - Single-threaded");

    println!("\nArc<T> (multi-threaded Rc):");
    println!("  - Thread-safe reference counting");

    println!("\nMutex<T> (multi-threaded RefCell):");
    println!("  - Thread-safe interior mutability");

    // ===== PRACTICAL EXAMPLE =====

    println!("\n--- Practical Example: Tree Structure ---");

    let root = Rc::new(RefCell::new(TreeNode {
        value: 1,
        left: None,
        right: None,
    }));

    let left_child = Rc::new(RefCell::new(TreeNode {
        value: 2,
        left: None,
        right: None,
    }));

    let right_child = Rc::new(RefCell::new(TreeNode {
        value: 3,
        left: None,
        right: None,
    }));

    root.borrow_mut().left = Some(Rc::clone(&left_child));
    root.borrow_mut().right = Some(Rc::clone(&right_child));

    println!("Tree root: {}", root.borrow().value);
    if let Some(ref left) = root.borrow().left {
        println!("  Left: {}", left.borrow().value);
    }
    if let Some(ref right) = root.borrow().right {
        println!("  Right: {}", right.borrow().value);
    }

    println!("\n=== Key Takeaways ===");
    println!("1. Smart pointers own the data they point to");
    println!("2. Box<T>: single ownership, heap allocation");
    println!("3. Rc<T>: multiple ownership (reference counting)");
    println!("4. RefCell<T>: interior mutability");
    println!("5. Combine Rc + RefCell for shared mutable data");
    println!("6. Weak<T>: prevent reference cycles");
    println!("7. Deref trait enables automatic dereferencing");
    println!("8. Use Arc/Mutex for multi-threaded scenarios");

    println!("\n=== End of Smart Pointers Tutorial ===");
}

// ===== RECURSIVE TYPE WITH BOX =====

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn print_list(list: &List) {
    match list {
        List::Cons(value, next) => {
            print!("{} -> ", value);
            print_list(next);
        }
        List::Nil => println!("Nil"),
    }
}

// ===== TRAIT OBJECT =====

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.radius * self.radius
    }
}

// ===== DEREF COERCION =====

fn print_string(s: &str) {
    println!("  String: {}", s);
}

// ===== WEAK REFERENCE EXAMPLE =====

use std::rc::Weak;

struct Node {
    value: i32,
    parent: RefCell<Option<Weak<RefCell<Node>>>>,
    children: RefCell<Vec<Rc<RefCell<Node>>>>,
}

// ===== TREE EXAMPLE =====

struct TreeNode {
    value: i32,
    left: Option<Rc<RefCell<TreeNode>>>,
    right: Option<Rc<RefCell<TreeNode>>>,
}
