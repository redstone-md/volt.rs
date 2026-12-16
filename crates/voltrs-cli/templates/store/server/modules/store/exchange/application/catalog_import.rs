use voltrs::prelude::*;

use super::ImportService;
use crate::modules::store::catalog::application::{CategoryInput, ProductInput, VariantInput};
use crate::modules::store::catalog::domain::{Product, ProductStatus};
use crate::modules::store::exchange::domain::{CategoryRecord, ImportReport, ProductRecord};

impl ImportService {
    /// Upserts categories by external id. Parents must come first in the batch or exist already.
    pub async fn categories(&self, records: Vec<CategoryRecord>) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        for (index, record) in records.into_iter().enumerate() {
            let categories = self.catalog.repo().categories().await?;
            let existing = categories.iter().find(|c| c.external_id.as_deref() == Some(record.external_id.as_str()));
            let parent_id = match &record.parent_external_id {
                Some(parent) => match categories.iter().find(|c| c.external_id.as_deref() == Some(parent.as_str())) {
                    Some(found) => Some(found.id.clone()),
                    None => {
                        report.fail(index, format!("unknown parent category {parent}"));
                        continue;
                    }
                },
                None => None,
            };
            let input = CategoryInput {
                id: existing.map(|c| c.id.clone()),
                parent_id,
                slug: record.slug.or_else(|| existing.map(|c| c.slug.clone())),
                name: record.name,
                description: existing.map(|c| c.description.clone()).unwrap_or_default(),
                image: existing.and_then(|c| c.image.clone()),
                position: existing.map(|c| c.position).unwrap_or(index as i32),
                external_id: Some(record.external_id),
            };
            match self.catalog.save_category(input).await {
                Ok(_) => report.count(existing.is_none()),
                Err(error) => report.fail(index, error),
            }
        }
        Ok(report)
    }

    /// Upserts products by external id. Variants are matched by external id, then SKU, so their stock is kept.
    pub async fn products(&self, records: Vec<ProductRecord>) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        let categories = self.catalog.repo().categories().await?;
        for (index, record) in records.into_iter().enumerate() {
            let existing = self.catalog.repo().product_by_external_id(&record.external_id).await?;
            let category_id = match &record.category_external_id {
                Some(ext) => {
                    categories.iter().find(|c| c.external_id.as_deref() == Some(ext.as_str())).map(|c| c.id.clone())
                }
                None => existing.as_ref().and_then(|p| p.category_id.clone()),
            };
            let created = existing.is_none();
            let input = Self::product_input(record, existing, category_id);
            match self.catalog.save_product(input).await {
                Ok(_) => report.count(created),
                Err(error) => report.fail(index, error),
            }
        }
        Ok(report)
    }

    fn product_input(record: ProductRecord, existing: Option<Product>, category_id: Option<String>) -> ProductInput {
        let old = existing.as_ref();
        let variants = record
            .variants
            .into_iter()
            .map(|v| {
                let same = old.and_then(|p| {
                    p.variants
                        .iter()
                        .find(|o| (v.external_id.is_some() && o.external_id == v.external_id) || o.sku == v.sku)
                });
                VariantInput {
                    id: same.map(|o| o.id.clone()),
                    sku: v.sku,
                    title: v.title.unwrap_or_default(),
                    price: v.price,
                    compare_at_price: v.compare_at_price,
                    external_id: v.external_id,
                }
            })
            .collect();
        let status = match (&record.status, old) {
            (Some(status), _) => ProductStatus::parse(status),
            (None, Some(product)) => product.status,
            (None, None) => ProductStatus::Active,
        };
        ProductInput {
            id: old.map(|p| p.id.clone()),
            category_id,
            slug: record.slug.or_else(|| old.map(|p| p.slug.clone())),
            title: record.title,
            description: record.description.or_else(|| old.map(|p| p.description.clone())).unwrap_or_default(),
            brand: record.brand.or_else(|| old.map(|p| p.brand.clone())).unwrap_or_default(),
            images: record.images.or_else(|| old.map(|p| p.images.clone())).unwrap_or_default(),
            attributes: record.attributes.or_else(|| old.map(|p| p.attributes.clone())).unwrap_or_default(),
            status,
            variants,
            external_id: Some(record.external_id),
        }
    }
}
