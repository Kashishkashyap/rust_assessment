use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct PaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    pub status: String,
    pub source: String,
    pub response_time_ms: u128,
    pub pagination: PaginationInfo,
    pub data: Vec<T>,
}

#[derive(Serialize)]
pub struct PaginationInfo {
    pub current_page: i64,
    pub per_page: i64,
    pub total_items: i64,
    pub total_pages: i64,
    pub has_next: bool,
    pub has_prev: bool,
}

pub struct Pagination {
    pub page: i64,
    pub limit: i64,
    pub offset: i64,
}

impl Pagination {
    pub fn new(query: PaginationQuery) -> Self {
        let page = query.page.unwrap_or(1).max(1);
        let limit = query.limit.unwrap_or(10).clamp(1, 100); // Max 100 items per page
        let offset = (page - 1) * limit;

        Self {
            page,
            limit,
            offset,
        }
    }

    pub fn create_info(&self, total_items: i64) -> PaginationInfo {
        let total_pages = (total_items + self.limit - 1) / self.limit; // Ceiling division
        
        PaginationInfo {
            current_page: self.page,
            per_page: self.limit,
            total_items,
            total_pages,
            has_next: self.page < total_pages,
            has_prev: self.page > 1,
        }
    }

    pub fn create_cache_key(&self) -> String {
        format!("articles:page:{}:limit:{}", self.page, self.limit)
    }
}

impl<T> PaginatedResponse<T> {
    pub fn new(
        data: Vec<T>,
        pagination_info: PaginationInfo,
        source: &str,
        response_time_ms: u128,
    ) -> Self {
        Self {
            status: "success".to_string(),
            source: source.to_string(),
            response_time_ms,
            pagination: pagination_info,
            data,
        }
    }
}