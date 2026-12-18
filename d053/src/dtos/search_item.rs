use serde::Deserialize;

#[derive(Deserialize)]
pub struct SearchItem {
    pub term: String,
    pub page: i64,
}
