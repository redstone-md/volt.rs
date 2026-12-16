use std::collections::HashMap;

use voltrs::prelude::*;

use super::InventoryService;
use crate::modules::store::inventory::domain::{Allocation, MovementKind, StockChange, allocate};

/// Stock of a variant across warehouses, for the product page and the cart.
#[model]
#[derive(Clone, Debug, Default)]
pub struct VariantStock {
    pub variant_id: String,
    pub available: i64,
    /// Available units per active warehouse, for "in stock at" hints.
    pub warehouses: Vec<WarehouseStock>,
}

#[model]
#[derive(Clone, Debug)]
pub struct WarehouseStock {
    pub name: String,
    pub available: i64,
}

/// A line of an order asking for stock.
#[derive(Clone, Debug)]
pub struct OrderLineRequest {
    pub variant_id: String,
    pub product_id: String,
    pub quantity: i64,
}

impl InventoryService {
    /// Available stock per variant in active warehouses. Variants without levels have zero.
    pub async fn stock(&self, variant_ids: &[String]) -> Result<HashMap<String, VariantStock>> {
        let warehouses = self.warehouses().await?;
        let levels = self.repo.levels(variant_ids).await?;
        let mut stock: HashMap<String, VariantStock> = variant_ids
            .iter()
            .map(|id| (id.clone(), VariantStock { variant_id: id.clone(), ..Default::default() }))
            .collect();
        for warehouse in warehouses.iter().filter(|w| w.active) {
            for level in levels.iter().filter(|l| l.warehouse_id == warehouse.id && l.available() > 0) {
                if let Some(entry) = stock.get_mut(&level.variant_id) {
                    entry.available += level.available();
                    entry
                        .warehouses
                        .push(WarehouseStock { name: warehouse.name.clone(), available: level.available() });
                }
            }
        }
        Ok(stock)
    }

    /// Reserves stock for every line, split across warehouses by priority. All lines are reserved or none.
    pub async fn reserve(&self, order_id: &str, lines: &[OrderLineRequest]) -> Result<Vec<Allocation>> {
        let warehouses = self.warehouses().await?;
        let ids: Vec<String> = lines.iter().map(|l| l.variant_id.clone()).collect();
        let levels = self.repo.levels(&ids).await?;
        let mut allocations = Vec::new();
        let mut changes = Vec::new();
        for line in lines {
            for allocation in allocate(&line.variant_id, line.quantity, &warehouses, &levels)? {
                changes.push(StockChange {
                    variant_id: line.variant_id.clone(),
                    product_id: line.product_id.clone(),
                    warehouse_id: allocation.warehouse_id.clone(),
                    on_hand: 0,
                    reserved: allocation.quantity,
                    kind: MovementKind::Reservation,
                    order_id: Some(order_id.to_owned()),
                    note: String::new(),
                });
                allocations.push(allocation);
            }
        }
        self.repo.apply(&changes).await?;
        Ok(allocations)
    }

    /// Returns reserved units to available stock, when an order is cancelled before shipping.
    pub async fn release(&self, order_id: &str, allocations: &[(Allocation, String)]) -> Result<()> {
        self.settle(order_id, allocations, MovementKind::Release, 0).await
    }

    /// Takes reserved units out of the warehouse when the order ships.
    pub async fn ship(&self, order_id: &str, allocations: &[(Allocation, String)]) -> Result<()> {
        self.settle(order_id, allocations, MovementKind::Shipment, -1).await
    }

    /// Ends a reservation; `on_hand_sign` is -1 when the units leave the warehouse.
    async fn settle(
        &self,
        order_id: &str,
        allocations: &[(Allocation, String)],
        kind: MovementKind,
        on_hand_sign: i64,
    ) -> Result<()> {
        let changes: Vec<StockChange> = allocations
            .iter()
            .map(|(a, product_id)| StockChange {
                variant_id: a.variant_id.clone(),
                product_id: product_id.clone(),
                warehouse_id: a.warehouse_id.clone(),
                on_hand: on_hand_sign * a.quantity,
                reserved: -a.quantity,
                kind,
                order_id: Some(order_id.to_owned()),
                note: String::new(),
            })
            .collect();
        self.repo.apply(&changes).await
    }
}
