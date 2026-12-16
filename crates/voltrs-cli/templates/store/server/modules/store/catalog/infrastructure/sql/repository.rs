use async_trait::async_trait;
use sea_orm::sea_query::{Expr, ExprTrait, Func};
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, ModelTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, QueryTrait, TransactionTrait,
};
use voltrs::Result;

use super::entities::{category, product, variant};
use super::mapping::{card_from, category_from, category_to, product_from, product_to, variant_ref, variant_to};
use crate::modules::store::catalog::domain::{
    CatalogRepository, Category, Product, ProductCard, ProductQuery, ProductSort, ProductStatus, VariantRef,
};
use crate::modules::store::shared::{Page, db_error};

/// The catalog in SQLite, PostgreSQL or MySQL.
pub struct SqlCatalogRepository {
    db: DatabaseConnection,
}

impl SqlCatalogRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn with_variants(&self, model: Option<product::Model>) -> Result<Option<Product>> {
        let Some(model) = model else { return Ok(None) };
        let variants = model.find_related(variant::Entity).all(&self.db).await.map_err(db_error)?;
        Ok(Some(product_from(model, variants)))
    }

    fn condition(query: &ProductQuery) -> Condition {
        let mut condition = Condition::all();
        if let Some(status) = query.status {
            condition = condition.add(product::Column::Status.eq(status.as_str()));
        }
        if !query.category_ids.is_empty() {
            condition = condition.add(product::Column::CategoryId.is_in(query.category_ids.clone()));
        }
        if !query.brands.is_empty() {
            condition = condition.add(product::Column::Brand.is_in(query.brands.clone()));
        }
        if let Some(min) = query.min_price {
            condition = condition.add(product::Column::PriceMin.gte(min));
        }
        if let Some(max) = query.max_price {
            condition = condition.add(product::Column::PriceMin.lte(max));
        }
        if let Some(ids) = &query.ids {
            condition = condition.add(product::Column::Id.is_in(ids.clone()));
        }
        if let Some(text) = &query.text {
            let pattern = format!("%{}%", text.trim().to_lowercase());
            let lower = |column: product::Column| Expr::expr(Func::lower(Expr::col(column)));
            let by_sku = variant::Entity::find()
                .select_only()
                .column(variant::Column::ProductId)
                .filter(Expr::expr(Func::lower(Expr::col(variant::Column::Sku))).like(&pattern))
                .into_query();
            condition = condition.add(
                Condition::any()
                    .add(lower(product::Column::Title).like(&pattern))
                    .add(lower(product::Column::Brand).like(&pattern))
                    .add(product::Column::Id.in_subquery(by_sku)),
            );
        }
        condition
    }
}

#[async_trait]
impl CatalogRepository for SqlCatalogRepository {
    async fn categories(&self) -> Result<Vec<Category>> {
        let models = category::Entity::find().all(&self.db).await.map_err(db_error)?;
        Ok(models.into_iter().map(category_from).collect())
    }

    async fn save_category(&self, category: &Category) -> Result<()> {
        let exists = category::Entity::find_by_id(&category.id).one(&self.db).await.map_err(db_error)?.is_some();
        let model = category_to(category);
        if exists {
            category::Entity::update(model).exec(&self.db).await.map_err(db_error)?;
        } else {
            category::Entity::insert(model).exec(&self.db).await.map_err(db_error)?;
        }
        Ok(())
    }

    async fn delete_category(&self, id: &str) -> Result<()> {
        let Some(found) = category::Entity::find_by_id(id).one(&self.db).await.map_err(db_error)? else {
            return Ok(());
        };
        let tx = self.db.begin().await.map_err(db_error)?;
        category::Entity::update_many()
            .col_expr(category::Column::ParentId, Expr::value(found.parent_id.clone()))
            .filter(category::Column::ParentId.eq(id))
            .exec(&tx)
            .await
            .map_err(db_error)?;
        product::Entity::update_many()
            .col_expr(product::Column::CategoryId, Expr::value(Option::<String>::None))
            .filter(product::Column::CategoryId.eq(id))
            .exec(&tx)
            .await
            .map_err(db_error)?;
        category::Entity::delete_by_id(id).exec(&tx).await.map_err(db_error)?;
        tx.commit().await.map_err(db_error)
    }

    async fn product(&self, id: &str) -> Result<Option<Product>> {
        self.with_variants(product::Entity::find_by_id(id).one(&self.db).await.map_err(db_error)?).await
    }

    async fn product_by_slug(&self, slug: &str) -> Result<Option<Product>> {
        let found = product::Entity::find().filter(product::Column::Slug.eq(slug)).one(&self.db).await;
        self.with_variants(found.map_err(db_error)?).await
    }

    async fn product_by_external_id(&self, external_id: &str) -> Result<Option<Product>> {
        let found = product::Entity::find().filter(product::Column::ExternalId.eq(external_id)).one(&self.db).await;
        self.with_variants(found.map_err(db_error)?).await
    }

    async fn search(&self, query: &ProductQuery) -> Result<Page<ProductCard>> {
        let select = product::Entity::find().filter(Self::condition(query));
        let select = match query.sort {
            ProductSort::Newest => select.order_by_desc(product::Column::CreatedAt).order_by_desc(product::Column::Id),
            ProductSort::PriceAsc => select.order_by_asc(product::Column::PriceMin),
            ProductSort::PriceDesc => select.order_by_desc(product::Column::PriceMin),
            ProductSort::Title => select.order_by_asc(product::Column::Title),
        };
        let total = select.clone().count(&self.db).await.map_err(db_error)?;
        let models =
            select.offset(query.page.offset()).limit(query.page.per_page).all(&self.db).await.map_err(db_error)?;
        Ok(Page::new(models.into_iter().map(card_from).collect(), query.page, total))
    }

    async fn brands(&self) -> Result<Vec<String>> {
        let brands: Vec<String> = product::Entity::find()
            .select_only()
            .column(product::Column::Brand)
            .distinct()
            .filter(product::Column::Status.eq(ProductStatus::Active.as_str()))
            .filter(product::Column::Brand.ne(""))
            .order_by_asc(product::Column::Brand)
            .into_tuple()
            .all(&self.db)
            .await
            .map_err(db_error)?;
        Ok(brands)
    }

    async fn save_product(&self, product: &Product) -> Result<()> {
        let tx = self.db.begin().await.map_err(db_error)?;
        let exists = product::Entity::find_by_id(&product.id).one(&tx).await.map_err(db_error)?.is_some();
        if exists {
            product::Entity::update(product_to(product)).exec(&tx).await.map_err(db_error)?;
        } else {
            product::Entity::insert(product_to(product)).exec(&tx).await.map_err(db_error)?;
        }
        // Variants keep their ids, so stock levels and past order lines still point at them.
        let keep: Vec<String> = product.variants.iter().map(|v| v.id.clone()).collect();
        variant::Entity::delete_many()
            .filter(variant::Column::ProductId.eq(&product.id))
            .filter(variant::Column::Id.is_not_in(keep))
            .exec(&tx)
            .await
            .map_err(db_error)?;
        for (position, item) in product.variants.iter().enumerate() {
            let model = variant_to(&product.id, position, item);
            if variant::Entity::find_by_id(&item.id).one(&tx).await.map_err(db_error)?.is_some() {
                variant::Entity::update(model).exec(&tx).await.map_err(db_error)?;
            } else {
                variant::Entity::insert(model).exec(&tx).await.map_err(db_error)?;
            }
        }
        tx.commit().await.map_err(db_error)
    }

    async fn delete_product(&self, id: &str) -> Result<()> {
        let tx = self.db.begin().await.map_err(db_error)?;
        variant::Entity::delete_many().filter(variant::Column::ProductId.eq(id)).exec(&tx).await.map_err(db_error)?;
        product::Entity::delete_by_id(id).exec(&tx).await.map_err(db_error)?;
        tx.commit().await.map_err(db_error)
    }

    async fn variants(&self, ids: &[String]) -> Result<Vec<VariantRef>> {
        let rows = variant::Entity::find()
            .filter(variant::Column::Id.is_in(ids.to_vec()))
            .find_also_related(product::Entity)
            .all(&self.db)
            .await
            .map_err(db_error)?;
        Ok(rows.into_iter().filter_map(|(v, p)| p.map(|p| variant_ref(v, &p))).collect())
    }

    async fn variant_by_sku(&self, sku: &str) -> Result<Option<VariantRef>> {
        let row = variant::Entity::find()
            .filter(variant::Column::Sku.eq(sku))
            .find_also_related(product::Entity)
            .one(&self.db)
            .await
            .map_err(db_error)?;
        Ok(row.and_then(|(v, p)| p.map(|p| variant_ref(v, &p))))
    }

    async fn set_price(&self, variant_id: &str, price: i64, compare_at_price: Option<i64>) -> Result<()> {
        let Some(found) = variant::Entity::find_by_id(variant_id).one(&self.db).await.map_err(db_error)? else {
            return Ok(());
        };
        let product_id = found.product_id.clone();
        let mut model: variant::ActiveModel = found.into();
        model.price = sea_orm::ActiveValue::Set(price);
        model.compare_at_price = sea_orm::ActiveValue::Set(compare_at_price);
        variant::Entity::update(model).exec(&self.db).await.map_err(db_error)?;
        // Keeps the denormalized "from" price of the product in step.
        if let Some(product) = self.product(&product_id).await? {
            product::Entity::update(product_to(&product)).exec(&self.db).await.map_err(db_error)?;
        }
        Ok(())
    }
}
