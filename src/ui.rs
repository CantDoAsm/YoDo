use std::error::Error;

use chrono::Local;
use ncurses::*;

use crate::todo::{TodoItem, make_render_text};

const LOWER_Q: i32 = 'q' as u32 as i32;
const FOOTER_ROWS: i32 = 3;
const STATUS_ROWS: i32 = 1;
const BANNER_COLOR: i16 = 2;
pub(crate) const BANNER: [&str; 4] = [
    "\\ \\ / /__ |  _ \\  ___  ",
    " \\ V / _ \\| | | |/ _ \\ ",
    "  | | (_) | |_| | (_) |",
    "  |_|\\___/|____/ \\___/ ",
];

fn handle_backspace(ch: i32) -> bool {
    ch == KEY_BACKSPACE || ch == 127
}

pub(crate) fn input_row(screen_height: i32) -> i32 {
    screen_height - FOOTER_ROWS - STATUS_ROWS
}

fn read_new_item() -> Result<TodoItem, Box<dyn Error>> {
    let mut name = String::new();
    let row = input_row(getmaxy(stdscr()));

    loop {
        mvprintw(row, 0, &format!("task name: {name}"))?;
        refresh();

        let key = getch();
        if key == LOWER_Q {
            break;
        } else if handle_backspace(key) {
            name.pop();
        } else if key == KEY_ENTER || key == '\n' as i32 {
            mvprintw(row, 0, &" ".repeat(getmaxx(stdscr()).max(0) as usize))?;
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

pub(crate) fn item_capacity(screen_height: i32) -> usize {
    (screen_height - BANNER.len() as i32 - FOOTER_ROWS - STATUS_ROWS).max(0) as usize
}

pub(crate) fn item_limit(screen_height: i32) -> usize {
    item_capacity(screen_height)
}

pub(crate) fn centered_x(screen_width: i32, text: &str) -> i32 {
    (screen_width - text.chars().count() as i32).max(0) / 2
}

pub(crate) fn run(todo_items: &mut Vec<TodoItem>, task_label: &str) -> Result<(), Box<dyn Error>> {
    initscr();
    noecho();
    start_color();
    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);
    keypad(stdscr(), true);
    timeout(1000);
    init_pair(1, COLOR_BLACK, COLOR_WHITE);
    init_pair(BANNER_COLOR, COLOR_CYAN, COLOR_BLACK);

    let result = (|| -> Result<(), Box<dyn Error>> {
        let mut index = 0usize;

        loop {
            clear();
            let screen_width = getmaxx(stdscr());
            attron(COLOR_PAIR(BANNER_COLOR));
            for (line, banner_line) in BANNER.iter().enumerate() {
                mvprintw(
                    line as i32,
                    centered_x(screen_width, banner_line),
                    banner_line,
                )?;
            }
            attroff(COLOR_PAIR(BANNER_COLOR));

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
                let x = centered_x(screen_width, &render_string);
                if index == first_visible + i {
                    attron(COLOR_PAIR(1));
                    mvprintw(row, x, &render_string)?;
                    attroff(COLOR_PAIR(1));
                } else {
                    mvprintw(row, x, &render_string)?;
                }
            }

            if visible_count > 0 && todo_items.len() > visible_count {
                mvprintw(
                    input_row(screen_height),
                    0,
                    &format!(
                        "Showing {}-{} of {} items",
                        first_visible + 1,
                        first_visible + visible_count,
                        todo_items.len()
                    ),
                )?;
            }

            let completed = todo_items.iter().filter(|item| item.done).count();
            let remaining = todo_items.len() - completed;
            let current_task = if todo_items.is_empty() { 0 } else { index + 1 };
            let timestamp = Local::now().format("%d/%m/%Y %H:%S");
            mvprintw(
                screen_height - FOOTER_ROWS,
                0,
                &format!("{task_label} | {timestamp}"),
            )?;
            mvprintw(
                screen_height - FOOTER_ROWS + 1,
                0,
                &format!(
                    "Task {current_task}: {} tasks: {completed} completed | {remaining} remaining",
                    todo_items.len()
                ),
            )?;
            mvprintw(
                screen_height - 1,
                0,
                "Up/Down Select task | Enter Toggle task | N Add task | X Delete last | Q Quit app",
            )?;
            refresh();

            let key = getch();
            if key == LOWER_Q {
                break;
            } else if key == KEY_UP && index > 0 {
                index -= 1;
            } else if key == KEY_DOWN && index + 1 < todo_items.len() {
                index += 1;
            } else if key == KEY_ENTER || key == '\n' as i32 {
                if let Some(item) = todo_items.get_mut(index) {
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
    result
}
