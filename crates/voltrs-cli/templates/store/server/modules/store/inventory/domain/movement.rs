use voltrs::prelude::*;

use crate::modules::store::shared::PageQuery;

/// Why stock changed. Every change writes one movement, so the ledger explains every number.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MovementKind {
    Receipt,
    Adjustment,
    Reservation,
    Release,
    Shipment,
    TransferIn,
    TransferOut,
    Import,
}

impl MovementKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Receipt => "receipt",
            Self::Adjustment => "adjustment",
            Self::Reservation => "reservation",
            Self::Release => "release",
            Self::Shipment => "shipment",
            Self::TransferIn => "transfer_in",
            Self::TransferOut => "transfer_out",
            Self::Import => "import",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::Receipt,
            Self::Adjustment,
            Self::Reservation,
            Self::Release,
            Self::Shipment,
            Self::TransferIn,
            Self::TransferOut,
            Self::Import,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == value)
    }
}

/// A change to apply to one stock level. Deltas are signed.
#[derive(Clone, Debug)]
pub struct StockChange {
    pub variant_id: String,
    pub product_id: String,
    pub warehouse_id: String,
    pub on_hand: i64,
    pub reserved: i64,
    pub kind: MovementKind,
    pub order_id: Option<String>,
    pub note: String,
}

/// A row of the stock ledger.
#[model]
#[derive(Clone, Debug)]
pub struct StockMovement {
    pub id: String,
    pub variant_id: String,
    pub warehouse_id: String,
    pub kind: MovementKind,
    /// Change of on-hand stock.
    pub on_hand: i64,
    /// Change of reserved stock.
    pub reserved: i64,
    pub order_id: Option<String>,
    pub note: String,
    /// Unix seconds.
    pub created_at: i64,
}

#[derive(Clone, Debug)]
pub struct MovementFilter {
    pub warehouse_id: Option<String>,
    pub variant_id: Option<String>,
    pub kind: Option<MovementKind>,
    pub page: PageQuery,
}
