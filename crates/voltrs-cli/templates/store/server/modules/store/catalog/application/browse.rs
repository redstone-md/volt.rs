use voltrs::prelude::*;

use super::CatalogService;
use crate::modules::store::catalog::domain::{
    Category, CategoryTree, Product, ProductCard, ProductQuery, ProductSort, ProductStatus,
};
use crate::modules::store::shared::{Page, PageQuery};

/// Filters of a storefront listing, read from the query string.
#[derive(Clone, Debug, Default)]
pub struct ListingFilter {
    pub category: Option<String>,
    pub text: Option<String>,
    pub brands: Vec<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub sort: Option<String>,
    pub page: Option<u64>,
    /// Products with stock, when the "in stock" filter is on; resolved by the inventory domain.
    pub in_stock: Option<Vec<String>>,
}

/// A page of the catalog with everything the filter sidebar needs.
#[model]
pub struct Listing {
    pub category: Option<Category>,
    pub breadcrumbs: Vec<Category>,
    pub tree: Vec<CategoryTree>,
    pub brands: Vec<String>,
    pub products: Page<ProductCard>,
}

impl CatalogService {
    pub async fn tree(&self) -> Result<Vec<CategoryTree>> {
        Ok(CategoryTree::build(self.repo.categories().await?))
    }

    pub async fn listing(&self, filter: ListingFilter, per_page: u64) -> Result<Listing> {
        let tree = self.tree().await?;
        let node = match &filter.category {
            Some(slug) => Some(CategoryTree::find(&tree, slug).ok_or_else(not_found)?),
            None => None,
        };
        let mut query = ProductQuery::storefront(PageQuery::new(filter.page, per_page));
        query.text = filter.text.filter(|t| !t.trim().is_empty());
        query.category_ids = node.map(CategoryTree::subtree_ids).unwrap_or_default();
        query.brands = filter.brands;
        query.min_price = filter.min_price;
        query.max_price = filter.max_price;
        query.ids = filter.in_stock;
        query.sort = ProductSort::parse(filter.sort.as_deref());
        let category = node.map(|n| n.category.clone());
        let breadcrumbs = category.as_ref().map(|c| CategoryTree::path(&tree, &c.id)).unwrap_or_default();
        Ok(Listing {
            products: self.repo.search(&query).await?,
            brands: self.repo.brands().await?,
            category,
            breadcrumbs,
            tree,
        })
    }

    /// Newest active products, for the home page.
    pub async fn newest(&self, count: u64) -> Result<Vec<ProductCard>> {
        Ok(self.repo.search(&ProductQuery::storefront(PageQuery::new(None, count))).await?.items)
    }

    /// An active product by slug with its breadcrumbs; drafts and archived products are not found.
    pub async fn product_page(&self, slug: &str) -> Result<(Product, Vec<Category>)> {
        let product = self.repo.product_by_slug(slug).await?.filter(|p| p.status == ProductStatus::Active);
        let product = product.ok_or_else(not_found)?;
        let breadcrumbs = match &product.category_id {
            Some(id) => CategoryTree::path(&self.tree().await?, id),
            None => Vec::new(),
        };
        Ok((product, breadcrumbs))
    }

    /// Products of any status for the admin list.
    pub async fn admin_search(
        &self,
        text: Option<String>,
        status: Option<ProductStatus>,
        page: Option<u64>,
    ) -> Result<Page<ProductCard>> {
        let mut query = ProductQuery::storefront(PageQuery::new(page, 20));
        query.text = text.filter(|t| !t.trim().is_empty());
        query.status = status;
        self.repo.search(&query).await
    }
}
