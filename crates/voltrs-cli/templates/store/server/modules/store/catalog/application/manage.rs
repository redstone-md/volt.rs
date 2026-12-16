use voltrs::prelude::*;

use super::CatalogService;
use crate::modules::store::catalog::domain::{Attribute, Category, Product, ProductStatus, Variant};
use crate::modules::store::shared::{Money, new_id, now, slugify};

/// A product as the admin form or the exchange API sends it. `id` is empty for a new product.
#[derive(Clone, Debug, Default)]
pub struct ProductInput {
    pub id: Option<String>,
    pub category_id: Option<String>,
    pub slug: Option<String>,
    pub title: String,
    pub description: String,
    pub brand: String,
    pub images: Vec<String>,
    pub attributes: Vec<Attribute>,
    pub status: ProductStatus,
    pub variants: Vec<VariantInput>,
    pub external_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct VariantInput {
    pub id: Option<String>,
    pub sku: String,
    pub title: String,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub external_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct CategoryInput {
    pub id: Option<String>,
    pub parent_id: Option<String>,
    pub slug: Option<String>,
    pub name: String,
    pub description: String,
    pub image: Option<String>,
    pub position: i32,
    pub external_id: Option<String>,
}

impl CatalogService {
    /// Validates and saves a product. SKUs must be unique across the catalog.
    pub async fn save_product(&self, input: ProductInput) -> Result<Product> {
        let mut errors = Vec::new();
        let title = input.title.trim().to_owned();
        if title.is_empty() || title.chars().count() > 200 {
            errors.push(("title", "Enter a title of up to 200 characters"));
        }
        if input.variants.is_empty() {
            errors.push(("variants", "Add at least one variant"));
        }
        if input.variants.iter().any(|v| v.sku.trim().is_empty() || v.price < 0) {
            errors.push(("variants", "Every variant needs a SKU and a price of zero or more"));
        }
        if !errors.is_empty() {
            return Err(Error::validation(errors));
        }
        let existing = match &input.id {
            Some(id) => Some(self.repo.product(id).await?.ok_or_else(not_found)?),
            None => None,
        };
        for variant in &input.variants {
            if let Some(other) = self.repo.variant_by_sku(variant.sku.trim()).await?
                && Some(&other.product_id) != existing.as_ref().map(|p| &p.id)
            {
                return Err(Error::validation([(
                    "variants",
                    format!("SKU {} is used by another product", variant.sku),
                )]));
            }
        }
        let slug = input.slug.filter(|s| !s.trim().is_empty()).map(|s| slugify(&s)).unwrap_or_else(|| slugify(&title));
        if let Some(other) = self.repo.product_by_slug(&slug).await?
            && Some(&other.id) != existing.as_ref().map(|p| &p.id)
        {
            return Err(Error::validation([("slug", "Another product uses this slug")]));
        }
        let product = Product {
            id: existing.as_ref().map(|p| p.id.clone()).unwrap_or_else(new_id),
            created_at: existing.as_ref().map(|p| p.created_at).unwrap_or_else(now),
            category_id: input.category_id.filter(|c| !c.is_empty()),
            slug,
            title,
            description: input.description,
            brand: input.brand.trim().to_owned(),
            images: input.images,
            attributes: input.attributes,
            status: input.status,
            variants: input.variants.into_iter().map(Self::variant).collect(),
            external_id: input.external_id.or_else(|| existing.and_then(|p| p.external_id)),
        };
        self.repo.save_product(&product).await?;
        Ok(product)
    }

    fn variant(input: VariantInput) -> Variant {
        Variant {
            id: input.id.filter(|id| !id.is_empty()).unwrap_or_else(new_id),
            sku: input.sku.trim().to_owned(),
            title: input.title.trim().to_owned(),
            price: Money::new(input.price),
            compare_at_price: input.compare_at_price.filter(|p| *p > input.price).map(Money::new),
            external_id: input.external_id,
        }
    }

    pub async fn save_category(&self, input: CategoryInput) -> Result<Category> {
        let name = input.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > 120 {
            return Err(Error::validation([("name", "Enter a name of up to 120 characters")]));
        }
        let id = input.id.filter(|id| !id.is_empty()).unwrap_or_else(new_id);
        let parent_id = input.parent_id.filter(|p| !p.is_empty());
        if parent_id.as_deref() == Some(id.as_str()) {
            return Err(Error::validation([("parentId", "A category cannot be its own parent")]));
        }
        let slug = input.slug.filter(|s| !s.trim().is_empty()).map(|s| slugify(&s)).unwrap_or_else(|| slugify(&name));
        let categories = self.repo.categories().await?;
        if categories.iter().any(|c| c.slug == slug && c.id != id) {
            return Err(Error::validation([("slug", "Another category uses this slug")]));
        }
        let category = Category {
            id: id.clone(),
            parent_id,
            slug,
            name,
            description: input.description,
            image: input.image.filter(|i| !i.is_empty()),
            position: input.position,
            // Admin edits send no external id; keep the one an import set.
            external_id: input
                .external_id
                .or_else(|| categories.iter().find(|c| c.id == id).and_then(|c| c.external_id.clone())),
        };
        self.repo.save_category(&category).await?;
        Ok(category)
    }

    pub async fn delete_category(&self, id: &str) -> Result<()> {
        self.repo.delete_category(id).await
    }

    pub async fn delete_product(&self, id: &str) -> Result<()> {
        self.repo.delete_product(id).await
    }
}
