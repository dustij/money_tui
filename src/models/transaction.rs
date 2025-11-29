use time::Date;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money(i64); // in cents, i.e. 1099 -> $10.99

impl Money {
    pub fn new(cents: i64) -> Self {
        Self(cents)
    }

    pub fn cents(&self) -> i64 {
        self.0
    }

    pub fn add(&self, other: &Money) -> Money {
        Money(self.0 + other.0)
    }

    pub fn format(&self) -> String {
        let cents = self.0;
        let is_negative = cents < 0;
        let abs_cents = cents.abs();
        let dollars = abs_cents / 100;
        let cents_part = abs_cents % 100;

        if is_negative {
            format!("-${}.{:02}", dollars, cents_part)
        } else {
            format!("${}.{:02}", dollars, cents_part)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Transaction {
    date: Date,
    amount: Money,
}

impl Transaction {
    pub fn new(date: Date, amount: Money) -> Self {
        Self { date, amount }
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn amount(&self) -> &Money {
        &self.amount
    }
}
