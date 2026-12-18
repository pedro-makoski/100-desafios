use serde::Serialize;

const PAGE_SIZE_STANDART: i64 = 20;

pub struct PaginationProps {
    pub page: i64,
    pub page_size: i64,
}

#[derive(Serialize)]
pub struct Pagination<T> {
    pub data: Vec<T>,
    pub total_elements: i64,
    pub total_pages: i64,
    pub page: i64,
    pub size_page: i64,
}

impl PaginationProps {
    pub fn new(page: Option<i64>) -> Self {
        PaginationProps {
            page: page.unwrap_or(0),
            page_size: PAGE_SIZE_STANDART,
        }
    }

    pub fn calculate_offset(&self) -> i64 {
        (self.page - 1) * self.page_size
    }

    pub fn get_total_pages(&self, total_elements: i64) -> i64 {
        (total_elements + self.page_size - 1) / self.page_size
    }
}

impl<T> Pagination<T> {
    pub fn map<K>(self, transfer: impl Fn(T) -> K) -> Pagination<K> {
        Pagination::<K> {
            data: self.data.into_iter().map(|v| transfer(v)).collect(),
            page: self.page,
            size_page: self.size_page,
            total_elements: self.total_elements,
            total_pages: self.total_pages,
        }
    }
}
