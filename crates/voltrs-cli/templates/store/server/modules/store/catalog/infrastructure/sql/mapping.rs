//! Conversions between the catalog's SeaORM models and its domain types.

use sea_orm::ActiveValue::Set;

use super::entities::{category, product, variant};
use crate::modules::store::catalog::domain::{Category, Product, ProductCard, ProductStatus, Variant, VariantRef};
use crate::modules::store::shared::Money;

pub fn category_from(model: category::Model) -> Category {
    Category {
        id: model.id,
        parent_id: model.parent_id,
        slug: model.slug,
        name: model.name,
        description: model.description,
        image: model.image,
        position: model.position,
        external_id: model.external_id,
    }
}

pub fn category_to(category: &Category) -> category::ActiveModel {
    category::ActiveModel {
        id: Set(category.id.clone()),
        parent_id: Set(category.parent_id.clone()),
        slug: Set(category.slug.clone()),
        name: Set(category.name.clone()),
        description: Set(category.description.clone()),
        image: Set(category.image.clone()),
        position: Set(category.position),
        external_id: Set(category.external_id.clone()),
    }
}

pub fn variant_from(model: variant::Model) -> Variant {
    Variant {
        id: model.id,
        sku: model.sku,
        title: model.title,
        price: Money::new(model.price),
        compare_at_price: model.compare_at_price.map(Money::new),
        external_id: model.external_id,
    }
}

pub fn variant_to(product_id: &str, position: usize, variant: &Variant) -> variant::ActiveModel {
    variant::ActiveModel {
        id: Set(variant.id.clone()),
        product_id: Set(product_id.to_owned()),
        sku: Set(variant.sku.clone()),
        title: Set(variant.title.clone()),
        price: Set(variant.price.minor),
        compare_at_price: Set(variant.compare_at_price.map(|m| m.minor)),
        external_id: Set(variant.external_id.clone()),
        position: Set(position as i32),
    }
}

pub fn product_from(model: product::Model, mut variants: Vec<variant::Model>) -> Product {
    variants.sort_by_key(|v| v.position);
    Product {
        id: model.id,
        category_id: model.category_id,
        slug: model.slug,
        title: model.title,
        description: model.description,
        brand: model.brand,
        images: serde_json::from_str(&model.images).unwrap_or_default(),
        attributes: serde_json::from_str(&model.attributes).unwrap_or_default(),
        status: ProductStatus::parse(&model.status),
        variants: variants.into_iter().map(variant_from).collect(),
        external_id: model.external_id,
        created_at: model.created_at,
    }
}

pub fn product_to(product: &Product) -> product::ActiveModel {
    product::ActiveModel {
        id: Set(product.id.clone()),
        category_id: Set(product.category_id.clone()),
        slug: Set(product.slug.clone()),
        title: Set(product.title.clone()),
        description: Set(product.description.clone()),
        brand: Set(product.brand.clone()),
        images: Set(serde_json::to_string(&product.images).unwrap_or_else(|_| "[]".into())),
        attributes: Set(serde_json::to_string(&product.attributes).unwrap_or_else(|_| "[]".into())),
        status: Set(product.status.as_str().to_owned()),
        price_min: Set(product.min_price().minor),
        external_id: Set(product.external_id.clone()),
        created_at: Set(product.created_at),
    }
}

/// A card straight from the product row: `price_min` is the "from" price; the compare-at price needs variants.
pub fn card_from(model: product::Model) -> ProductCard {
    let images: Vec<String> = serde_json::from_str(&model.images).unwrap_or_default();
    ProductCard {
        id: model.id,
        slug: model.slug,
        title: model.title,
        brand: model.brand,
        image: images.into_iter().next(),
        price: Money::new(model.price_min),
        compare_at_price: None,
        status: ProductStatus::parse(&model.status),
    }
}

pub fn variant_ref(variant: variant::Model, product: &product::Model) -> VariantRef {
    let images: Vec<String> = serde_json::from_str(&product.images).unwrap_or_default();
    VariantRef {
        variant: variant_from(variant),
        product_id: product.id.clone(),
        product_slug: product.slug.clone(),
        product_title: product.title.clone(),
        image: images.into_iter().next(),
        status: ProductStatus::parse(&product.status),
    }
}
