use voltrs::prelude::*;

/// A place that holds stock. Orders are served from active warehouses, lowest `priority` first.
#[model]
#[derive(Clone, Debug)]
pub struct Warehouse {
    pub id: String,
    pub code: String,
    pub name: String,
    pub address: String,
    pub priority: i32,
    pub active: bool,
    pub external_id: Option<String>,
}

/// Stock of one variant in one warehouse. `reserved` units belong to unpaid or unshipped orders.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StockLevel {
    pub variant_id: String,
    /// Copied from the variant, so "in stock" filters work on products without a join.
    pub product_id: String,
    pub warehouse_id: String,
    pub on_hand: i64,
    pub reserved: i64,
}

impl StockLevel {
    pub fn available(&self) -> i64 {
        (self.on_hand - self.reserved).max(0)
    }
}
