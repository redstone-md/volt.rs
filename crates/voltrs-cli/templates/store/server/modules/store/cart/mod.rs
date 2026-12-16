//! Shopping carts. A cart is a short-lived list of variant ids and quantities kept in the cache (Redis when
//! `REDIS_URL` is set), so it costs no database writes; prices and stock are read fresh every time it is shown.

mod model;
mod presentation;
mod service;
mod store;

pub use model::{Cart, CartLine, CartView};
pub use presentation::{cart_key, current_cart};
pub use service::CartService;
pub use store::{CacheCartStore, CartStore};
