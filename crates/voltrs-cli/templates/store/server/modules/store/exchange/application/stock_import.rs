use voltrs::prelude::*;

use super::ImportService;
use crate::modules::store::catalog::application::{ProductInput, VariantInput};
use crate::modules::store::exchange::domain::{ImportReport, OfferRecord, PriceRecord, StockRecord, WarehouseRecord};
use crate::modules::store::inventory::Warehouse;
use crate::modules::store::inventory::application::AdjustInput;
use crate::modules::store::inventory::domain::MovementKind;

impl ImportService {
    pub async fn warehouses(&self, records: Vec<WarehouseRecord>) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        let existing = self.inventory.warehouses().await?;
        for (index, record) in records.into_iter().enumerate() {
            let found = existing.iter().find(|w| w.external_id.as_deref() == Some(record.external_id.as_str()));
            let warehouse = Warehouse {
                id: found.map(|w| w.id.clone()).unwrap_or_default(),
                code: record.code,
                name: record.name,
                address: record.address.unwrap_or_else(|| found.map(|w| w.address.clone()).unwrap_or_default()),
                priority: record.priority.or(found.map(|w| w.priority)).unwrap_or(10),
                active: found.map(|w| w.active).unwrap_or(true),
                external_id: Some(record.external_id),
            };
            match self.inventory.save_warehouse(warehouse).await {
                Ok(_) => report.count(found.is_none()),
                Err(error) => report.fail(index, error),
            }
        }
        Ok(report)
    }

    /// Sets absolute stock levels. Each change is written to the ledger as an `import` movement.
    pub async fn stock(&self, records: Vec<StockRecord>) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        let warehouses = self.inventory.warehouses().await?;
        for (index, record) in records.into_iter().enumerate() {
            let warehouse = warehouses.iter().find(|w| {
                w.code.eq_ignore_ascii_case(&record.warehouse)
                    || w.external_id.as_deref() == Some(record.warehouse.as_str())
            });
            let Some(warehouse) = warehouse else {
                report.fail(index, format!("unknown warehouse {}", record.warehouse));
                continue;
            };
            let Some(variant) = self.catalog.repo().variant_by_sku(&record.sku).await? else {
                report.fail(index, format!("unknown sku {}", record.sku));
                continue;
            };
            let result = self.set_level(&variant.variant.id, &variant.product_id, &warehouse.id, record.on_hand).await;
            match result {
                Ok(()) => report.updated += 1,
                Err(error) => report.fail(index, error),
            }
        }
        Ok(report)
    }

    pub async fn prices(&self, records: Vec<PriceRecord>) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        for (index, record) in records.into_iter().enumerate() {
            if record.price < 0 {
                report.fail(index, "price must be zero or more");
                continue;
            }
            match self.catalog.repo().variant_by_sku(&record.sku).await? {
                Some(found) => {
                    let compare_at = record.compare_at_price.filter(|p| *p > record.price);
                    self.catalog.repo().set_price(&found.variant.id, record.price, compare_at).await?;
                    report.updated += 1;
                }
                None => report.fail(index, format!("unknown sku {}", record.sku)),
            }
        }
        Ok(report)
    }

    /// CommerceML offers: adds missing characteristics as variants, then sets their price and stock.
    pub async fn offers(&self, records: Vec<OfferRecord>) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        let warehouses = self.inventory.warehouses().await?;
        for (index, offer) in records.into_iter().enumerate() {
            let Some(mut product) = self.catalog.repo().product_by_external_id(&offer.product_external_id).await?
            else {
                report.skipped += 1;
                continue;
            };
            // A variant matches by its 1C id, or by SKU when it was created elsewhere (seed, JSON API, admin).
            let sku = offer.sku.clone().unwrap_or_else(|| offer.variant_external_id.clone());
            let matches = |external_id: Option<&str>, variant_sku: &str| {
                external_id == Some(offer.variant_external_id.as_str()) || variant_sku == sku
            };
            let known = product.variants.iter().any(|v| matches(v.external_id.as_deref(), &v.sku));
            if !known || offer.price.is_some() {
                let mut variants: Vec<VariantInput> = product
                    .variants
                    .drain(..)
                    .map(|v| VariantInput {
                        id: Some(v.id),
                        sku: v.sku,
                        title: v.title,
                        price: v.price.minor,
                        compare_at_price: v.compare_at_price.map(|m| m.minor),
                        external_id: v.external_id,
                    })
                    .collect();
                match variants.iter_mut().find(|v| matches(v.external_id.as_deref(), &v.sku)) {
                    Some(variant) => {
                        variant.price = offer.price.unwrap_or(variant.price);
                        variant.external_id = Some(offer.variant_external_id.clone());
                    }
                    None => variants.push(VariantInput {
                        id: None,
                        sku: sku.clone(),
                        title: offer.title.clone(),
                        price: offer.price.unwrap_or(0),
                        compare_at_price: None,
                        external_id: Some(offer.variant_external_id.clone()),
                    }),
                }
                let input = ProductInput {
                    id: Some(product.id.clone()),
                    category_id: product.category_id.clone(),
                    slug: Some(product.slug.clone()),
                    title: product.title.clone(),
                    description: product.description.clone(),
                    brand: product.brand.clone(),
                    images: product.images.clone(),
                    attributes: product.attributes.clone(),
                    status: product.status,
                    variants,
                    external_id: product.external_id.clone(),
                };
                match self.catalog.save_product(input).await {
                    Ok(saved) => product = saved,
                    Err(error) => {
                        report.fail(index, error);
                        continue;
                    }
                }
            }
            let variant = product.variants.iter().find(|v| matches(v.external_id.as_deref(), &v.sku));
            let Some(variant) = variant else { continue };
            for (warehouse_ext, quantity) in &offer.stock {
                if let Some(warehouse) =
                    warehouses.iter().find(|w| w.external_id.as_deref() == Some(warehouse_ext.as_str()))
                {
                    self.set_level(&variant.id, &product.id, &warehouse.id, *quantity).await?;
                }
            }
            report.updated += 1;
        }
        Ok(report)
    }

    async fn set_level(&self, variant_id: &str, product_id: &str, warehouse_id: &str, on_hand: i64) -> Result<()> {
        self.inventory
            .adjust(AdjustInput {
                variant_id: variant_id.to_owned(),
                product_id: product_id.to_owned(),
                warehouse_id: warehouse_id.to_owned(),
                kind: MovementKind::Import,
                quantity: on_hand.max(0),
                note: "exchange".into(),
            })
            .await
    }
}
