use voltrs::prelude::*;

use super::{OrderStatus, PaymentStatus};
use crate::modules::store::inventory::Allocation;
use crate::modules::store::shared::Money;

#[model]
#[derive(Clone, Debug, Default)]
pub struct Address {
    pub name: String,
    pub phone: String,
    pub line1: String,
    pub line2: String,
    pub city: String,
    pub postal_code: String,
    pub country: String,
}

/// A line copied from the catalog at checkout, so later price or title changes never alter the order.
#[model]
#[derive(Clone, Debug)]
pub struct OrderLine {
    pub variant_id: String,
    pub product_id: String,
    pub sku: String,
    pub title: String,
    pub variant_title: String,
    pub image: Option<String>,
    pub unit_price: Money,
    pub quantity: u32,
    pub total: Money,
    /// Which warehouses hold or shipped the units of this line.
    pub allocations: Vec<Allocation>,
}

/// One attempt to pay an order.
#[model]
#[derive(Clone, Debug)]
pub struct PaymentRecord {
    pub provider: String,
    pub reference: String,
    pub amount: Money,
    pub status: PaymentStatus,
    /// Unix seconds.
    pub created_at: i64,
}

#[model]
#[derive(Clone, Debug)]
pub struct Order {
    pub id: String,
    /// Short code shown to customers.
    pub number: String,
    pub user_id: Option<String>,
    pub email: String,
    pub status: OrderStatus,
    pub lines: Vec<OrderLine>,
    pub address: Address,
    pub shipping_method: String,
    pub subtotal: Money,
    pub shipping: Money,
    pub total: Money,
    pub currency: String,
    pub payment_provider: String,
    pub payments: Vec<PaymentRecord>,
    pub note: String,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

impl Order {
    /// Moves to `next` when the transition is allowed.
    pub fn transition(&mut self, next: OrderStatus) -> Result<()> {
        if !self.status.can_become(next) {
            return Err(Error::conflict(format!(
                "an order that is {} cannot become {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = crate::modules::store::shared::now();
        Ok(())
    }

    /// Allocations of every line, with the product id the inventory ledger needs.
    pub fn allocations(&self) -> Vec<(Allocation, String)> {
        self.lines.iter().flat_map(|l| l.allocations.iter().map(|a| (a.clone(), l.product_id.clone()))).collect()
    }

    pub fn payment_mut(&mut self, reference: &str) -> Option<&mut PaymentRecord> {
        self.payments.iter_mut().find(|p| p.reference == reference)
    }
}
