use voltrs::prelude::*;

/// Page number and size read from the query string; both are clamped so a request cannot ask for everything.
#[derive(Clone, Copy, Debug)]
pub struct PageQuery {
    pub page: u64,
    pub per_page: u64,
}

impl PageQuery {
    pub fn new(page: Option<u64>, per_page: u64) -> Self {
        Self { page: page.unwrap_or(1).max(1), per_page: per_page.clamp(1, 100) }
    }

    pub fn offset(&self) -> u64 {
        (self.page - 1) * self.per_page
    }
}

/// One page of results with the total count, for pagination controls.
#[model]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u64,
    pub pages: u64,
    pub total: u64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, query: PageQuery, total: u64) -> Self {
        Self { items, page: query.page, pages: total.div_ceil(query.per_page).max(1), total }
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
        Page { items: self.items.into_iter().map(f).collect(), page: self.page, pages: self.pages, total: self.total }
    }
}
