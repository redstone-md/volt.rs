use voltrs::prelude::*;

use crate::modules::store::shared::PageQuery;

#[model]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProductSort {
    #[default]
    Newest,
    PriceAsc,
    PriceDesc,
    Title,
}

impl ProductSort {
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("price_asc") => Self::PriceAsc,
            Some("price_desc") => Self::PriceDesc,
            Some("title") => Self::Title,
            _ => Self::Newest,
        }
    }
}

/// Filters of a product listing. Empty fields do not filter.
#[derive(Clone, Debug)]
pub struct ProductQuery {
    /// Matches title, brand or SKU, case-insensitively.
    pub text: Option<String>,
    /// A category and its descendants.
    pub category_ids: Vec<String>,
    pub brands: Vec<String>,
    /// Inclusive bounds of the lowest variant price, in minor units.
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    /// `None` lists every status (admin); the storefront passes `Active`.
    pub status: Option<super::ProductStatus>,
    /// Restricts to these product ids, e.g. products with stock.
    pub ids: Option<Vec<String>>,
    pub sort: ProductSort,
    pub page: PageQuery,
}

impl ProductQuery {
    pub fn storefront(page: PageQuery) -> Self {
        Self {
            text: None,
            category_ids: Vec::new(),
            brands: Vec::new(),
            min_price: None,
            max_price: None,
            status: Some(super::ProductStatus::Active),
            ids: None,
            sort: ProductSort::Newest,
            page,
        }
    }
}
