use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::Path;

use crate::todo::{TodoItem, item_from_str};

pub(crate) fn load_todos(path: &Path) -> std::io::Result<Vec<TodoItem>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    let reader = BufReader::new(file);
    let mut todo_items = Vec::new();

    for (line_number, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| {
            std::io::Error::new(
                error.kind(),
                format!(
                    "failed to read {path:?} at line {}: {error}",
                    line_number + 1
                ),
            )
        })?;

        if let Some(item) = item_from_str(&line) {
            todo_items.push(item);
        }
    }

    Ok(todo_items)
}

pub(crate) fn save_todos(path: &Path, todo_items: &[TodoItem]) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    for item in todo_items {
        let status = if item.done { "X" } else { " " };
        writeln!(file, "[{status}]: {}", item.text)?;
    }
    Ok(())
}
