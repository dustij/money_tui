use crate::models::{Account, AccountKind, Transaction};
use time::{Date, Month, OffsetDateTime};

#[derive(Debug, Clone)]
pub struct MissingBill {
    pub expected_date: Date,
    pub reference_transaction: Transaction,
}

#[derive(Debug, Clone)]
pub struct AccountNotification {
    pub account_name: String,
    pub missing_bills: Vec<MissingBill>,
}

impl AccountNotification {
    pub fn new(account_name: String, missing_bills: Vec<MissingBill>) -> Self {
        Self {
            account_name,
            missing_bills,
        }
    }
}

pub fn detect_notifications(accounts: &[Account]) -> Vec<AccountNotification> {
    let today = OffsetDateTime::now_utc().date();
    let two_days_from_now = today.saturating_add(time::Duration::days(2));

    accounts
        .iter()
        .filter(|account| account.kind() == &AccountKind::Billable)
        .filter_map(|account| {
            let missing_bills = detect_missing_bills(account, today, two_days_from_now);
            if missing_bills.is_empty() {
                None
            } else {
                Some(AccountNotification::new(
                    account.name().to_string(),
                    missing_bills,
                ))
            }
        })
        .collect()
}

fn detect_missing_bills(account: &Account, today: Date, cutoff_date: Date) -> Vec<MissingBill> {
    // Get transactions from last month and current month
    let last_month_date = get_last_month(today);
    let last_month_txns = get_transactions_for_month(account, last_month_date);
    let current_month_txns = get_transactions_for_month(account, today);

    // For each transaction from last month, check if there's a corresponding one this month
    let mut missing_bills = Vec::new();

    for (position, last_month_txn) in last_month_txns.iter().enumerate() {
        // Check if current month has a transaction at this position
        if position >= current_month_txns.len() {
            // Missing transaction at this position
            let expected_date = calculate_expected_date(last_month_txn.date(), today);

            // Only include if:
            // 1. Overdue (expected date is in the past or today)
            // 2. OR upcoming within 2 days
            if expected_date <= cutoff_date {
                missing_bills.push(MissingBill {
                    expected_date,
                    reference_transaction: last_month_txn.clone(),
                });
            }
        }
    }

    missing_bills
}

fn get_last_month(date: Date) -> Date {
    let year = date.year();
    let month = date.month();
    let day = date.day();

    let (prev_year, prev_month) = if month == Month::January {
        (year - 1, Month::December)
    } else {
        (year, month.previous())
    };

    // Use the same day, or adjust if the previous month has fewer days
    let max_day = days_in_month(prev_year, prev_month);
    let adjusted_day = day.min(max_day);

    Date::from_calendar_date(prev_year, prev_month, adjusted_day)
        .unwrap_or(date)
}

fn get_transactions_for_month(account: &Account, date: Date) -> Vec<Transaction> {
    let mut txns: Vec<Transaction> = account
        .transactions()
        .iter()
        .filter(|txn| {
            txn.date().year() == date.year() && txn.date().month() == date.month()
        })
        .cloned()
        .collect();

    // Sort by date to maintain position order
    txns.sort_by_key(|txn| txn.date());
    txns
}

fn calculate_expected_date(last_month_date: Date, current_month_date: Date) -> Date {
    let year = current_month_date.year();
    let month = current_month_date.month();
    let day = last_month_date.day();

    // Adjust day if current month has fewer days
    let max_day = days_in_month(year, month);
    let adjusted_day = day.min(max_day);

    Date::from_calendar_date(year, month, adjusted_day)
        .unwrap_or(current_month_date)
}

fn days_in_month(year: i32, month: Month) -> u8 {
    match month {
        Month::January | Month::March | Month::May | Month::July
        | Month::August | Month::October | Month::December => 31,
        Month::April | Month::June | Month::September | Month::November => 30,
        Month::February => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Money;
    use time::macros::date;

    #[test]
    fn test_detect_missing_bills_simple() {
        let mut account = Account::new("Test Credit Card".to_string(), AccountKind::Billable);

        // Add transactions for last month (November)
        account.add_transaction(Transaction::new(date!(2024 - 11 - 05), Money::new(5000)));
        account.add_transaction(Transaction::new(date!(2024 - 11 - 15), Money::new(10000)));
        account.add_transaction(Transaction::new(date!(2024 - 11 - 25), Money::new(7500)));

        // Add only one transaction for current month (December)
        account.add_transaction(Transaction::new(date!(2024 - 12 - 03), Money::new(5000)));

        // Simulate today being December 16, 2024
        let today = date!(2024 - 12 - 16);
        let cutoff = date!(2024 - 12 - 18);

        let missing = detect_missing_bills(&account, today, cutoff);

        // Should detect 2 missing bills (for Dec 15 and Dec 25, but Dec 25 is outside window)
        assert_eq!(missing.len(), 1); // Only Dec 15 within window
        assert_eq!(missing[0].expected_date, date!(2024 - 12 - 15));
    }

    #[test]
    fn test_month_with_fewer_days() {
        // Test January 31 -> February 28/29
        let jan_date = date!(2024 - 01 - 31);
        let feb_date = date!(2024 - 02 - 15);

        let expected = calculate_expected_date(jan_date, feb_date);
        assert_eq!(expected, date!(2024 - 02 - 29)); // 2024 is leap year
    }
}
