mod storage;
mod todo;
mod ui;

use std::env;
use std::error::Error;
use std::path::Path;
use std::process;

use storage::{load_todos, save_todos};

const SAVE_PATH: &str = "save.txt";
const VERSION: &str = "YoDo v0.4";
// version 0.1: initial todo tracker, add/remove tasks, banner and more
// version 0.2: centred text and better project structure
// version 0.3 multiple task support
// version 0.4: header with time, task and keybinding information
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let mut task_name = SAVE_PATH.to_string();
    let mut task_label = "default task".to_string();
    if args.len() >= 2 {
        println!("{}", args[1]);
        if args[1] == "-h" || args[1] == "--help" {
            println!("YoDo tui todo app");
            println!("usage: YoDo [-v --version] [-h --help] [-t --task <task name>]");
            process::exit(0);
        } else if args[1] == "--version" || args[1] == "-v" {
            println!("{}", VERSION);
            process::exit(0);
        } else if (args[1] == "-t" || args[1] == "--task") && args.len() >= 3 {
            task_label = args[2].strip_suffix(".txt").unwrap_or(&args[2]).to_string();
            task_name = format!("{task_label}.txt");
        } else {
            eprintln!("unknown flag '{}'", args[1]);
            process::exit(1);
        }
    }

    let save_path = Path::new(&task_name);
    let mut todo_items = load_todos(save_path)?;
    let result = ui::run(&mut todo_items, &task_label);
    let save_result = save_todos(save_path, &todo_items);

    match (result, save_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(error)) => Err(error.into()),
        (Err(ui_error), Err(save_error)) => {
            Err(format!("{ui_error}; additionally, failed to save todos: {save_error}").into())
        }
    }
}

#[cfg(test)]
mod tests;
