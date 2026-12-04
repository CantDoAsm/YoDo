use super::*;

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
fn item_capacity_reserves_banner_and_prompt_rows() {
    assert_eq!(item_capacity(24), 19);
    assert_eq!(item_capacity(5), 0);
}

#[test]
fn item_limit_reserves_two_terminal_rows() {
    assert_eq!(item_limit(24), 22);
    assert_eq!(item_limit(1), 0);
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
