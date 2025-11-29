use std::collections::BTreeSet;
use serde::{Deserialize, Serialize};

use crate::models::Transaction;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AccountKind {
    Billable,
    Ledger,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Account {
    name: String,
    kind: AccountKind,
    transactions: BTreeSet<Transaction>,
}

impl Account {
    pub fn new(name: String, kind: AccountKind) -> Self {
        Self {
            name,
            kind,
            transactions: BTreeSet::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> &AccountKind {
        &self.kind
    }

    pub fn transactions(&self) -> &BTreeSet<Transaction> {
        &self.transactions
    }

    pub fn add_transaction(&mut self, transaction: Transaction) {
        self.transactions.insert(transaction);
    }

    pub fn remove_transaction(&mut self, transaction: &Transaction) -> bool {
        self.transactions.remove(transaction)
    }

    pub fn transaction_count(&self) -> usize {
        self.transactions.len()
    }

    pub fn total_balance(&self) -> crate::models::Money {
        use crate::models::Money;
        self.transactions
            .iter()
            .fold(Money::new(0), |acc, t| acc.add(t.amount()))
    }
}
