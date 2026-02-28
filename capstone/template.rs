// Capstone Project Template: Task Manager CLI
//
// This template provides the basic structure. Fill in the TODOs to complete
// the project. Refer to CAPSTONE_PROJECT.md for full requirements.

use std::io::{self, Write};

// ===== TASK STRUCT =====

#[derive(Debug, Clone)]
struct Task {
    id: u32,
    title: String,
    description: String,
    completed: bool,
    created_at: String,
}

impl Task {
    // TODO: Implement new() function
    fn new(id: u32, title: String, description: String) -> Task {
        Task {
            id,
            title,
            description,
            completed: false,
            created_at: current_timestamp(),
        }
    }

    // TODO: Implement display method
    fn display(&self) {
        let status = if self.completed { "[✓]" } else { "[ ]" };
        println!("{}. {} {}", self.id, status, self.title);
    }
}

// ===== TASK MANAGER =====

struct TaskManager {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskManager {
    fn new() -> TaskManager {
        TaskManager {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    // TODO: Implement add_task
    fn add_task(&mut self, title: String, description: String) {
        let task = Task::new(self.next_id, title, description);
        self.tasks.push(task);
        self.next_id += 1;
        println!("Task added!");
    }

    // TODO: Implement list_tasks
    fn list_tasks(&self) {
        if self.tasks.is_empty() {
            println!("No tasks found.");
            return;
        }

        for task in &self.tasks {
            task.display();
        }
    }

    // TODO: Implement list_by_status
    fn list_by_status(&self, completed: bool) {
        // Filter and display tasks by completion status
        // Use iterators!
    }

    // TODO: Implement complete_task
    fn complete_task(&mut self, id: u32) -> Result<(), String> {
        // Find task by ID and mark as complete
        // Return error if not found
        Err(String::from("Not implemented"))
    }

    // TODO: Implement delete_task
    fn delete_task(&mut self, id: u32) -> Result<(), String> {
        // Remove task by ID
        // Return error if not found
        Err(String::from("Not implemented"))
    }

    // TODO: Implement search
    fn search(&self, keyword: &str) {
        // Search in title and description
        // Use iterators and filter
    }

    // TODO: Implement stats
    fn show_stats(&self) {
        // Display total, completed, incomplete counts
        // Calculate percentages
    }

    // TODO: Implement save to file
    fn save_to_file(&self, filename: &str) -> Result<(), String> {
        // Save tasks to JSON file
        // Use std::fs::write or serde_json
        Err(String::from("Not implemented"))
    }

    // TODO: Implement load from file
    fn load_from_file(&mut self, filename: &str) -> Result<(), String> {
        // Load tasks from JSON file
        // Use std::fs::read_to_string and parse
        Err(String::from("Not implemented"))
    }
}

// ===== COMMAND ENUM =====

#[derive(Debug)]
enum Command {
    Add(String),
    List,
    ListComplete,
    ListIncomplete,
    Complete(u32),
    Delete(u32),
    Search(String),
    Stats,
    Help,
    Quit,
}

// TODO: Implement command parsing
fn parse_command(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.trim().split_whitespace().collect();

    if parts.is_empty() {
        return Err(String::from("Empty command"));
    }

    match parts[0] {
        "add" => {
            if parts.len() < 2 {
                return Err(String::from("Usage: add <title>"));
            }
            let title = parts[1..].join(" ");
            Ok(Command::Add(title))
        }
        "list" => {
            if parts.len() == 1 {
                Ok(Command::List)
            } else {
                match parts[1] {
                    "complete" => Ok(Command::ListComplete),
                    "incomplete" => Ok(Command::ListIncomplete),
                    _ => Err(String::from("Invalid list filter")),
                }
            }
        }
        // TODO: Implement other commands
        "quit" => Ok(Command::Quit),
        "help" => Ok(Command::Help),
        _ => Err(String::from("Unknown command. Type 'help' for commands.")),
    }
}

// ===== HELPER FUNCTIONS =====

fn current_timestamp() -> String {
    // Simple timestamp - you can improve this
    String::from("2024-01-01 12:00:00")
}

fn print_help() {
    println!("\n=== Task Manager Commands ===");
    println!("  add <title>           - Add a new task");
    println!("  list                  - List all tasks");
    println!("  list complete         - List completed tasks");
    println!("  list incomplete       - List incomplete tasks");
    println!("  complete <id>         - Mark task as complete");
    println!("  delete <id>           - Delete a task");
    println!("  search <keyword>      - Search tasks");
    println!("  stats                 - Show statistics");
    println!("  help                  - Show this help");
    println!("  quit                  - Exit program");
    println!();
}

// ===== MAIN FUNCTION =====

fn main() {
    let mut manager = TaskManager::new();

    // TODO: Load tasks from file on startup
    // let _ = manager.load_from_file("tasks.json");

    println!("=== Task Manager ===");
    println!("Type 'help' for commands");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match parse_command(&input) {
            Ok(command) => {
                match command {
                    Command::Add(title) => {
                        manager.add_task(title, String::new());
                    }
                    Command::List => {
                        manager.list_tasks();
                    }
                    Command::ListComplete => {
                        manager.list_by_status(true);
                    }
                    Command::ListIncomplete => {
                        manager.list_by_status(false);
                    }
                    Command::Complete(id) => {
                        match manager.complete_task(id) {
                            Ok(()) => println!("Task #{} marked as complete", id),
                            Err(e) => println!("Error: {}", e),
                        }
                    }
                    Command::Delete(id) => {
                        match manager.delete_task(id) {
                            Ok(()) => println!("Task #{} deleted", id),
                            Err(e) => println!("Error: {}", e),
                        }
                    }
                    Command::Search(keyword) => {
                        manager.search(&keyword);
                    }
                    Command::Stats => {
                        manager.show_stats();
                    }
                    Command::Help => {
                        print_help();
                    }
                    Command::Quit => {
                        // TODO: Save tasks before quitting
                        // let _ = manager.save_to_file("tasks.json");
                        println!("Goodbye!");
                        break;
                    }
                }
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }
}

// ===== TESTS =====

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {
        let mut manager = TaskManager::new();
        manager.add_task(String::from("Test"), String::new());
        assert_eq!(manager.tasks.len(), 1);
    }

    // TODO: Add more tests
    // - Test complete_task
    // - Test delete_task
    // - Test search
    // - Test stats
    // - Test command parsing
}

// ===== ADDITIONAL TODOS =====

// TODO: Organize code into modules (task.rs, cli.rs, storage.rs)
// TODO: Implement proper error types (enum TaskError)
// TODO: Add task description when adding
// TODO: Implement edit task functionality
// TODO: Add task priorities (enum Priority)
// TODO: Add due dates
// TODO: Improve timestamp (use chrono crate or std::time)
// TODO: Add color output (colored crate)
// TODO: Implement proper JSON serialization (serde crate)
// TODO: Add comprehensive test suite
// TODO: Add documentation comments
