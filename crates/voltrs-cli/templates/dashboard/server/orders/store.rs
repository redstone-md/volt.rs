use std::sync::RwLock;

use voltrs::prelude::*;

/// Where an order is in its life.
#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Paid,
    Shipped,
    Refunded,
}

impl Status {
    pub const ALL: [Status; 4] = [Status::Pending, Status::Paid, Status::Shipped, Status::Refunded];
}

#[model]
#[derive(Clone)]
pub struct Order {
    pub id: u32,
    pub customer: String,
    pub email: String,
    /// Amount in cents, so sums stay exact.
    pub amount_cents: u64,
    pub status: Status,
    /// Day of the month the order was placed, 1 to 30.
    pub day: u32,
}

/// Orders kept in memory, seeded with sample data. Swap for a database table in a real app.
pub struct OrderStore {
    orders: RwLock<Vec<Order>>,
}

const CUSTOMERS: [&str; 8] = [
    "Ada Lovelace",
    "Alan Turing",
    "Grace Hopper",
    "Linus Torvalds",
    "Margaret Hamilton",
    "Ken Thompson",
    "Barbara Liskov",
    "Dennis Ritchie",
];

impl OrderStore {
    /// Sample orders, derived from the index so every start shows the same data.
    pub fn seeded() -> Self {
        let orders = (1..=48u32)
            .map(|id| {
                let customer = CUSTOMERS[(id as usize * 5) % CUSTOMERS.len()];
                let email = format!("{}@example.com", customer.split(' ').next().unwrap_or("user").to_lowercase());
                let status = Status::ALL[(id as usize * 7 / 3) % Status::ALL.len()];
                Order {
                    id,
                    customer: customer.into(),
                    email,
                    amount_cents: u64::from(id * 3_719 % 45_000 + 1_500),
                    status,
                    day: (id * 11) % 30 + 1,
                }
            })
            .collect();
        Self { orders: RwLock::new(orders) }
    }

    pub fn all(&self) -> Result<Vec<Order>> {
        Ok(self.orders.read().map_err(|_| Error::internal("order store poisoned"))?.clone())
    }

    pub fn find(&self, id: u32) -> Result<Order> {
        self.all()?.into_iter().find(|o| o.id == id).ok_or_else(not_found)
    }

    pub fn set_status(&self, id: u32, status: Status) -> Result<Order> {
        let mut orders = self.orders.write().map_err(|_| Error::internal("order store poisoned"))?;
        let order = orders.iter_mut().find(|o| o.id == id).ok_or_else(not_found)?;
        order.status = status;
        Ok(order.clone())
    }
}
