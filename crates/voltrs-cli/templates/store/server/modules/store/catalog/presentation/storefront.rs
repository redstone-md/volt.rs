use voltrs::prelude::*;

use crate::modules::store::catalog::application::{CatalogService, Listing, ListingFilter};
use crate::modules::store::catalog::domain::{Category, CategoryTree, Product, ProductCard, ProductQuery};
use crate::modules::store::inventory::InventoryService;
use crate::modules::store::inventory::application::VariantStock;
use crate::modules::store::shared::{PageQuery, StoreSettings};

const PER_PAGE: u64 = 12;

#[model]
struct Home {
    categories: Vec<CategoryTree>,
    newest: Vec<ProductCard>,
    currency: String,
}

#[model]
struct CatalogPage {
    listing: Listing,
    currency: String,
}

#[model]
struct ProductPage {
    product: Product,
    breadcrumbs: Vec<Category>,
    stock: Vec<VariantStock>,
    related: Vec<ProductCard>,
    currency: String,
}

/// Query string of listings: `?q=&brand=a,b&min=10&max=99&sort=price_asc&stock=1&page=2`. Prices are in major units.
/// `brand` may also repeat, as a GET form with several checked boxes sends it.
#[model]
struct ListingQuery {
    q: Option<String>,
    #[serde(default)]
    brand: Vec<String>,
    min: Option<f64>,
    max: Option<f64>,
    sort: Option<String>,
    stock: Option<String>,
    page: Option<u64>,
}

fn currency(ctx: &Ctx) -> String {
    ctx.state::<StoreSettings>().currency.clone()
}

async fn listing(ctx: &Ctx, category: Option<String>) -> Result<CatalogPage> {
    ctx.cache_tag("catalog");
    let query: ListingQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    let in_stock = match query.stock.as_deref() {
        Some("1" | "true" | "on") => Some(ctx.state::<InventoryService>().repo().products_in_stock().await?),
        _ => None,
    };
    let to_minor = |major: f64| (major * 100.0).round() as i64;
    let filter = ListingFilter {
        category,
        text: query.q,
        brands: query.brand.iter().flat_map(|b| b.split(',')).filter(|b| !b.is_empty()).map(str::to_owned).collect(),
        min_price: query.min.map(to_minor),
        max_price: query.max.map(to_minor),
        sort: query.sort,
        page: query.page,
        in_stock,
    };
    Ok(CatalogPage { listing: ctx.state::<CatalogService>().listing(filter, PER_PAGE).await?, currency: currency(ctx) })
}

#[loader("/")]
async fn home(ctx: Ctx) -> Result<Home> {
    ctx.cache_tag("catalog");
    let catalog = ctx.state::<CatalogService>();
    Ok(Home { categories: catalog.tree().await?, newest: catalog.newest(8).await?, currency: currency(&ctx) })
}

#[loader("/catalog")]
async fn catalog_index(ctx: Ctx) -> Result<CatalogPage> {
    listing(&ctx, None).await
}

#[loader("/catalog/[slug]")]
async fn catalog_category(ctx: Ctx) -> Result<CatalogPage> {
    let slug = ctx.param("slug").unwrap_or_default().to_owned();
    listing(&ctx, Some(slug)).await
}

#[loader("/search")]
async fn search(ctx: Ctx) -> Result<CatalogPage> {
    listing(&ctx, None).await
}

#[loader("/products/[slug]")]
async fn product_page(ctx: Ctx) -> Result<ProductPage> {
    ctx.cache_tag("catalog");
    let catalog = ctx.state::<CatalogService>();
    let (product, breadcrumbs) = catalog.product_page(ctx.param("slug").unwrap_or_default()).await?;
    let ids: Vec<String> = product.variants.iter().map(|v| v.id.clone()).collect();
    let mut stock_map = ctx.state::<InventoryService>().stock(&ids).await?;
    let stock = ids.iter().filter_map(|id| stock_map.remove(id)).collect();
    let mut related = Vec::new();
    if let Some(category_id) = &product.category_id {
        let mut query = ProductQuery::storefront(PageQuery::new(None, 5));
        query.category_ids = vec![category_id.clone()];
        related =
            catalog.repo().search(&query).await?.items.into_iter().filter(|p| p.id != product.id).take(4).collect();
    }
    Ok(ProductPage { product, breadcrumbs, stock, related, currency: currency(&ctx) })
}
