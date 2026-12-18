use std::fmt::format;

pub fn coringate(text: &String) -> String {
    if text.is_empty() {
        "%".to_string()
    } else {
        format!("%{}%", text)
    }
}
