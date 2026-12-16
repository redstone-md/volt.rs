//! Demo data for an empty database: two warehouses, a category tree and products with stock, written through the
//! same import use cases as the exchange API. Turn it off with `STORE_SEED=false`.

mod data;

use voltrs::prelude::*;

use super::catalog::application::CatalogService;
use super::exchange::ImportService;
use super::exchange::domain::{CategoryRecord, ProductRecord, StockRecord, VariantRecord, WarehouseRecord};
use super::shared::StoreSettings;
use crate::modules::store::catalog::domain::Attribute;

pub async fn seed(app: AppHandle) -> Result<()> {
    if !app.state::<StoreSettings>().seed || !app.state::<CatalogService>().repo().categories().await?.is_empty() {
        return Ok(());
    }
    let import = app.state::<ImportService>();
    let warehouses = vec![
        WarehouseRecord {
            external_id: "main".into(),
            code: "MAIN".into(),
            name: "Main warehouse".into(),
            address: Some("12 Harbour Rd".into()),
            priority: Some(1),
        },
        WarehouseRecord {
            external_id: "east".into(),
            code: "EAST".into(),
            name: "East hub".into(),
            address: Some("4 Rail Yard".into()),
            priority: Some(2),
        },
    ];
    import.warehouses(warehouses).await?;
    let categories = data::CATEGORIES
        .iter()
        .map(|(id, parent, name)| CategoryRecord {
            external_id: (*id).into(),
            parent_external_id: parent.map(Into::into),
            name: (*name).into(),
            slug: Some((*id).into()),
        })
        .collect();
    import.categories(categories).await?;
    let mut products = Vec::new();
    let mut stock = Vec::new();
    for (index, item) in data::PRODUCTS.iter().enumerate() {
        let variants: Vec<VariantRecord> = if item.sizes.is_empty() {
            vec![VariantRecord {
                external_id: None,
                sku: item.sku.into(),
                title: None,
                price: item.price,
                compare_at_price: item.compare_at,
            }]
        } else {
            item.sizes
                .iter()
                .map(|size| VariantRecord {
                    external_id: None,
                    sku: format!("{}-{size}", item.sku),
                    title: Some((*size).into()),
                    price: item.price,
                    compare_at_price: item.compare_at,
                })
                .collect()
        };
        for (n, variant) in variants.iter().enumerate() {
            // Spread stock so some variants sell out, some sit in one warehouse only, and some need both.
            let main = ((index * 7 + n * 3) % 9) as i64;
            let east = ((index * 5 + n * 11) % 6) as i64;
            stock.push(StockRecord { sku: variant.sku.clone(), warehouse: "MAIN".into(), on_hand: main });
            stock.push(StockRecord { sku: variant.sku.clone(), warehouse: "EAST".into(), on_hand: east });
        }
        products.push(ProductRecord {
            external_id: item.sku.into(),
            category_external_id: Some(item.category.into()),
            title: item.title.into(),
            slug: None,
            description: Some(item.description.into()),
            brand: Some(item.brand.into()),
            images: Some((1..=3).map(|n| format!("/media/placeholder/{}-{n}.svg", item.sku.to_lowercase())).collect()),
            attributes: Some(
                item.attributes
                    .iter()
                    .map(|(name, value)| Attribute { name: (*name).into(), value: (*value).into() })
                    .collect(),
            ),
            status: Some("active".into()),
            variants,
        });
    }
    import.products(products).await?;
    import.stock(stock).await?;
    voltrs::log::ready("seeded the store with demo products");
    Ok(())
}
