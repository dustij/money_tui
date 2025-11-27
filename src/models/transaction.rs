use time::Date;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(i64); // in cents, i.e. 1099 -> $10.99

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Transaction {
    date: Date,
    amount: Money,
}
