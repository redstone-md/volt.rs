use voltrs::prelude::*;

use crate::auth::presentation::guards::{admin, signed_in};
use crate::modules::store::catalog::application::{CatalogService, CategoryInput, ProductInput, VariantInput};
use crate::modules::store::catalog::domain::{Attribute, Category, CategoryTree, Product, ProductCard, ProductStatus};
use crate::modules::store::inventory::InventoryService;
use crate::modules::store::inventory::Warehouse;
use crate::modules::store::inventory::domain::StockLevel;
use crate::modules::store::shared::WithViewer;
use crate::modules::store::shared::{Page, StoreSettings};

#[model]
struct ProductsQuery {
    q: Option<String>,
    status: Option<String>,
    page: Option<u64>,
}

#[model]
struct AdminProducts {
    products: Page<ProductCard>,
    currency: String,
}

#[model]
struct AdminProduct {
    /// `None` on `/admin/products/new`.
    product: Option<Product>,
    categories: Vec<Category>,
    warehouses: Vec<Warehouse>,
    stock: Vec<StockLevel>,
    currency: String,
}

#[model]
struct VariantForm {
    id: Option<String>,
    sku: String,
    title: String,
    /// Minor units.
    price: i64,
    compare_at_price: Option<i64>,
}

#[model]
struct ProductForm {
    id: Option<String>,
    title: String,
    slug: Option<String>,
    description: String,
    brand: String,
    category_id: Option<String>,
    status: String,
    images: Vec<String>,
    attributes: Vec<Attribute>,
    variants: Vec<VariantForm>,
}

#[model]
struct Saved {
    id: String,
}

#[model]
struct ById {
    id: String,
}

#[model]
struct CategoryForm {
    id: Option<String>,
    parent_id: Option<String>,
    name: String,
    slug: Option<String>,
    description: Option<String>,
    image: Option<String>,
    position: Option<i32>,
}

#[model]
struct AdminCategories {
    tree: Vec<CategoryTree>,
    categories: Vec<Category>,
}

#[loader("/admin/products", guard = signed_in, guard = admin)]
async fn admin_products(ctx: Ctx) -> Result<WithViewer<AdminProducts>> {
    let data = admin_products_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_products_data(ctx: &Ctx) -> Result<AdminProducts> {
    let query: ProductsQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    let status = query.status.as_deref().filter(|s| !s.is_empty()).map(ProductStatus::parse);
    let products = ctx.state::<CatalogService>().admin_search(query.q, status, query.page).await?;
    Ok(AdminProducts { products, currency: ctx.state::<StoreSettings>().currency.clone() })
}

#[loader("/admin/products/[id]", guard = signed_in, guard = admin)]
async fn admin_product(ctx: Ctx) -> Result<WithViewer<AdminProduct>> {
    let data = admin_product_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_product_data(ctx: &Ctx) -> Result<AdminProduct> {
    let id = ctx.param("id").unwrap_or_default();
    let catalog = ctx.state::<CatalogService>();
    let product = if id == "new" { None } else { Some(catalog.repo().product(id).await?.ok_or_else(not_found)?) };
    let inventory = ctx.state::<InventoryService>();
    let ids: Vec<String> = product.iter().flat_map(|p| p.variants.iter().map(|v| v.id.clone())).collect();
    Ok(AdminProduct {
        stock: if ids.is_empty() { Vec::new() } else { inventory.repo().levels(&ids).await? },
        categories: catalog.repo().categories().await?,
        warehouses: inventory.warehouses().await?,
        currency: ctx.state::<StoreSettings>().currency.clone(),
        product,
    })
}

#[action(guard = signed_in, guard = admin)]
async fn save_product(ctx: Ctx, input: ProductForm) -> Result<Saved> {
    let product = ctx
        .state::<CatalogService>()
        .save_product(ProductInput {
            id: input.id.filter(|id| !id.is_empty()),
            category_id: input.category_id,
            slug: input.slug,
            title: input.title,
            description: input.description,
            brand: input.brand,
            images: input.images.into_iter().map(|i| i.trim().to_owned()).filter(|i| !i.is_empty()).collect(),
            attributes: input.attributes.into_iter().filter(|a| !a.name.trim().is_empty()).collect(),
            status: ProductStatus::parse(&input.status),
            variants: input
                .variants
                .into_iter()
                .map(|v| VariantInput {
                    id: v.id,
                    sku: v.sku,
                    title: v.title,
                    price: v.price,
                    compare_at_price: v.compare_at_price,
                    external_id: None,
                })
                .collect(),
            external_id: None,
        })
        .await?;
    ctx.revalidate_tag("catalog");
    Ok(Saved { id: product.id })
}

#[action(guard = signed_in, guard = admin)]
async fn delete_product(ctx: Ctx, input: ById) -> Result<()> {
    ctx.state::<CatalogService>().delete_product(&input.id).await?;
    ctx.revalidate_tag("catalog");
    Err(redirect("/admin/products"))
}

#[loader("/admin/categories", guard = signed_in, guard = admin)]
async fn admin_categories(ctx: Ctx) -> Result<WithViewer<AdminCategories>> {
    let data = admin_categories_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_categories_data(ctx: &Ctx) -> Result<AdminCategories> {
    let categories = ctx.state::<CatalogService>().repo().categories().await?;
    Ok(AdminCategories { tree: CategoryTree::build(categories.clone()), categories })
}

#[action(guard = signed_in, guard = admin)]
async fn save_category(ctx: Ctx, input: CategoryForm) -> Result<Saved> {
    let category = ctx
        .state::<CatalogService>()
        .save_category(CategoryInput {
            id: input.id,
            parent_id: input.parent_id,
            slug: input.slug,
            name: input.name,
            description: input.description.unwrap_or_default(),
            image: input.image,
            position: input.position.unwrap_or(0),
            external_id: None,
        })
        .await?;
    ctx.revalidate_tag("catalog");
    Ok(Saved { id: category.id })
}

#[action(guard = signed_in, guard = admin)]
async fn delete_category(ctx: Ctx, input: ById) -> Result<()> {
    ctx.state::<CatalogService>().delete_category(&input.id).await?;
    ctx.revalidate_tag("catalog");
    Ok(())
}
