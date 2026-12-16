use std::sync::Arc;

use voltrs::prelude::*;

use crate::modules::store::cart::CartView;
use crate::modules::store::inventory::InventoryService;
use crate::modules::store::inventory::application::OrderLineRequest;
use crate::modules::store::orders::domain::{
    Address, Order, OrderLine, OrderRepository, OrderStatus, PaymentRecord, PaymentStatus, ShippingMethod,
};
use crate::modules::store::payments::{PaymentRegistry, PaymentRequest};
use crate::modules::store::shared::{new_id, now};

/// What the checkout form sends, after the cart was priced.
pub struct CheckoutInput {
    pub cart: CartView,
    pub user_id: Option<String>,
    pub email: String,
    pub address: Address,
    pub shipping_method: String,
    pub payment_method: String,
    /// Absolute origin of the store, for the provider's return URL.
    pub origin: String,
}

pub struct CheckoutResult {
    pub order: Order,
    /// Where to send the customer: the provider's page, or the order page.
    pub redirect: String,
}

/// Turns a cart into an order: reserves stock, creates the order and starts the payment.
#[derive(Clone)]
pub struct CheckoutService {
    repo: Arc<dyn OrderRepository>,
    inventory: InventoryService,
    payments: PaymentRegistry,
    currency: String,
}

impl CheckoutService {
    pub fn new(
        repo: Arc<dyn OrderRepository>,
        inventory: InventoryService,
        payments: PaymentRegistry,
        currency: String,
    ) -> Self {
        Self { repo, inventory, payments, currency }
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    pub async fn place(&self, input: CheckoutInput) -> Result<CheckoutResult> {
        let shipping = ShippingMethod::find(&input.shipping_method)
            .ok_or_else(|| Error::validation([("shippingMethod", "Pick a delivery option")]))?;
        Self::validate(&input, &shipping)?;
        let provider = self.payments.get(&input.payment_method)?;
        let order_id = new_id();
        let requests: Vec<OrderLineRequest> = input
            .cart
            .lines
            .iter()
            .map(|l| OrderLineRequest {
                variant_id: l.variant_id.clone(),
                product_id: l.product_id.clone(),
                quantity: i64::from(l.quantity),
            })
            .collect();
        let allocations = self.inventory.reserve(&order_id, &requests).await.map_err(|e| {
            if e.status() == StatusCode::CONFLICT {
                Error::conflict("Some items sold out while you were checking out")
            } else {
                e
            }
        })?;
        let lines = input
            .cart
            .lines
            .iter()
            .map(|l| OrderLine {
                variant_id: l.variant_id.clone(),
                product_id: l.product_id.clone(),
                sku: l.sku.clone(),
                title: l.title.clone(),
                variant_title: l.variant_title.clone(),
                image: l.image.clone(),
                unit_price: l.unit_price,
                quantity: l.quantity,
                total: l.total,
                allocations: allocations.iter().filter(|a| a.variant_id == l.variant_id).cloned().collect(),
            })
            .collect();
        let subtotal = input.cart.subtotal;
        let shipping_cost = shipping.cost(subtotal);
        let created_at = now();
        let mut order = Order {
            number: order_id[order_id.len() - 8..].to_uppercase(),
            id: order_id,
            user_id: input.user_id,
            email: input.email.trim().to_lowercase(),
            status: OrderStatus::PendingPayment,
            lines,
            address: input.address,
            shipping_method: shipping.id,
            subtotal,
            shipping: shipping_cost,
            total: subtotal + shipping_cost,
            currency: self.currency.clone(),
            payment_provider: provider.id().into(),
            payments: Vec::new(),
            note: String::new(),
            created_at,
            updated_at: created_at,
        };
        let order_url = format!("{}/orders/{}", input.origin.trim_end_matches('/'), order.number);
        let request = PaymentRequest {
            order_id: order.id.clone(),
            order_number: order.number.clone(),
            amount: order.total,
            currency: order.currency.clone(),
            email: order.email.clone(),
            return_url: order_url.clone(),
        };
        let start = match provider.start(&request).await {
            Ok(start) => start,
            Err(error) => {
                self.inventory.release(&order.id, &order.allocations()).await?;
                return Err(error);
            }
        };
        order.payments.push(PaymentRecord {
            provider: provider.id().into(),
            reference: start.reference,
            amount: order.total,
            status: PaymentStatus::Pending,
            created_at,
        });
        self.repo.insert(&order).await?;
        let redirect = start.redirect_url.unwrap_or_else(|| format!("/orders/{}", order.number));
        Ok(CheckoutResult { order, redirect })
    }

    fn validate(input: &CheckoutInput, shipping: &ShippingMethod) -> Result<()> {
        if input.cart.lines.is_empty() {
            return Err(Error::bad_request("Your cart is empty"));
        }
        if input.cart.short {
            return Err(Error::conflict("Some items are no longer in stock in the quantity you asked for"));
        }
        let mut errors = Vec::new();
        let email = input.email.trim();
        if email.len() > 254 || !email.split_once('@').is_some_and(|(l, d)| !l.is_empty() && d.contains('.')) {
            errors.push(("email", "Enter a valid email address"));
        }
        let address = &input.address;
        if address.name.trim().is_empty() {
            errors.push(("name", "Enter the recipient's name"));
        }
        if !shipping.pickup {
            if address.line1.trim().is_empty() {
                errors.push(("line1", "Enter a street address"));
            }
            if address.city.trim().is_empty() {
                errors.push(("city", "Enter a city"));
            }
            if address.country.trim().is_empty() {
                errors.push(("country", "Enter a country"));
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(Error::validation(errors)) }
    }
}
