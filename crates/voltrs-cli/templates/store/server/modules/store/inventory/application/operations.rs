use voltrs::prelude::*;

use super::InventoryService;
use crate::modules::store::inventory::domain::{MovementKind, StockChange};

/// A manual stock change from the admin panel: a receipt adds units, an adjustment sets the count after a recount.
#[derive(Clone, Debug)]
pub struct AdjustInput {
    pub variant_id: String,
    pub product_id: String,
    pub warehouse_id: String,
    pub kind: MovementKind,
    pub quantity: i64,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct TransferInput {
    pub variant_id: String,
    pub product_id: String,
    pub from: String,
    pub to: String,
    pub quantity: i64,
    pub note: String,
}

impl InventoryService {
    /// A receipt adds `quantity`; an adjustment or import sets on-hand stock to `quantity`.
    pub async fn adjust(&self, input: AdjustInput) -> Result<()> {
        if input.quantity < 0 {
            return Err(Error::validation([("quantity", "Enter zero or more")]));
        }
        let delta = match input.kind {
            MovementKind::Receipt => input.quantity,
            MovementKind::Adjustment | MovementKind::Import => {
                let levels = self.repo.levels(std::slice::from_ref(&input.variant_id)).await?;
                let current =
                    levels.iter().find(|l| l.warehouse_id == input.warehouse_id).map(|l| l.on_hand).unwrap_or(0);
                input.quantity - current
            }
            _ => return Err(Error::bad_request("use receipt, adjustment or import")),
        };
        if delta == 0 {
            return Ok(());
        }
        self.repo
            .apply(&[StockChange {
                variant_id: input.variant_id,
                product_id: input.product_id,
                warehouse_id: input.warehouse_id,
                on_hand: delta,
                reserved: 0,
                kind: input.kind,
                order_id: None,
                note: input.note,
            }])
            .await
    }

    /// Moves available units between warehouses in one step, so stock is never counted twice or lost.
    pub async fn transfer(&self, input: TransferInput) -> Result<()> {
        if input.quantity <= 0 {
            return Err(Error::validation([("quantity", "Enter one or more")]));
        }
        if input.from == input.to {
            return Err(Error::validation([("to", "Pick another warehouse")]));
        }
        let change = |warehouse_id: String, on_hand: i64, kind: MovementKind| StockChange {
            variant_id: input.variant_id.clone(),
            product_id: input.product_id.clone(),
            warehouse_id,
            on_hand,
            reserved: 0,
            kind,
            order_id: None,
            note: input.note.clone(),
        };
        let changes = [
            change(input.from.clone(), -input.quantity, MovementKind::TransferOut),
            change(input.to.clone(), input.quantity, MovementKind::TransferIn),
        ];
        self.repo.apply(&changes).await
    }
}
