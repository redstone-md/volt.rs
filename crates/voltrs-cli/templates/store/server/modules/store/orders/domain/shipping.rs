use voltrs::prelude::*;

use crate::modules::store::shared::Money;

/// A delivery option at checkout. Edit `ShippingMethod::all` to change the offer.
#[model]
#[derive(Clone, Debug)]
pub struct ShippingMethod {
    pub id: String,
    pub label: String,
    pub description: String,
    pub price: Money,
    /// Orders with a subtotal at or above this ship for free.
    pub free_from: Option<Money>,
    /// No address needed: the customer collects the order.
    pub pickup: bool,
}

impl ShippingMethod {
    pub fn all() -> Vec<ShippingMethod> {
        let method = |id: &str, label: &str, description: &str, price, free_from: Option<i64>, pickup| ShippingMethod {
            id: id.into(),
            label: label.into(),
            description: description.into(),
            price: Money::new(price),
            free_from: free_from.map(Money::new),
            pickup,
        };
        vec![
            method("standard", "Standard", "3 to 5 business days", 500, Some(10_000), false),
            method("express", "Express", "Next business day", 1_500, None, false),
            method("pickup", "Pickup", "Collect from the main warehouse", 0, None, true),
        ]
    }

    pub fn find(id: &str) -> Option<ShippingMethod> {
        Self::all().into_iter().find(|m| m.id == id)
    }

    pub fn cost(&self, subtotal: Money) -> Money {
        match self.free_from {
            Some(limit) if subtotal >= limit => Money::ZERO,
            _ => self.price,
        }
    }
}
