//! Warehouses and stock: how many of each variant every warehouse holds, reserves and ships.

pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

pub use application::InventoryService;
pub use domain::{Allocation, InventoryRepository, Warehouse};
