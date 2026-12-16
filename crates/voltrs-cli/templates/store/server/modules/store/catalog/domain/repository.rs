use async_trait::async_trait;
use voltrs::Result;

use super::{Category, Product, ProductCard, ProductQuery, VariantRef};
use crate::modules::store::shared::Page;

/// Storage of categories and products. Implemented for SQL databases and MongoDB.
#[async_trait]
pub trait CatalogRepository: Send + Sync {
    async fn categories(&self) -> Result<Vec<Category>>;
    async fn save_category(&self, category: &Category) -> Result<()>;
    /// Deletes a category; its children move to its parent and its products lose their category.
    async fn delete_category(&self, id: &str) -> Result<()>;

    async fn product(&self, id: &str) -> Result<Option<Product>>;
    async fn product_by_slug(&self, slug: &str) -> Result<Option<Product>>;
    async fn product_by_external_id(&self, external_id: &str) -> Result<Option<Product>>;
    async fn search(&self, query: &ProductQuery) -> Result<Page<ProductCard>>;
    /// Distinct brands of active products, for the filter list.
    async fn brands(&self) -> Result<Vec<String>>;
    /// Saves the product and replaces its variants.
    async fn save_product(&self, product: &Product) -> Result<()>;
    async fn delete_product(&self, id: &str) -> Result<()>;

    /// Variants by id, with the product fields carts and orders copy. Unknown ids are left out.
    async fn variants(&self, ids: &[String]) -> Result<Vec<VariantRef>>;
    async fn variant_by_sku(&self, sku: &str) -> Result<Option<VariantRef>>;
    /// Sets the price of a variant, for price imports.
    async fn set_price(&self, variant_id: &str, price: i64, compare_at_price: Option<i64>) -> Result<()>;
}
