//! SeaORM entities of the catalog. Lists (images, attributes) are JSON text, which every SQL backend stores.

pub mod category {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "store_categories")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub parent_id: Option<String>,
        #[sea_orm(unique)]
        pub slug: String,
        pub name: String,
        #[sea_orm(column_type = "Text")]
        pub description: String,
        pub image: Option<String>,
        pub position: i32,
        #[sea_orm(indexed)]
        pub external_id: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod product {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "store_products")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub category_id: Option<String>,
        #[sea_orm(unique)]
        pub slug: String,
        pub title: String,
        #[sea_orm(column_type = "Text")]
        pub description: String,
        #[sea_orm(indexed)]
        pub brand: String,
        #[sea_orm(column_type = "Text")]
        pub images: String,
        #[sea_orm(column_type = "Text")]
        pub attributes: String,
        #[sea_orm(indexed)]
        pub status: String,
        /// Lowest variant price, kept in sync on save so listings sort and filter without a join.
        pub price_min: i64,
        #[sea_orm(indexed)]
        pub external_id: Option<String>,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(has_many = "super::variant::Entity")]
        Variant,
    }

    impl Related<super::variant::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Variant.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod variant {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "store_variants")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub product_id: String,
        #[sea_orm(unique)]
        pub sku: String,
        pub title: String,
        pub price: i64,
        pub compare_at_price: Option<i64>,
        pub external_id: Option<String>,
        pub position: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(belongs_to = "super::product::Entity", from = "Column::ProductId", to = "super::product::Column::Id")]
        Product,
    }

    impl Related<super::product::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Product.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}
