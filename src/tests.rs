use crate::storage::{load_todos, save_todos};
use crate::todo::{TodoItem, item_from_str};
use crate::ui::{BANNER, centered_x, input_row, item_capacity, item_limit};

#[test]
fn parses_done_item() {
    let Some(item) = item_from_str("[1]: finish report") else {
        panic!("valid done item should parse");
    };
    assert!(item.done);
    assert_eq!(item.text, "finish report");
}

#[test]
fn parses_legacy_checkbox_item() {
    let Some(item) = item_from_str("[ ]:Welcome") else {
        panic!("valid checkbox item should parse");
    };
    assert!(!item.done);
    assert_eq!(item.text, "Welcome");
}

#[test]
fn rejects_malformed_item() {
    assert!(item_from_str("not a todo").is_none());
    assert!(item_from_str("[ ]:").is_none());
}

#[test]
fn item_capacity_reserves_banner_and_footer_rows() {
    assert_eq!(item_capacity(24), 16);
    assert_eq!(item_capacity(5), 0);
}

#[test]
fn item_limit_reserves_banner_and_footer_rows() {
    assert_eq!(item_limit(24), 16);
    assert_eq!(item_limit(1), 0);
}

#[test]
fn new_task_prompt_uses_first_reserved_row_above_footer() {
    assert_eq!(input_row(24), 20);
    assert_eq!(BANNER.len() + item_capacity(24), input_row(24) as usize);
}

#[test]
fn centers_text_and_clamps_wide_text_to_left_edge() {
    assert_eq!(centered_x(80, "1234"), 38);
    assert_eq!(centered_x(5, "123456"), 0);
}

#[test]
fn saves_and_reloads_todo_state() {
    let path = std::env::temp_dir().join(format!("todo-save-test-{}", std::process::id()));
    let items = vec![
        TodoItem {
            text: "open task".to_string(),
            done: false,
        },
        TodoItem {
            text: "finished task".to_string(),
            done: true,
        },
    ];

    save_todos(&path, &items).expect("todo state should save");
    let loaded = load_todos(&path).expect("saved todo state should load");
    std::fs::remove_file(path).expect("temporary save file should be removed");

    assert_eq!(loaded.len(), 2);
    assert!(!loaded[0].done);
    assert_eq!(loaded[0].text, "open task");
    assert!(loaded[1].done);
    assert_eq!(loaded[1].text, "finished task");
}
