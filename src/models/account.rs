use std::collections::BTreeSet;

use crate::models::Transaction;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AccountKind {
    Billabe,
    Ledger,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Account {
    name: String,
    kind: AccountKind,
    transactions: BTreeSet<Transaction>,
}
