# Learn Rust - Comprehensive Tutorial

A complete, hands-on Rust programming tutorial covering 25 essential topics with exercises and a capstone project.

## Learning Path

This tutorial is designed to take you from Rust basics to advanced concepts through practical, runnable examples.

### Foundations (Topics 1-9)
1. **Primitive Data Types** - Integers, floats, booleans, characters
2. **Compound Data Types** - Tuples and arrays
3. **Functions** - Defining and calling functions, parameters, return values
4. **Ownership** - Rust's unique memory management system
5. **Borrowing and References** - Lending data without transferring ownership
6. **Variables and Mutability** - let, mut, and immutability by default
7. **Constants** - Compile-time constants and static values
8. **Shadowing** - Variable rebinding and type changing
9. **Comments** - Documentation and inline comments

### Control Flow & Data Structures (Topics 10-15)
10. **Introduction to Control Flow** - if, else, conditional expressions
11. **Looping Mechanisms** - loop, while, for, break, continue
12. **Defining Structs** - Custom data types and methods
13. **Introduction to Enums** - Sum types and variants
14. **Error Handling Techniques** - panic!, unwrap, expect basics
15. **Collection Types** - Vec, HashMap, HashSet

### Intermediate Concepts (Topics 16-20)
16. **Pattern Matching** - match expressions, if let, while let
17. **Option & Result** - Handling absence and errors idiomatically
18. **Traits** - Defining shared behavior and polymorphism
19. **Generics** - Writing flexible, reusable code
20. **Lifetimes** - Advanced borrowing and reference validity

### Advanced Topics (Topics 21-25)
21. **Modules & Packages** - Code organization, visibility, crates
22. **Closures** - Anonymous functions and environment capturing
23. **Iterators** - Lazy evaluation and functional programming
24. **Smart Pointers** - Box, Rc, RefCell, Arc for advanced memory management
25. **Testing** - Unit tests, integration tests, test-driven development

## Repository Structure

```
LearnRust/
├── README.md                    # This file
├── HOW_TO_RUN.md               # Installation and running guide
├── tutorials/                   # 25 tutorial files with examples
├── exercises/                   # 25 exercise files for practice
├── capstone/                    # Final project combining all concepts
└── .gitignore
```

## How to Use This Tutorial

1. **Read HOW_TO_RUN.md** - Set up your Rust environment
2. **Follow the numbered sequence** - Topics build upon each other
3. **For each topic**:
   - Read and run the tutorial file: `rustc tutorials/01_primitive_types.rs && ./01_primitive_types`
   - Complete the exercises: `rustc exercises/01_primitive_types_ex.rs`
   - Experiment with the code - modify and break things to learn!
4. **Complete the capstone project** - Apply everything you've learned

## Quick Start

```bash
# Install Rust (see HOW_TO_RUN.md for details)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Run your first tutorial
rustc tutorials/01_primitive_types.rs
./01_primitive_types

# Try the exercises
rustc exercises/01_primitive_types_ex.rs
./01_primitive_types_ex
```

## Learning Tips

- **Don't rush** - Rust has unique concepts that take time to internalize
- **Fight the borrow checker** - It's teaching you to write safe code
- **Run every example** - Seeing output reinforces learning
- **Do all exercises** - Active practice is key to mastery
- **Read error messages** - Rust's compiler errors are incredibly helpful
- **Experiment freely** - The compiler will catch mistakes

## Additional Resources

- [The Rust Book](https://doc.rust-lang.org/book/) - Official comprehensive guide
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Learn by running examples
- [Rustlings](https://github.com/rust-lang/rustlings) - Small exercises to get started
- [Rust Playground](https://play.rust-lang.org/) - Test code in your browser

## Contributing

Found a bug or want to improve an example? Feel free to:
- Report issues
- Suggest improvements
- Share your capstone project solutions

## License

This tutorial is created for educational purposes. Feel free to use and modify for your learning journey.

---

**Happy Learning!** Remember: every Rust developer struggled with the borrow checker at first. Persistence pays off!
