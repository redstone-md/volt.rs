use std::ops::{Add, Mul};

use voltrs::prelude::*;

/// An amount in minor units (cents, kopecks). Prices and totals never use floats.
#[model]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money {
    pub minor: i64,
}

impl Money {
    pub const ZERO: Money = Money { minor: 0 };

    pub fn new(minor: i64) -> Self {
        Self { minor }
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money::new(self.minor + other.minor)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, quantity: u32) -> Money {
        Money::new(self.minor * i64::from(quantity))
    }
}

impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, Add::add)
    }
}
