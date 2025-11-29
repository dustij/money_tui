use crate::models::{Account, AccountKind, Money, Transaction};
use std::collections::HashMap;
use time::macros::format_description;

#[derive(Debug)]
pub struct ImportResult {
    pub accounts: Vec<Account>,
    pub errors: Vec<String>,
}

pub fn import_from_csv(file_path: &str) -> Result<ImportResult, String> {
    let mut reader = csv::Reader::from_path(file_path)
        .map_err(|e| format!("Failed to open CSV file: {}", e))?;

    let mut account_map: HashMap<String, (AccountKind, Vec<Transaction>)> = HashMap::new();
    let mut errors = Vec::new();
    let date_format = format_description!("[year]-[month]-[day]");

    for (line_num, result) in reader.records().enumerate() {
        let line = line_num + 2; // +2 because line 1 is header, and we're 0-indexed

        let record = match result {
            Ok(r) => r,
            Err(e) => {
                errors.push(format!("Line {}: Failed to read record: {}", line, e));
                continue;
            }
        };

        if record.len() < 4 {
            errors.push(format!("Line {}: Expected 4 columns, found {}", line, record.len()));
            continue;
        }

        let account_name = record[0].trim().to_string();
        let type_str = record[1].trim();
        let date_str = record[2].trim();
        let amount_str = record[3].trim();

        // Validate account name
        if account_name.is_empty() {
            errors.push(format!("Line {}: Account name cannot be empty", line));
            continue;
        }

        // Parse account type
        let account_kind = match type_str.to_uppercase().as_str() {
            "BILLABLE" => AccountKind::Billable,
            "LEDGER" => AccountKind::Ledger,
            _ => {
                errors.push(format!("Line {}: Invalid account type '{}'. Must be BILLABLE or LEDGER", line, type_str));
                continue;
            }
        };

        // Parse date
        let date = match time::Date::parse(date_str, &date_format) {
            Ok(d) => d,
            Err(e) => {
                errors.push(format!("Line {}: Invalid date '{}': {}", line, date_str, e));
                continue;
            }
        };

        // Parse amount (convert dollars to cents)
        let amount_cents: i64 = if amount_str.contains('.') {
            let parts: Vec<&str> = amount_str.split('.').collect();
            if parts.len() != 2 {
                errors.push(format!("Line {}: Invalid amount format '{}'", line, amount_str));
                continue;
            }

            let dollars: i64 = match parts[0].parse() {
                Ok(d) => d,
                Err(e) => {
                    errors.push(format!("Line {}: Invalid dollar amount '{}': {}", line, parts[0], e));
                    continue;
                }
            };

            if dollars < 0 {
                errors.push(format!("Line {}: Amount must be positive, got {}", line, dollars));
                continue;
            }

            let cents_str = parts[1];
            if cents_str.len() > 2 {
                errors.push(format!("Line {}: Too many decimal places in '{}'", line, amount_str));
                continue;
            }

            // Pad cents if needed (e.g., "1.5" -> "1.50")
            let cents_padded = if cents_str.len() == 1 {
                format!("{}0", cents_str)
            } else {
                cents_str.to_string()
            };

            let cents: i64 = match cents_padded.parse() {
                Ok(c) => c,
                Err(e) => {
                    errors.push(format!("Line {}: Invalid cents amount '{}': {}", line, cents_str, e));
                    continue;
                }
            };

            dollars * 100 + cents
        } else {
            // No decimal point - whole dollars
            let dollars: i64 = match amount_str.parse() {
                Ok(d) => d,
                Err(e) => {
                    errors.push(format!("Line {}: Invalid amount '{}': {}", line, amount_str, e));
                    continue;
                }
            };

            if dollars < 0 {
                errors.push(format!("Line {}: Amount must be positive, got {}", line, dollars));
                continue;
            }

            dollars * 100
        };

        let transaction = Transaction::new(date, Money::new(amount_cents));

        // Group by account
        account_map
            .entry(account_name.clone())
            .and_modify(|(existing_kind, txns)| {
                // Verify account type is consistent
                if existing_kind != &account_kind {
                    errors.push(format!(
                        "Line {}: Account '{}' has inconsistent type. Previously {:?}, now {:?}",
                        line, account_name, existing_kind, account_kind
                    ));
                } else {
                    txns.push(transaction.clone());
                }
            })
            .or_insert((account_kind, vec![transaction]));
    }

    // Convert HashMap to Vec<Account>
    let accounts: Vec<Account> = account_map
        .into_iter()
        .map(|(name, (kind, transactions))| {
            let mut account = Account::new(name, kind);
            for txn in transactions {
                account.add_transaction(txn);
            }
            account
        })
        .collect();

    Ok(ImportResult { accounts, errors })
}
