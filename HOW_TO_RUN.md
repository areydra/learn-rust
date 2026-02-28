# How to Run Rust Programs

This guide will help you install Rust and run the tutorial examples and exercises.

## Table of Contents
- [Installing Rust](#installing-rust)
- [Verifying Installation](#verifying-installation)
- [Running Tutorial Files](#running-tutorial-files)
- [Working with Exercises](#working-with-exercises)
- [Using Cargo (Optional)](#using-cargo-optional)
- [Common Errors](#common-errors)
- [Development Tools](#development-tools)

## Installing Rust

### On macOS, Linux, or WSL

Open a terminal and run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the on-screen instructions. The installer will:
- Download and install `rustc` (the Rust compiler)
- Install `cargo` (Rust's package manager and build tool)
- Install `rustup` (toolchain manager)
- Configure your PATH

After installation, **restart your terminal** or run:
```bash
source $HOME/.cargo/env
```

### On Windows

Download and run the installer from: https://rustup.rs/

Alternative: Use the Visual Studio installer, which includes Rust support.

### Updating Rust

Keep Rust up to date with:
```bash
rustup update
```

## Verifying Installation

Check that Rust is installed correctly:

```bash
# Check Rust compiler version
rustc --version

# Check Cargo version
cargo --version

# Check rustup version
rustup --version
```

You should see version numbers for all three commands.

## Running Tutorial Files

There are two main ways to run Rust programs: using `rustc` directly or using `cargo`.

### Method 1: Using rustc (Direct Compilation)

This is the simplest method for single-file programs like our tutorials:

```bash
# Navigate to the LearnRust directory
cd /path/to/LearnRust

# Compile a tutorial
rustc tutorials/01_primitive_types.rs

# Run the compiled executable
./01_primitive_types            # On macOS/Linux
01_primitive_types.exe          # On Windows
```

**Full Example:**
```bash
# Compile and run topic 1
rustc tutorials/01_primitive_types.rs
./01_primitive_types

# Compile and run topic 5
rustc tutorials/05_borrowing_references.rs
./05_borrowing_references
```

### Method 2: Compile and Run in One Line

```bash
# On macOS/Linux
rustc tutorials/01_primitive_types.rs && ./01_primitive_types

# On Windows
rustc tutorials/01_primitive_types.rs && 01_primitive_types.exe
```

### Cleaning Up Executables

After running tutorials, you'll have executable files. To remove them:

```bash
# Remove all executables (macOS/Linux)
rm 01_primitive_types 02_compound_types 03_functions
# ... etc

# Remove all executables matching a pattern
rm [0-9][0-9]_*

# On Windows
del *.exe
```

## Working with Exercises

Exercises are structured similarly to tutorials:

```bash
# Compile an exercise file
rustc exercises/01_primitive_types_ex.rs

# Run the exercise
./01_primitive_types_ex
```

**Workflow for completing exercises:**

1. **Read the exercise file** - Open it in a text editor to see the challenges
2. **Edit the file** - Complete the TODO sections
3. **Compile** - Run `rustc exercises/XX_topic_ex.rs`
4. **Fix errors** - Read compiler messages and fix issues
5. **Run** - Execute the compiled program
6. **Verify** - Check that output matches expectations

```bash
# Example workflow
nano exercises/01_primitive_types_ex.rs    # Edit
rustc exercises/01_primitive_types_ex.rs   # Compile
./01_primitive_types_ex                    # Run
```

## Using Cargo (Optional)

While our tutorials use `rustc` directly, you can also use Cargo:

### Creating a Cargo Project

```bash
# Create a new project
cargo new my_rust_project
cd my_rust_project

# Run the project
cargo run

# Build without running
cargo build

# Build optimized version
cargo build --release
```

### Cargo Commands

```bash
cargo new <name>        # Create new project
cargo build             # Compile the project
cargo run               # Compile and run
cargo test              # Run tests
cargo check             # Check code without building
cargo clean             # Remove build artifacts
cargo doc --open        # Build and open documentation
```

### Using Cargo for Tutorials (Advanced)

You can create a workspace for all tutorials:

```bash
# Create Cargo.toml in LearnRust root
nano Cargo.toml
```

Add:
```toml
[workspace]
members = []

[[bin]]
name = "01_primitive_types"
path = "tutorials/01_primitive_types.rs"

# Add more bins for each tutorial
```

Then run:
```bash
cargo run --bin 01_primitive_types
```

## Common Errors

### Error: "rustc: command not found"

**Problem:** Rust is not installed or PATH is not set.

**Solution:**
```bash
# Check if Rust is in your PATH
echo $PATH | grep cargo

# If not, add to PATH
source $HOME/.cargo/env

# Or manually
export PATH="$HOME/.cargo/bin:$PATH"
```

### Error: "cannot find function `main`"

**Problem:** Rust programs need a `main` function as the entry point.

**Solution:** Ensure your file has:
```rust
fn main() {
    // Your code here
}
```

### Error: "linker `cc` not found" (macOS)

**Problem:** Missing C compiler.

**Solution:**
```bash
xcode-select --install
```

### Error: "linker link.exe not found" (Windows)

**Problem:** Missing Visual Studio build tools.

**Solution:** Install Visual Studio Build Tools from Microsoft.

### Compilation Warnings

Rust compiler will show warnings for unused variables, dead code, etc. These are helpful:

```rust
// Warning: unused variable
let x = 5;

// Fix: Use underscore prefix for intentionally unused variables
let _x = 5;
```

## Development Tools

### Recommended Text Editors/IDEs

1. **VS Code** (Recommended)
   - Install "rust-analyzer" extension
   - Excellent code completion and error checking

2. **IntelliJ IDEA / CLion**
   - Install "Rust" plugin
   - Full IDE features

3. **Vim/Neovim**
   - Use rust.vim and coc-rust-analyzer

4. **Emacs**
   - Use rustic-mode

### Useful Rust Tools

```bash
# Format code automatically
rustfmt main.rs

# Lint and catch common mistakes
cargo clippy

# Check code quickly without building
cargo check
```

### The Rust Playground

Test code online without installing anything:
- Visit: https://play.rust-lang.org/
- Write code, click "Run"
- Great for quick experiments

## Typical Workflow

Here's a typical workflow for working through this tutorial:

```bash
# 1. Read the tutorial
cat tutorials/01_primitive_types.rs

# 2. Run the tutorial
rustc tutorials/01_primitive_types.rs && ./01_primitive_types

# 3. Open the exercise in your editor
code exercises/01_primitive_types_ex.rs  # or nano, vim, etc.

# 4. Complete the exercises in the file

# 5. Compile and fix errors
rustc exercises/01_primitive_types_ex.rs

# 6. Run and verify
./01_primitive_types_ex

# 7. Move to next topic
rustc tutorials/02_compound_types.rs && ./02_compound_types
```

## Getting Help

- **Compiler errors** - Read them carefully! Rust errors are very informative
- **Documentation** - `rustup doc` opens offline docs
- **The Rust Book** - https://doc.rust-lang.org/book/
- **Rust Users Forum** - https://users.rust-lang.org/
- **Stack Overflow** - Tag: [rust]

## Tips for Success

1. **Start from Topic 1** - Topics build on each other
2. **Actually run the code** - Don't just read it
3. **Break things** - Modify code to see what happens
4. **Read error messages** - They teach you Rust's rules
5. **Do every exercise** - Active practice is essential
6. **Take your time** - Rust's learning curve is real but worth it

---

You're now ready to start learning Rust! Begin with `tutorials/01_primitive_types.rs`.
