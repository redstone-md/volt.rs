//! What an outside system sends. Records name things by their ids in that system (`externalId`) or by SKU, so a
//! repeated import updates instead of duplicating.

use voltrs::prelude::*;

use crate::modules::store::catalog::domain::Attribute;

#[model]
#[derive(Clone, Debug)]
pub struct CategoryRecord {
    pub external_id: String,
    pub parent_external_id: Option<String>,
    pub name: String,
    pub slug: Option<String>,
}

#[model]
#[derive(Clone, Debug)]
pub struct VariantRecord {
    pub external_id: Option<String>,
    pub sku: String,
    pub title: Option<String>,
    /// Minor units.
    pub price: i64,
    pub compare_at_price: Option<i64>,
}

#[model]
#[derive(Clone, Debug)]
pub struct ProductRecord {
    pub external_id: String,
    pub category_external_id: Option<String>,
    pub title: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub images: Option<Vec<String>>,
    pub attributes: Option<Vec<Attribute>>,
    /// `draft`, `active` or `archived`; new products default to `active`.
    pub status: Option<String>,
    pub variants: Vec<VariantRecord>,
}

#[model]
#[derive(Clone, Debug)]
pub struct WarehouseRecord {
    pub external_id: String,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub priority: Option<i32>,
}

/// An absolute stock level. `warehouse` is a warehouse code or external id.
#[model]
#[derive(Clone, Debug)]
pub struct StockRecord {
    pub sku: String,
    pub warehouse: String,
    pub on_hand: i64,
}

#[model]
#[derive(Clone, Debug)]
pub struct PriceRecord {
    pub sku: String,
    pub price: i64,
    pub compare_at_price: Option<i64>,
}

/// A CommerceML offer: price and stock of a product or one of its characteristics.
#[derive(Clone, Debug)]
pub struct OfferRecord {
    pub product_external_id: String,
    pub variant_external_id: String,
    pub sku: Option<String>,
    pub title: String,
    pub price: Option<i64>,
    /// Stock per warehouse external id.
    pub stock: Vec<(String, i64)>,
}

#[model]
#[derive(Clone, Debug)]
pub struct ImportError {
    /// Position of the record in the request.
    pub index: usize,
    pub message: String,
}

/// The answer to every import call.
#[model]
#[derive(Clone, Debug, Default)]
pub struct ImportReport {
    pub created: usize,
    pub updated: usize,
    pub skipped: usize,
    pub errors: Vec<ImportError>,
}

impl ImportReport {
    pub fn fail(&mut self, index: usize, error: impl std::fmt::Display) {
        self.errors.push(ImportError { index, message: error.to_string() });
    }

    pub fn count(&mut self, created: bool) {
        if created {
            self.created += 1;
        } else {
            self.updated += 1;
        }
    }
}
