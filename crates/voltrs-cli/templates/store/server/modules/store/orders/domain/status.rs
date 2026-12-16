use voltrs::prelude::*;

/// Lifecycle of an order. Stock is reserved from `PendingPayment` until it ships or the order is cancelled.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    PendingPayment,
    Paid,
    Fulfilling,
    Shipped,
    Delivered,
    Cancelled,
    Refunded,
}

impl OrderStatus {
    pub const ALL: [OrderStatus; 7] = [
        Self::PendingPayment,
        Self::Paid,
        Self::Fulfilling,
        Self::Shipped,
        Self::Delivered,
        Self::Cancelled,
        Self::Refunded,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingPayment => "pending_payment",
            Self::Paid => "paid",
            Self::Fulfilling => "fulfilling",
            Self::Shipped => "shipped",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
            Self::Refunded => "refunded",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == value)
    }

    /// Allowed transitions. Cash-on-delivery orders may ship before they are paid.
    pub fn can_become(self, next: OrderStatus) -> bool {
        use OrderStatus::*;
        matches!(
            (self, next),
            (PendingPayment, Paid | Fulfilling | Shipped | Cancelled)
                | (Paid, Fulfilling | Shipped | Cancelled | Refunded)
                | (Fulfilling, Shipped | Cancelled | Refunded)
                | (Shipped, Delivered | Refunded)
                | (Delivered, Refunded)
        )
    }

    /// True while the order's stock is reserved but has not left the warehouse.
    pub fn holds_stock(self) -> bool {
        matches!(self, Self::PendingPayment | Self::Paid | Self::Fulfilling)
    }

    /// Orders that count as revenue.
    pub fn is_sale(self) -> bool {
        matches!(self, Self::Paid | Self::Fulfilling | Self::Shipped | Self::Delivered)
    }
}

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Succeeded,
    Failed,
    Refunded,
}
