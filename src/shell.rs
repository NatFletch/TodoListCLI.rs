use std::{
    self,
    io::{self, Write},
    process::exit,
};

use crate::storage::Storage;

const SHELL_PREFIX: &'static str = "TODO> ";

pub struct Shell {
    is_running: bool,
    storage: Storage,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            is_running: false,
            storage: Storage::new(),
        }
    }

    pub fn start(&mut self) {
        self.is_running = true;
        self.begin_loop();
    }

    fn begin_loop(&mut self) {
        while self.is_running {
            print!("{}", SHELL_PREFIX);
            io::stdout().flush().unwrap();

            let Some(input) = self.read_line("") else {
                println!("Exitting...");
                return;
            };
            self.process_input(input);
        }
    }

    fn process_input(&mut self, value: String) {
        match value.trim().to_ascii_lowercase().as_str() {
            "help" => Self::view_help(),
            "add" | "new" => self.add_command(),
            "complete" => self.complete_command(true),
            "uncomplete" => self.complete_command(false),
            "delete" | "remove" => self.remove_command(),
            "view" | "list" | "ls" => self.view_command(),
            "exit" | "quit" => self.end(),
            _ => println!("Unknown input"),
        }
    }

    fn view_help() {
        println!(
            "
    Yet another CLI todo list (in rust!)

    Usage: [command]

    Commands:

    help: views the help command
    add: adds a new todo list item (aliases: new)
    complete: completes a todo list item
    uncomplete: uncompletes a todo list item
    delete: deletes a todo list item (aliases: remove)
    view: views the todo list (aliases: list, ls)
    exit: exits the todo list shell (aliases: quit)"
        );
    }

    fn read_line(&mut self, prompt: &str) -> Option<String> {
        let mut buf = String::new();
        print!("{prompt}");
        io::stdout().flush().unwrap();
        match io::stdin().read_line(&mut buf) {
            Ok(0) => None,
            Ok(_) => Some(String::from(buf.trim())),
            Err(e) => {
                println!("Unexpected error: {e}");
                self.end();
                exit(1);
            }
        }
    }

    fn add_command(&mut self) {
        let Some(name) = self.read_line("Enter the name of your todo: ") else {
            println!("Exiting...");
            return;
        };

        let priority: u8 = loop {
            let Some(input) = self.read_line("Enter the priority of your todo (0-255): ") else {
                println!("Exiting...");
                return;
            };

            match input.parse() {
                Ok(num) => break num,
                Err(_) => println!("Invalid input! Please enter a number from 0-255"),
            }
        };

        self.storage.add(&name, priority);
        println!(
            "Successfully added todo with name: {}, priority: {}, to your todo list!",
            name, priority
        );
    }

    fn complete_command(&mut self, option: bool) {
        let id: usize = loop {
            print!(
                "Enter the ID of the todo item you wish to mark as {}: ",
                if option { "complete" } else { "uncomplete" }
            );
            let Some(num) = self.read_line("") else {
                println!("Exitting...");
                self.end();
                return;
            };

            match num.parse() {
                Ok(i) => {
                    if i == 0 || i - 1 >= self.storage.len() {
                        println!("ID: {} is not an ID in your todo list. Please try again", i);
                        continue;
                    }
                    break i;
                }
                Err(_) => println!("Invalid input! Please try again!"),
            };
        };

        self.storage.complete(id - 1, option);
        println!("Successfully marked todo with ID {} as complete!", id);
    }

    fn remove_command(&mut self) {
        let id: usize = loop {
            let Some(num) = self.read_line("Enter the ID of the todo item you wish to delete: ")
            else {
                println!("Exitting...");
                self.end();
                return;
            };

            match num.parse() {
                Ok(i) => {
                    if i == 0 || i - 1 >= self.storage.len() {
                        println!("ID: {} is not an ID in your todo list. Please try again", i);
                        continue;
                    }
                    break i;
                }
                Err(_) => println!("Invalid input! Please try again!"),
            };
        };

        self.storage.remove(id - 1);
        println!("Successfully removed todo with ID {}", id);
    }

    fn view_command(&self) {
        self.storage.print();
    }

    pub fn end(&mut self) {
        self.is_running = false;
    }
}
