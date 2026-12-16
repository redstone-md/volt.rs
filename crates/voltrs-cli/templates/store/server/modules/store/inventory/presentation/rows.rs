use std::collections::HashMap;

use voltrs::prelude::*;

use crate::modules::store::catalog::application::CatalogService;
use crate::modules::store::catalog::domain::VariantRef;

/// Variant details by id, for tables that list stock or movements.
pub async fn variant_names(ctx: &Ctx, ids: Vec<String>) -> Result<HashMap<String, VariantRef>> {
    let mut ids = ids;
    ids.sort();
    ids.dedup();
    let variants = ctx.state::<CatalogService>().repo().variants(&ids).await?;
    Ok(variants.into_iter().map(|v| (v.variant.id.clone(), v)).collect())
}

/// A stock or ledger row with the names an admin reads.
#[model]
pub struct Labelled<T> {
    pub row: T,
    pub sku: String,
    pub title: String,
    pub product_id: String,
}

impl<T> Labelled<T> {
    pub fn new(row: T, variant_id: &str, names: &HashMap<String, VariantRef>) -> Self {
        let found = names.get(variant_id);
        Labelled {
            row,
            sku: found.map(|v| v.variant.sku.clone()).unwrap_or_else(|| "(deleted)".into()),
            title: found
                .map(|v| {
                    if v.variant.title.is_empty() {
                        v.product_title.clone()
                    } else {
                        format!("{} · {}", v.product_title, v.variant.title)
                    }
                })
                .unwrap_or_default(),
            product_id: found.map(|v| v.product_id.clone()).unwrap_or_default(),
        }
    }
}
