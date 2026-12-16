use voltrs::prelude::*;

use crate::modules::store::shared::Money;

/// Most units of one variant a cart may hold.
pub const MAX_QUANTITY: u32 = 99;

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartItem {
    pub variant_id: String,
    pub quantity: u32,
}

/// What is stored: ids and quantities only.
#[model]
#[derive(Clone, Debug, Default)]
pub struct Cart {
    pub items: Vec<CartItem>,
}

impl Cart {
    /// Adds units, capped at `MAX_QUANTITY`.
    pub fn add(&mut self, variant_id: &str, quantity: u32) {
        match self.items.iter_mut().find(|i| i.variant_id == variant_id) {
            Some(item) => item.quantity = (item.quantity + quantity).min(MAX_QUANTITY),
            None => {
                self.items.push(CartItem { variant_id: variant_id.to_owned(), quantity: quantity.min(MAX_QUANTITY) })
            }
        }
    }

    /// Sets the quantity; zero removes the line.
    pub fn set(&mut self, variant_id: &str, quantity: u32) {
        if quantity == 0 {
            self.items.retain(|i| i.variant_id != variant_id);
        } else if let Some(item) = self.items.iter_mut().find(|i| i.variant_id == variant_id) {
            item.quantity = quantity.min(MAX_QUANTITY);
        }
    }

    /// Moves the lines of `other` into this cart, adding quantities of the same variant.
    pub fn merge(&mut self, other: Cart) {
        for item in other.items {
            self.add(&item.variant_id, item.quantity);
        }
    }

    pub fn count(&self) -> u32 {
        self.items.iter().map(|i| i.quantity).sum()
    }
}

/// A cart line priced from the catalog, with the stock it can still get.
#[model]
#[derive(Clone, Debug)]
pub struct CartLine {
    pub variant_id: String,
    pub product_id: String,
    pub product_slug: String,
    pub title: String,
    pub variant_title: String,
    pub sku: String,
    pub image: Option<String>,
    pub unit_price: Money,
    pub quantity: u32,
    pub total: Money,
    pub available: i64,
}

/// The cart as the cart page and checkout show it.
#[model]
#[derive(Clone, Debug, Default)]
pub struct CartView {
    pub lines: Vec<CartLine>,
    pub subtotal: Money,
    pub count: u32,
    /// True when a line asks for more than is in stock; checkout is blocked until it is fixed.
    pub short: bool,
}
