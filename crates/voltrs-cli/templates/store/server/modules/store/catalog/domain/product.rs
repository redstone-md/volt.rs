use voltrs::prelude::*;

use crate::modules::store::shared::Money;

/// Only active products are visible in the storefront.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    #[default]
    Draft,
    Active,
    Archived,
}

impl ProductStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "active" => Self::Active,
            "archived" => Self::Archived,
            _ => Self::Draft,
        }
    }
}

/// A product property shown in the specification table and used by filters.
#[model]
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// A sellable version of a product (size, colour). Price and stock belong to the variant.
#[model]
#[derive(Clone, Debug)]
pub struct Variant {
    pub id: String,
    pub sku: String,
    pub title: String,
    pub price: Money,
    pub compare_at_price: Option<Money>,
    pub external_id: Option<String>,
}

#[model]
#[derive(Clone, Debug)]
pub struct Product {
    pub id: String,
    pub category_id: Option<String>,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub brand: String,
    pub images: Vec<String>,
    pub attributes: Vec<Attribute>,
    pub status: ProductStatus,
    pub variants: Vec<Variant>,
    pub external_id: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
}

impl Product {
    /// The lowest variant price, shown as "from" on cards.
    pub fn min_price(&self) -> Money {
        self.variants.iter().map(|v| v.price).min().unwrap_or_default()
    }

    #[cfg(feature = "mongodb")]
    pub fn card(&self) -> ProductCard {
        let cheapest = self.variants.iter().min_by_key(|v| v.price);
        ProductCard {
            id: self.id.clone(),
            slug: self.slug.clone(),
            title: self.title.clone(),
            brand: self.brand.clone(),
            image: self.images.first().cloned(),
            price: self.min_price(),
            compare_at_price: cheapest.and_then(|v| v.compare_at_price),
            status: self.status,
        }
    }
}

/// What a product grid needs, without descriptions and variants.
#[model]
#[derive(Clone, Debug)]
pub struct ProductCard {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub brand: String,
    pub image: Option<String>,
    pub price: Money,
    pub compare_at_price: Option<Money>,
    pub status: ProductStatus,
}

/// A variant with the product fields a cart line or an order line copies.
#[model]
#[derive(Clone, Debug)]
pub struct VariantRef {
    pub variant: Variant,
    pub product_id: String,
    pub product_slug: String,
    pub product_title: String,
    pub image: Option<String>,
    pub status: ProductStatus,
}
