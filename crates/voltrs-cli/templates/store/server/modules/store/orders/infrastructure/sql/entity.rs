//! The orders table. Lines, address and payments are JSON text: they are read and written with the order, never
//! queried on their own.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "store_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(unique)]
    pub number: String,
    #[sea_orm(indexed)]
    pub user_id: Option<String>,
    #[sea_orm(indexed)]
    pub email: String,
    #[sea_orm(indexed)]
    pub status: String,
    #[sea_orm(column_type = "Text")]
    pub lines: String,
    #[sea_orm(column_type = "Text")]
    pub address: String,
    pub shipping_method: String,
    pub subtotal: i64,
    pub shipping: i64,
    pub total: i64,
    pub currency: String,
    pub payment_provider: String,
    /// Reference of the latest payment attempt, so webhooks find their order with an index.
    #[sea_orm(indexed)]
    pub payment_reference: String,
    #[sea_orm(column_type = "Text")]
    pub payments: String,
    #[sea_orm(column_type = "Text")]
    pub note: String,
    #[sea_orm(indexed)]
    pub created_at: i64,
    #[sea_orm(indexed)]
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
