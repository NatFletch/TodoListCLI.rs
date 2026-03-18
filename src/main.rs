use crate::shell::Shell;

pub mod shell;
pub mod storage;

fn main() {
    let mut shell = Shell::new();
    shell.start();
}
