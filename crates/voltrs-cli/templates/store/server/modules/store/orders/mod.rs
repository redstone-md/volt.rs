//! Checkout and orders: the order snapshot, its status, its payments and the stock it holds.

pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

pub use application::{CheckoutService, OrderService};
pub use domain::{Order, OrderRepository};
