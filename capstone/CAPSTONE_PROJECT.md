# Capstone Project: Task Manager CLI

## Overview

Build a complete command-line Task Manager application that demonstrates all 25 Rust concepts you've learned. This project will help you consolidate your knowledge and create a real-world application.

## Project Description

Create a CLI application that manages tasks with the following features:
- Add, list, update, and delete tasks
- Mark tasks as complete/incomplete
- Filter tasks by status
- Save/load tasks from a file
- Search tasks by keyword
- Display statistics

## Concepts Applied

This project uses all 25 tutorial concepts:

### Basics (1-10)
1. **Primitive Types** - Task IDs (integers), completion status (bool)
2. **Compound Types** - Task struct with multiple fields, arrays for task lists
3. **Functions** - Modular functions for each operation
4. **Ownership** - Proper ownership of task data
5. **Borrowing** - Passing tasks by reference
6. **Mutability** - Mutable task lists
7. **Constants** - Configuration constants (max tasks, file paths)
8. **Shadowing** - Transforming user input
9. **Comments** - Well-documented code
10. **Control Flow** - Menu system, validation

### Intermediate (11-20)
11. **Looping** - Menu loop, iterating over tasks
12. **Structs** - Task struct with methods
13. **Enums** - Task status, command types, error types
14. **Error Handling** - Result types for all operations
15. **Collections** - Vec<Task>, HashMap for indexing
16. **Pattern Matching** - Command parsing, status matching
17. **Option/Result** - Safe task retrieval, error handling
18. **Traits** - Display trait for Task, custom traits
19. **Generics** - Generic filter functions
20. **Lifetimes** - Reference handling in functions

### Advanced (21-25)
21. **Modules** - Organize code into modules (task, io, cli)
22. **Closures** - Filter/sort with closures
23. **Iterators** - Process tasks with iterator chains
24. **Smart Pointers** - Optional: Rc for shared data
25. **Testing** - Comprehensive test suite

## Project Structure

```
capstone/
├── CAPSTONE_PROJECT.md    (this file)
├── template.rs             (starter code)
└── solution/               (create your solution here)
    ├── main.rs
    ├── task.rs
    ├── cli.rs
    └── storage.rs
```

## Requirements

### Core Features

#### 1. Task Structure
```rust
struct Task {
    id: u32,
    title: String,
    description: String,
    completed: bool,
    created_at: String,  // Simple timestamp
}
```

#### 2. Commands
- `add <title>` - Add a new task
- `list` - List all tasks
- `list <complete|incomplete>` - Filter by status
- `complete <id>` - Mark task as complete
- `delete <id>` - Delete a task
- `search <keyword>` - Search in title/description
- `stats` - Show statistics
- `quit` - Exit program

#### 3. Persistence
- Save tasks to `tasks.json` file
- Load tasks on startup
- Auto-save on each change

#### 4. Error Handling
- Invalid commands
- Invalid task IDs
- File I/O errors
- Parse errors

### Bonus Features (Optional)
- Task priorities (High, Medium, Low)
- Due dates
- Task categories/tags
- Edit task details
- Undo last operation
- Export to CSV
- Color-coded output (using crates like `colored`)

## Implementation Steps

### Phase 1: Basic Structure (Concepts 1-10)
1. Define Task struct
2. Create TaskManager struct to hold Vec<Task>
3. Implement add_task() function
4. Implement list_tasks() function
5. Create basic CLI menu loop

### Phase 2: Core Operations (Concepts 11-15)
6. Implement complete_task()
7. Implement delete_task()
8. Add error handling with Result
9. Use enums for TaskStatus and Command
10. Add search functionality

### Phase 3: Advanced Features (Concepts 16-20)
11. Pattern matching for command parsing
12. Generic filter function
13. Implement traits (Display, etc.)
14. Add comprehensive error types
15. Optimize with references and lifetimes

### Phase 4: Polish (Concepts 21-25)
16. Organize into modules
17. Add iterator-based operations
18. Implement file persistence (JSON)
19. Write comprehensive tests
20. Add documentation

## Example Usage

```bash
$ cargo run

=== Task Manager ===
Commands: add, list, complete, delete, search, stats, quit

> add Buy groceries
Task added: #1 "Buy groceries"

> add Finish Rust tutorial
Task added: #2 "Finish Rust tutorial"

> list
1. [ ] Buy groceries
2. [ ] Finish Rust tutorial

> complete 2
Task #2 marked as complete

> list
1. [ ] Buy groceries
2. [✓] Finish Rust tutorial

> stats
Total tasks: 2
Completed: 1 (50%)
Incomplete: 1 (50%)

> quit
Tasks saved. Goodbye!
```

## Evaluation Criteria

### Must Have (Required)
- ✅ All CRUD operations (Create, Read, Update, Delete)
- ✅ Proper error handling
- ✅ File persistence
- ✅ Clean, commented code
- ✅ Uses at least 20 of the 25 concepts

### Should Have (Recommended)
- ✅ Modular code organization
- ✅ Comprehensive tests
- ✅ Good user experience
- ✅ Input validation

### Nice to Have (Bonus)
- ✅ Additional features beyond requirements
- ✅ External crates (serde for JSON, colored for output)
- ✅ Advanced error types
- ✅ Documentation with examples

## Getting Started

1. Start with `template.rs` - it provides the basic structure
2. Implement features incrementally
3. Test each feature before moving to the next
4. Refer back to tutorial files when needed
5. Don't be afraid to refactor as you learn!

## Tips

1. **Start Simple** - Get basic add/list working first
2. **Test Early** - Write tests as you go
3. **Refactor Often** - Clean up code as you learn better patterns
4. **Use match** - Pattern matching makes command parsing clean
5. **Handle Errors** - Use Result<T, E> for all fallible operations
6. **Iterate** - Use iterator chains for elegant data processing
7. **Document** - Write doc comments for public functions

## Resources

- Tutorial files in `../tutorials/`
- Exercise files in `../exercises/`
- Rust Book: https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/

## Submission

When complete, your solution should include:
1. Working source code
2. README explaining how to run
3. Test suite with `cargo test`
4. Comments explaining key decisions

## Challenge Extensions

Once you finish the basic project:
- Add a web API using a framework like `actix-web`
- Create a GUI with `gtk-rs` or similar
- Add database support with `diesel`
- Implement task sharing across users
- Add task dependencies
- Create recurring tasks

---

**Good luck!** This project will solidify your Rust knowledge and give you a portfolio piece to show your skills.

Remember: The goal is learning, not perfection. Start simple and iterate!
