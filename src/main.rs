use ncurses::*;
use regex::Regex;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::Path;

const LOWER_Q: i32 = 'q' as u32 as i32;
const SAVE_PATH: &str = "save.txt";
const BANNER: [&str; 4] = [
    "\\ \\ / /__ |  _ \\  ___  ",
    " \\ V / _ \\| | | |/ _ \\ ",
    "  | | (_) | |_| | (_) |",
    "  |_|\\___/|____/ \\___/ ",
];

struct TodoItem {
    text: String,
    done: bool,
}

fn make_render_text(done: bool, name: &str) -> String {
    let truth = if done { "X" } else { " " };
    format!("[{}] {}", truth, name)
}

fn handle_backspace(ch: i32) -> bool {
    ch == KEY_BACKSPACE || ch == 127
}

fn read_new_item() -> Result<TodoItem, Box<dyn Error>> {
    let mut name = String::new();

    loop {
        mvprintw(getmaxy(stdscr()) - 1, 0, &format!("task name: {name}"))?;
        refresh();

        let key = getch();
        if key == LOWER_Q {
            break;
        } else if handle_backspace(key) {
            name.pop();
        } else if key == KEY_ENTER || key == '\n' as i32 {
            mvprintw(
                getmaxy(stdscr()) - 1,
                0,
                "                                                    ",
            )?;
            return Ok(TodoItem {
                text: name,
                done: false,
            });
        } else if key >= 0
            && let Ok(character) = char::try_from(key as u32)
            && character.is_ascii()
        {
            name.push(character);
        }
    }

    Ok(TodoItem {
        text: name,
        done: false,
    })
}

fn item_from_str(input: &str) -> Option<TodoItem> {
    let re = Regex::new(r"^\[([0-9Xx ])\]: ?(.+)$").ok()?;
    let caps = re.captures(input)?;
    let status = caps.get(1)?.as_str();
    let text = caps.get(2)?.as_str().trim_end().to_string();

    if text.is_empty() {
        return None;
    }

    Some(TodoItem {
        text,
        done: matches!(status, "1" | "X" | "x"),
    })
}

fn load_todos(path: &Path) -> std::io::Result<Vec<TodoItem>> {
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

fn save_todos(path: &Path, todo_items: &[TodoItem]) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    for item in todo_items {
        let status = if item.done { "X" } else { " " };
        writeln!(file, "[{status}]: {}", item.text)?;
    }
    Ok(())
}

fn item_capacity(screen_height: i32) -> usize {
    (screen_height - BANNER.len() as i32 - 1).max(0) as usize
}

fn item_limit(screen_height: i32) -> usize {
    (screen_height - 2).max(0) as usize
}

fn main() -> Result<(), Box<dyn Error>> {
    let save_path = Path::new(SAVE_PATH);
    let mut todo_items = load_todos(save_path)?;

    initscr();
    noecho();
    start_color();
    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);
    keypad(stdscr(), true);
    init_pair(1, COLOR_BLACK, COLOR_WHITE);

    let result = (|| -> Result<(), Box<dyn Error>> {
        let mut index = 0usize;

        loop {
            clear();
            for (line, banner_line) in BANNER.iter().enumerate() {
                mvprintw(line as i32, 0, banner_line)?;
            }

            let screen_height = getmaxy(stdscr());
            let capacity = item_capacity(screen_height);
            let item_limit = item_limit(screen_height);
            if todo_items.is_empty() || index >= todo_items.len() {
                index = 0;
            }
            let first_visible = if capacity > 0 && index >= capacity {
                index - capacity + 1
            } else {
                0
            };
            let visible_count = todo_items.len().saturating_sub(first_visible).min(capacity);

            for (i, item) in todo_items
                .iter()
                .skip(first_visible)
                .take(visible_count)
                .enumerate()
            {
                let render_string = make_render_text(item.done, &item.text);
                let row = BANNER.len() as i32 + i as i32;
                if index == first_visible + i {
                    attron(COLOR_PAIR(1));
                    mvprintw(row, 0, &render_string)?;
                    attroff(COLOR_PAIR(1));
                } else {
                    mvprintw(row, 0, &render_string)?;
                }
            }

            if visible_count > 0 && todo_items.len() > visible_count {
                mvprintw(
                    screen_height - 1,
                    0,
                    &format!(
                        "Showing {}-{} of {} items",
                        first_visible + 1,
                        first_visible + visible_count,
                        todo_items.len()
                    ),
                )?;
            }
            refresh();

            let key = getch();
            if key == LOWER_Q {
                break;
            } else if key == KEY_UP && index > 0 {
                index -= 1;
            } else if key == KEY_DOWN && index + 1 < todo_items.len() {
                index += 1;
            } else if key == KEY_ENTER || key == '\n' as i32 {
                if let Some(item) = todo_items.get_mut(index as usize) {
                    item.done = !item.done;
                }
            } else if key == 'x' as i32 {
                todo_items.pop();
            } else if key == 'n' as i32 {
                if todo_items.len() >= item_limit {
                    mvprintw(
                        screen_height - 1,
                        0,
                        "Item limit reached. Press any key to continue.",
                    )?;
                    refresh();
                    getch();
                } else {
                    let item = read_new_item()?;
                    if !item.text.is_empty() {
                        todo_items.push(item);
                    }
                }
            }
        }

        refresh();
        clear();
        Ok(())
    })();

    endwin();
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
