use serde::{Deserialize, Serialize};

const SIZE_PAGE: i64 = 20;

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page: i64,
    pub per_page: i64,
}

impl PaginationParams {
    pub fn new(page: i64) -> Self {
        return PaginationParams {
            page,
            per_page: SIZE_PAGE,
        };
    }

    pub fn details(&self) -> (i64, i64) {
        (self.page, self.per_page)
    }

    pub fn calculate_offset(&self) -> i64 {
        (self.page - if self.page > 0 { 1 } else { 0 }) * self.per_page
    }

    pub fn calculate_total_pages(&self, items_length: i64) -> i64 {
        (items_length + self.page - 1) / self.per_page
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total_items: i64,
    pub total_pages: i64,
}
