use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::{Document, doc};
use mongodb::{Collection, Database};
use voltrs::Result;
use voltrs::serde::{Deserialize, Serialize};

use crate::modules::store::catalog::domain::{
    CatalogRepository, Category, Product, ProductCard, ProductQuery, ProductSort, ProductStatus, VariantRef,
};
use crate::modules::store::shared::{Page, contains, ensure_index, mongo_error};

/// A product document: the domain product with `_id` and the denormalized lowest price used to sort and filter.
#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct ProductDoc {
    #[serde(rename = "_id")]
    id: String,
    price_min: i64,
    #[serde(flatten)]
    product: Product,
}

#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct CategoryDoc {
    #[serde(rename = "_id")]
    id: String,
    #[serde(flatten)]
    category: Category,
}

/// The catalog in MongoDB. Variants are embedded in their product document.
pub struct MongoCatalogRepository {
    categories: Collection<CategoryDoc>,
    products: Collection<ProductDoc>,
}

impl MongoCatalogRepository {
    pub fn new(db: &Database) -> Self {
        Self { categories: db.collection("store_categories"), products: db.collection("store_products") }
    }

    pub async fn ensure_indexes(&self) -> Result<()> {
        ensure_index(&self.categories, doc! { "slug": 1 }, true).await?;
        ensure_index(&self.products, doc! { "slug": 1 }, true).await?;
        ensure_index(&self.products, doc! { "variants.sku": 1 }, true).await?;
        ensure_index(&self.products, doc! { "variants.id": 1 }, false).await?;
        ensure_index(&self.products, doc! { "externalId": 1 }, false).await?;
        ensure_index(&self.products, doc! { "status": 1, "createdAt": -1 }, false).await
    }

    async fn one(&self, filter: Document) -> Result<Option<Product>> {
        Ok(self.products.find_one(filter).await.map_err(mongo_error)?.map(|d| d.product))
    }

    fn filter(query: &ProductQuery) -> Document {
        let mut filter = Document::new();
        if let Some(status) = query.status {
            filter.insert("status", status.as_str());
        }
        if !query.category_ids.is_empty() {
            filter.insert("categoryId", doc! { "$in": &query.category_ids });
        }
        if !query.brands.is_empty() {
            filter.insert("brand", doc! { "$in": &query.brands });
        }
        let mut price = Document::new();
        if let Some(min) = query.min_price {
            price.insert("$gte", min);
        }
        if let Some(max) = query.max_price {
            price.insert("$lte", max);
        }
        if !price.is_empty() {
            filter.insert("price_min", price);
        }
        if let Some(ids) = &query.ids {
            filter.insert("_id", doc! { "$in": ids });
        }
        if let Some(text) = &query.text {
            let pattern = contains(text);
            filter.insert(
                "$or",
                vec![doc! { "title": &pattern }, doc! { "brand": &pattern }, doc! { "variants.sku": &pattern }],
            );
        }
        filter
    }

    fn variant_refs(product: Product, wanted: impl Fn(&str) -> bool) -> Vec<VariantRef> {
        let image = product.images.first().cloned();
        product
            .variants
            .iter()
            .filter(|v| wanted(&v.id))
            .map(|v| VariantRef {
                variant: v.clone(),
                product_id: product.id.clone(),
                product_slug: product.slug.clone(),
                product_title: product.title.clone(),
                image: image.clone(),
                status: product.status,
            })
            .collect()
    }
}

#[async_trait]
impl CatalogRepository for MongoCatalogRepository {
    async fn categories(&self) -> Result<Vec<Category>> {
        let cursor = self.categories.find(doc! {}).await.map_err(mongo_error)?;
        let docs: Vec<CategoryDoc> = cursor.try_collect().await.map_err(mongo_error)?;
        Ok(docs.into_iter().map(|d| d.category).collect())
    }

    async fn save_category(&self, category: &Category) -> Result<()> {
        let document = CategoryDoc { id: category.id.clone(), category: category.clone() };
        self.categories.replace_one(doc! { "_id": &category.id }, document).upsert(true).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn delete_category(&self, id: &str) -> Result<()> {
        let Some(found) = self.categories.find_one(doc! { "_id": id }).await.map_err(mongo_error)? else {
            return Ok(());
        };
        let parent = found.category.parent_id;
        self.categories
            .update_many(doc! { "parentId": id }, doc! { "$set": { "parentId": parent } })
            .await
            .map_err(mongo_error)?;
        self.products
            .update_many(doc! { "categoryId": id }, doc! { "$set": { "categoryId": null } })
            .await
            .map_err(mongo_error)?;
        self.categories.delete_one(doc! { "_id": id }).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn product(&self, id: &str) -> Result<Option<Product>> {
        self.one(doc! { "_id": id }).await
    }

    async fn product_by_slug(&self, slug: &str) -> Result<Option<Product>> {
        self.one(doc! { "slug": slug }).await
    }

    async fn product_by_external_id(&self, external_id: &str) -> Result<Option<Product>> {
        self.one(doc! { "externalId": external_id }).await
    }

    async fn search(&self, query: &ProductQuery) -> Result<Page<ProductCard>> {
        let filter = Self::filter(query);
        let sort = match query.sort {
            ProductSort::Newest => doc! { "createdAt": -1, "_id": -1 },
            ProductSort::PriceAsc => doc! { "price_min": 1 },
            ProductSort::PriceDesc => doc! { "price_min": -1 },
            ProductSort::Title => doc! { "title": 1 },
        };
        let total = self.products.count_documents(filter.clone()).await.map_err(mongo_error)?;
        let cursor = self
            .products
            .find(filter)
            .sort(sort)
            .skip(query.page.offset())
            .limit(query.page.per_page as i64)
            .await
            .map_err(mongo_error)?;
        let docs: Vec<ProductDoc> = cursor.try_collect().await.map_err(mongo_error)?;
        Ok(Page::new(docs.into_iter().map(|d| d.product.card()).collect(), query.page, total))
    }

    async fn brands(&self) -> Result<Vec<String>> {
        let filter = doc! { "status": ProductStatus::Active.as_str(), "brand": { "$ne": "" } };
        let values = self.products.distinct("brand", filter).await.map_err(mongo_error)?;
        let mut brands: Vec<String> = values.into_iter().filter_map(|v| v.as_str().map(str::to_owned)).collect();
        brands.sort();
        Ok(brands)
    }

    async fn save_product(&self, product: &Product) -> Result<()> {
        let document =
            ProductDoc { id: product.id.clone(), price_min: product.min_price().minor, product: product.clone() };
        self.products.replace_one(doc! { "_id": &product.id }, document).upsert(true).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn delete_product(&self, id: &str) -> Result<()> {
        self.products.delete_one(doc! { "_id": id }).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn variants(&self, ids: &[String]) -> Result<Vec<VariantRef>> {
        let cursor = self.products.find(doc! { "variants.id": { "$in": ids } }).await.map_err(mongo_error)?;
        let docs: Vec<ProductDoc> = cursor.try_collect().await.map_err(mongo_error)?;
        Ok(docs.into_iter().flat_map(|d| Self::variant_refs(d.product, |id| ids.iter().any(|w| w == id))).collect())
    }

    async fn variant_by_sku(&self, sku: &str) -> Result<Option<VariantRef>> {
        let found = self.one(doc! { "variants.sku": sku }).await?;
        Ok(found.and_then(|product| {
            let id = product.variants.iter().find(|v| v.sku == sku).map(|v| v.id.clone())?;
            Self::variant_refs(product, |v| v == id).into_iter().next()
        }))
    }

    async fn set_price(&self, variant_id: &str, price: i64, compare_at_price: Option<i64>) -> Result<()> {
        let Some(mut product) = self.one(doc! { "variants.id": variant_id }).await? else { return Ok(()) };
        for variant in product.variants.iter_mut().filter(|v| v.id == variant_id) {
            variant.price = crate::modules::store::shared::Money::new(price);
            variant.compare_at_price = compare_at_price.map(crate::modules::store::shared::Money::new);
        }
        self.save_product(&product).await
    }
}
