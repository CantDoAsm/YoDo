use regex::Regex;

pub(crate) struct TodoItem {
    pub(crate) text: String,
    pub(crate) done: bool,
}

pub(crate) fn make_render_text(done: bool, name: &str) -> String {
    let truth = if done { "X" } else { " " };
    format!("[{}] {}", truth, name)
}

pub(crate) fn item_from_str(input: &str) -> Option<TodoItem> {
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
