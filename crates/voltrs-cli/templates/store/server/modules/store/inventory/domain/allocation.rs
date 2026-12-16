use voltrs::prelude::*;

use super::{StockLevel, Warehouse};

/// Units of a variant taken from one warehouse for an order.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub variant_id: String,
    pub warehouse_id: String,
    pub quantity: i64,
}

/// Splits `quantity` of a variant across active warehouses by priority, so the first warehouse that has the stock
/// ships it and the rest is taken from the next ones. Fails when all warehouses together have too little.
pub fn allocate(
    variant_id: &str,
    quantity: i64,
    warehouses: &[Warehouse],
    levels: &[StockLevel],
) -> Result<Vec<Allocation>> {
    let mut active: Vec<&Warehouse> = warehouses.iter().filter(|w| w.active).collect();
    active.sort_by_key(|w| (w.priority, w.code.clone()));
    let mut left = quantity;
    let mut allocations = Vec::new();
    for warehouse in active {
        if left == 0 {
            break;
        }
        let available = levels
            .iter()
            .find(|l| l.variant_id == variant_id && l.warehouse_id == warehouse.id)
            .map(StockLevel::available)
            .unwrap_or(0);
        let take = available.min(left);
        if take > 0 {
            allocations.push(Allocation {
                variant_id: variant_id.to_owned(),
                warehouse_id: warehouse.id.clone(),
                quantity: take,
            });
            left -= take;
        }
    }
    if left > 0 {
        return Err(Error::conflict("not enough stock"));
    }
    Ok(allocations)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warehouse(id: &str, priority: i32, active: bool) -> Warehouse {
        Warehouse {
            id: id.into(),
            code: id.into(),
            name: id.into(),
            address: String::new(),
            priority,
            active,
            external_id: None,
        }
    }

    fn level(warehouse_id: &str, on_hand: i64, reserved: i64) -> StockLevel {
        StockLevel {
            variant_id: "v".into(),
            product_id: "p".into(),
            warehouse_id: warehouse_id.into(),
            on_hand,
            reserved,
        }
    }

    #[test]
    fn splits_by_priority_and_skips_inactive_warehouses() {
        let warehouses = [warehouse("far", 2, true), warehouse("main", 1, true), warehouse("closed", 0, false)];
        let levels = [level("main", 5, 3), level("far", 10, 0), level("closed", 100, 0)];
        let allocations = allocate("v", 6, &warehouses, &levels).unwrap();
        let taken: Vec<(&str, i64)> = allocations.iter().map(|a| (a.warehouse_id.as_str(), a.quantity)).collect();
        assert_eq!(taken, [("main", 2), ("far", 4)]);
        assert!(allocate("v", 13, &warehouses, &levels).is_err());
    }
}
