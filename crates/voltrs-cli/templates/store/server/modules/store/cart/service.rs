use std::sync::Arc;

use voltrs::prelude::*;

use super::{Cart, CartLine, CartStore, CartView};
use crate::modules::store::catalog::application::CatalogService;
use crate::modules::store::catalog::domain::ProductStatus;
use crate::modules::store::inventory::InventoryService;

/// Cart use cases. Prices and stock are read fresh on every view, so a cart never shows stale numbers.
#[derive(Clone)]
pub struct CartService {
    store: Arc<dyn CartStore>,
    catalog: CatalogService,
    inventory: InventoryService,
}

impl CartService {
    pub fn new(store: Arc<dyn CartStore>, catalog: CatalogService, inventory: InventoryService) -> Self {
        Self { store, catalog, inventory }
    }

    pub async fn load(&self, key: &str) -> Result<Cart> {
        self.store.load(key).await
    }

    pub async fn add(&self, key: &str, variant_id: &str, quantity: u32) -> Result<Cart> {
        if quantity == 0 {
            return Err(Error::validation([("quantity", "Add at least one")]));
        }
        let found = self.catalog.repo().variants(&[variant_id.to_owned()]).await?;
        if !found.iter().any(|v| v.status == ProductStatus::Active) {
            return Err(Error::bad_request("this product is not for sale"));
        }
        let mut cart = self.store.load(key).await?;
        cart.add(variant_id, quantity);
        self.store.save(key, &cart).await?;
        Ok(cart)
    }

    pub async fn set(&self, key: &str, variant_id: &str, quantity: u32) -> Result<Cart> {
        let mut cart = self.store.load(key).await?;
        cart.set(variant_id, quantity);
        self.store.save(key, &cart).await?;
        Ok(cart)
    }

    pub async fn clear(&self, key: &str) -> Result<()> {
        self.store.delete(key).await
    }

    /// Moves a guest cart into the customer's cart after sign-in.
    pub async fn merge(&self, from: &str, into: &str) -> Result<()> {
        let guest = self.store.load(from).await?;
        if guest.items.is_empty() {
            return Ok(());
        }
        let mut cart = self.store.load(into).await?;
        cart.merge(guest);
        self.store.save(into, &cart).await?;
        self.store.delete(from).await
    }

    /// Prices the cart. Lines of products that are no longer for sale are dropped.
    pub async fn view(&self, cart: &Cart) -> Result<CartView> {
        let ids: Vec<String> = cart.items.iter().map(|i| i.variant_id.clone()).collect();
        let variants = self.catalog.repo().variants(&ids).await?;
        let stock = self.inventory.stock(&ids).await?;
        let mut lines = Vec::new();
        for item in &cart.items {
            let Some(found) =
                variants.iter().find(|v| v.variant.id == item.variant_id && v.status == ProductStatus::Active)
            else {
                continue;
            };
            lines.push(CartLine {
                variant_id: item.variant_id.clone(),
                product_id: found.product_id.clone(),
                product_slug: found.product_slug.clone(),
                title: found.product_title.clone(),
                variant_title: found.variant.title.clone(),
                sku: found.variant.sku.clone(),
                image: found.image.clone(),
                unit_price: found.variant.price,
                quantity: item.quantity,
                total: found.variant.price * item.quantity,
                available: stock.get(&item.variant_id).map(|s| s.available).unwrap_or(0),
            });
        }
        Ok(CartView {
            subtotal: lines.iter().map(|l| l.total).sum(),
            count: lines.iter().map(|l| l.quantity).sum(),
            short: lines.iter().any(|l| i64::from(l.quantity) > l.available),
            lines,
        })
    }
}
