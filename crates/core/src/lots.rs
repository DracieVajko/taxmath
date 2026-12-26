//! Párovanie predajov s nákupmi.

use crate::model::Asset;
use chrono::{Months, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Zlomkové kusy brokeri zaokrúhľujú; menší zvyšok nie je chýbajúci nákup.
const QUANTITY_TOLERANCE: Decimal = Decimal::from_parts(1, 0, 0, false, 6);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CostMethod {
    #[default]
    Fifo,
    /// Cena je vážený priemer držaných kusov, doba držby sa určuje podľa FIFO.
    WeightedAverage,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Disposal {
    pub broker: String,
    pub instrument: String,
    pub name: String,
    pub asset: Asset,
    /// `None` = vo výpisoch chýba nákup.
    pub acquired: Option<NaiveDate>,
    pub sold: NaiveDate,
    pub quantity: Decimal,
    pub proceeds: Decimal,
    /// Nákupná cena vrátane poplatkov pri nákupe.
    pub cost: Decimal,
    /// Poplatky pri predaji.
    pub sale_fees: Decimal,
}

impl Disposal {
    pub fn expense(&self) -> Decimal {
        self.cost + self.sale_fees
    }

    pub fn gain(&self) -> Decimal {
        self.proceeds - self.expense()
    }

    /// Doba medzi nadobudnutím a predajom *presiahla* jeden rok.
    pub fn held_over_one_year(&self) -> bool {
        self.acquired
            .and_then(|date| date.checked_add_months(Months::new(12)))
            .is_some_and(|anniversary| self.sold > anniversary)
    }
}

/// Časť predaja spárovaná s jedným nákupom.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub acquired: Option<NaiveDate>,
    pub quantity: Decimal,
    pub cost: Decimal,
}

#[derive(Debug, Clone)]
struct Lot {
    acquired: NaiveDate,
    quantity: Decimal,
    cost: Decimal,
}

#[derive(Debug, Clone, Default)]
pub struct Inventory {
    lots: VecDeque<Lot>,
}

impl Inventory {
    pub fn buy(&mut self, acquired: NaiveDate, quantity: Decimal, cost: Decimal) {
        self.lots.push_back(Lot { acquired, quantity, cost });
    }

    pub fn split(&mut self, ratio: Decimal) {
        for lot in &mut self.lots {
            // Pretečenie by znamenalo nezmyselný pomer; počet kusov vtedy ostáva.
            lot.quantity = lot.quantity.checked_mul(ratio).unwrap_or(lot.quantity);
        }
    }

    pub fn quantity(&self) -> Decimal {
        self.lots.iter().map(|l| l.quantity).sum()
    }

    pub fn sell(&mut self, quantity: Decimal, method: CostMethod) -> Vec<Match> {
        if method == CostMethod::WeightedAverage {
            self.spread_cost_evenly();
        }
        let mut matches: Vec<Match> = Vec::new();
        let mut remaining = quantity;
        while remaining > Decimal::ZERO {
            let Some(lot) = self.lots.front_mut() else { break };
            if lot.quantity <= remaining {
                remaining -= lot.quantity;
                matches.push(Match { acquired: Some(lot.acquired), quantity: lot.quantity, cost: lot.cost });
                self.lots.pop_front();
            } else {
                let cost = lot.cost * remaining / lot.quantity;
                matches.push(Match { acquired: Some(lot.acquired), quantity: remaining, cost });
                lot.quantity -= remaining;
                lot.cost -= cost;
                remaining = Decimal::ZERO;
            }
        }
        if remaining > Decimal::ZERO {
            match matches.last_mut() {
                Some(last) if remaining <= QUANTITY_TOLERANCE => last.quantity += remaining,
                _ => matches.push(Match { acquired: None, quantity: remaining, cost: Decimal::ZERO }),
            }
        }
        matches
    }

    fn spread_cost_evenly(&mut self) {
        let quantity = self.quantity();
        if quantity <= Decimal::ZERO {
            return;
        }
        let cost: Decimal = self.lots.iter().map(|l| l.cost).sum();
        for lot in &mut self.lots {
            lot.cost = cost * lot.quantity / quantity;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn two_lots() -> Inventory {
        let mut inv = Inventory::default();
        inv.buy(d("2024-01-10"), 10.into(), 100.into());
        inv.buy(d("2025-01-10"), 10.into(), 200.into());
        inv
    }

    #[test]
    fn fifo_uses_oldest_lot_first() {
        let m = two_lots().sell(15.into(), CostMethod::Fifo);
        assert_eq!(m.len(), 2);
        assert_eq!((m[0].quantity, m[0].cost), (10.into(), 100.into()));
        assert_eq!((m[1].quantity, m[1].cost), (5.into(), 100.into()));
    }

    #[test]
    fn weighted_average_changes_cost_but_not_dates() {
        let m = two_lots().sell(15.into(), CostMethod::WeightedAverage);
        assert_eq!((m[0].acquired, m[0].cost), (Some(d("2024-01-10")), 150.into()));
        assert_eq!((m[1].acquired, m[1].cost), (Some(d("2025-01-10")), 75.into()));
    }

    #[test]
    fn missing_purchase_is_reported_not_hidden() {
        let m = two_lots().sell(25.into(), CostMethod::Fifo);
        assert_eq!(m[2], Match { acquired: None, quantity: 5.into(), cost: Decimal::ZERO });
    }

    #[test]
    fn rounding_dust_is_not_a_missing_purchase() {
        let m = two_lots().sell("20.0000005".parse().unwrap(), CostMethod::Fifo);
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn split_keeps_total_cost() {
        let mut inv = two_lots();
        inv.split(2.into());
        let m = inv.sell(20.into(), CostMethod::Fifo);
        assert_eq!((m[0].quantity, m[0].cost), (20.into(), 100.into()));
        assert_eq!(inv.quantity(), 20.into());
    }

    #[test]
    fn one_year_must_be_exceeded() {
        let sold_on = |sold: &str| Disposal {
            broker: String::new(),
            instrument: String::new(),
            name: String::new(),
            asset: Asset::Stock,
            acquired: Some(d("2024-03-15")),
            sold: d(sold),
            quantity: 1.into(),
            proceeds: 1.into(),
            cost: 1.into(),
            sale_fees: 0.into(),
        };
        assert!(!sold_on("2025-03-15").held_over_one_year());
        assert!(sold_on("2025-03-16").held_over_one_year());
    }
}
