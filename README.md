# TodoListCLI.rs 
## Description
TodoListCLI.rs is my first Rust project where I built a basic shell that can execute commands to manage a todo list. The goal of the project is to build a safe, minimal, fast, todo list to put the skills that I've learned so far to the test in building a basic first project.

## Features
- Fully functional todo list including the ability to add, remove, and complete items
- Command to view the current todo list and the status if each item is completed or not
- Ordered by priority. Priority of a todo item is represented with an 8 bit unsigned integer
- Persistent. Todo lists are stored in a TOML file (to be consistent with Rust using cargo). The todo list object is serialized into TOML format into this file and then deserialized on start up

## Build Instructions
1. Clone this repository with `git clone https://github.com/natfletch/TodoListCLI.rs.git`
2. Change into the project directory `cd todo-list-cli-rs`
3. Build and run with `cargo run`
4. If you wish for the release build: `cargo run --release`
