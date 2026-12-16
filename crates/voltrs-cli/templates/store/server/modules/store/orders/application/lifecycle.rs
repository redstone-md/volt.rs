use std::sync::Arc;

use voltrs::prelude::*;

use crate::modules::store::inventory::InventoryService;
use crate::modules::store::orders::domain::{Order, OrderFilter, OrderRepository, OrderStatus, PaymentStatus};
use crate::modules::store::payments::{PaymentEvent, PaymentOutcome, PaymentRegistry};
use crate::modules::store::shared::{Page, now};

/// Everything that happens to an order after checkout: payment, shipment, cancellation, refunds.
#[derive(Clone)]
pub struct OrderService {
    repo: Arc<dyn OrderRepository>,
    inventory: InventoryService,
    payments: PaymentRegistry,
}

impl OrderService {
    pub fn new(repo: Arc<dyn OrderRepository>, inventory: InventoryService, payments: PaymentRegistry) -> Self {
        Self { repo, inventory, payments }
    }

    pub fn repo(&self) -> &dyn OrderRepository {
        self.repo.as_ref()
    }

    pub async fn get(&self, id: &str) -> Result<Order> {
        self.repo.find(id).await?.ok_or_else(not_found)
    }

    pub async fn list(&self, filter: &OrderFilter) -> Result<Page<Order>> {
        self.repo.list(filter).await
    }

    /// Applies a verified provider event. Repeated events change nothing, so webhook retries are safe.
    pub async fn apply_payment(&self, provider: &str, event: PaymentEvent) -> Result<()> {
        let Some(mut order) = self.repo.find_by_payment(provider, &event.reference).await? else {
            voltrs::log::warn(&format!("{provider}: event for unknown payment {}", event.reference));
            return Ok(());
        };
        let status = match event.outcome {
            PaymentOutcome::Succeeded => PaymentStatus::Succeeded,
            PaymentOutcome::Failed => PaymentStatus::Failed,
            PaymentOutcome::Refunded => PaymentStatus::Refunded,
        };
        let Some(payment) = order.payment_mut(&event.reference) else { return Ok(()) };
        if payment.status == status {
            return Ok(());
        }
        if event.outcome == PaymentOutcome::Succeeded && event.amount != payment.amount {
            voltrs::log::error(&format!(
                "{provider}: payment {} paid {} instead of {}; order left unpaid",
                event.reference, event.amount.minor, payment.amount.minor
            ));
            return Ok(());
        }
        payment.status = status;
        match event.outcome {
            PaymentOutcome::Succeeded if order.status == OrderStatus::PendingPayment => {
                order.transition(OrderStatus::Paid)?
            }
            PaymentOutcome::Refunded if order.status.can_become(OrderStatus::Refunded) => {
                self.release_held(&order).await?;
                order.transition(OrderStatus::Refunded)?;
            }
            _ => order.updated_at = now(),
        }
        self.repo.update(&order).await
    }

    /// Moves an order to `next` from the admin panel, keeping stock in step: shipping takes the reserved units out
    /// of the warehouses, cancelling returns them, refunding asks the provider to pay the money back.
    pub async fn change_status(&self, id: &str, next: OrderStatus) -> Result<Order> {
        let mut order = self.get(id).await?;
        if order.status == next {
            return Ok(order);
        }
        if !order.status.can_become(next) {
            return Err(Error::conflict("this status change is not allowed"));
        }
        match next {
            OrderStatus::Shipped => self.inventory.ship(&order.id, &order.allocations()).await?,
            OrderStatus::Cancelled => self.release_held(&order).await?,
            OrderStatus::Refunded => {
                self.refund(&mut order).await?;
                self.release_held(&order).await?;
            }
            OrderStatus::Paid => {
                if let Some(payment) = order.payments.last_mut() {
                    payment.status = PaymentStatus::Succeeded;
                }
            }
            _ => {}
        }
        order.transition(next)?;
        self.repo.update(&order).await?;
        Ok(order)
    }

    async fn release_held(&self, order: &Order) -> Result<()> {
        if order.status.holds_stock() { self.inventory.release(&order.id, &order.allocations()).await } else { Ok(()) }
    }

    async fn refund(&self, order: &mut Order) -> Result<()> {
        let currency = order.currency.clone();
        let Some(payment) = order.payments.iter_mut().find(|p| p.status == PaymentStatus::Succeeded) else {
            return Ok(());
        };
        self.payments.get(&payment.provider)?.refund(&payment.reference, payment.amount, &currency).await?;
        payment.status = PaymentStatus::Refunded;
        Ok(())
    }

    /// Cancels orders left unpaid at an online provider for longer than `timeout_secs` and frees their stock.
    pub async fn expire_unpaid(&self, timeout_secs: i64) -> Result<usize> {
        let mut expired = 0;
        for order in self.repo.pending_before(now() - timeout_secs).await? {
            let online = self.payments.get(&order.payment_provider).map(|p| p.online()).unwrap_or(true);
            if online {
                self.change_status(&order.id, OrderStatus::Cancelled).await?;
                expired += 1;
            }
        }
        Ok(expired)
    }
}
