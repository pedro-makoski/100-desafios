use serde::Deserialize;

#[derive(Deserialize)]
pub struct SearchItem {
    pub term: Option<String>,
    pub page: Option<i64>,
}

impl SearchItem {
    pub fn get_term(&self) -> String {
        self.term.clone().unwrap_or("".to_string())
    }

    pub fn get_page(&self) -> i64 {
        self.page.clone().unwrap_or(0)
    }
}
