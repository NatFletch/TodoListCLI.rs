use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, fmt::Display, fs, ops::IndexMut};

const FILE_NAME: &'static str = "todo-list.toml";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone)]
pub struct TodoItem {
    name: String,
    priority: u8,
    complete: bool,
}

impl Ord for TodoItem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority)
    }
}

impl PartialOrd for TodoItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Display for TodoItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Name: {}; Priority: {}", self.name, self.priority)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Storage {
    list: Vec<TodoItem>,
}

impl Storage {
    pub fn new() -> Self {
        let contents = match fs::read(FILE_NAME) {
            Ok(contents) => contents,
            Err(_) => Vec::new(),
        };

        if contents.len() == 0 {
            Self { list: Vec::new() }
        } else {
            let deserialized: Storage = toml::from_slice(&contents).unwrap();
            deserialized
        }
    }

    pub fn add(&mut self, name: &String, priority: u8) {
        let insert_pos = self
            .list
            .iter()
            .position(|item| item.priority < priority)
            .unwrap_or_else(|| self.list.len());
        self.list.insert(
            insert_pos,
            TodoItem {
                name: name.to_string(),
                priority,
                complete: false,
            },
        );
        self.save();
    }

    pub fn complete(&mut self, id: usize, option: bool) {
        self.list.index_mut(id).complete = option;
        self.save();
    }

    pub fn remove(&mut self, id: usize) {
        self.list.remove(id);
        self.save();
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn print(&self) {
        if self.list.len() == 0 {
            println!("There are no items in your todo list");
            return;
        }

        for item in self.list.iter().enumerate() {
            let complete_str = if item.1.complete { "X" } else { " " };
            println!("[{}] {}: {}", complete_str, item.0 + 1, item.1);
        }
    }

    fn save(&mut self) {
        let serialized = toml::to_string(&self).expect("Failed to serialize data");
        fs::write(FILE_NAME, serialized).expect("Failed to write serialized data to file");
    }
}
