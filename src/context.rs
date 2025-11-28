use std::{cell::Cell, collections::BTreeSet, ptr, sync::{Mutex, OnceLock}};

use crate::{history::MutationHistory, models::Account, notifications::AccountNotification, screens::Screen};

#[derive(Debug)]
pub struct AppData {
    pub accounts: BTreeSet<Account>,
    pub history: MutationHistory,
    pub notifications: Vec<AccountNotification>,
}

impl AppData {
    pub fn with_test_data() -> Self {
        use crate::models::{AccountKind, Money, Transaction};
        use time::macros::date;

        let mut checking = Account::new("Checking Account".to_string(), AccountKind::Ledger);
        checking.add_transaction(Transaction::new(date!(2025 - 01 - 15), Money::new(150000)));
        checking.add_transaction(Transaction::new(date!(2025 - 01 - 20), Money::new(2550)));
        checking.add_transaction(Transaction::new(date!(2025 - 01 - 25), Money::new(5000)));

        let mut savings = Account::new("Savings Account".to_string(), AccountKind::Ledger);
        savings.add_transaction(Transaction::new(date!(2025 - 01 - 10), Money::new(500000)));
        savings.add_transaction(Transaction::new(date!(2025 - 01 - 15), Money::new(100000)));

        let mut credit = Account::new("Credit Card".to_string(), AccountKind::Billable);
        credit.add_transaction(Transaction::new(date!(2025 - 01 - 18), Money::new(7500)));
        credit.add_transaction(Transaction::new(date!(2025 - 01 - 22), Money::new(1200)));
        credit.add_transaction(Transaction::new(date!(2025 - 01 - 28), Money::new(4350)));

        let mut accounts = BTreeSet::new();
        accounts.insert(checking);
        accounts.insert(savings);
        accounts.insert(credit);

        let accounts_vec: Vec<_> = accounts.iter().cloned().collect();
        let notifications = crate::notifications::detect_notifications(&accounts_vec);

        Self {
            accounts,
            history: MutationHistory::new(),
            notifications,
        }
    }

    pub fn refresh_notifications(&mut self) {
        let accounts_vec: Vec<_> = self.accounts.iter().cloned().collect();
        self.notifications = crate::notifications::detect_notifications(&accounts_vec);
    }
}

#[derive(Debug)]
pub struct AppState {
    pub running: bool,
    pub screen: Screen,
    pub data: AppData,
}

static APP_STATE: OnceLock<Mutex<AppState>> = OnceLock::new();
thread_local! {
    // Holds a pointer to the currently borrowed AppState while inside `with_state`
    // so nested calls like `set_screen` can mutate without deadlocking on the mutex.
    static STATE_PTR: Cell<*mut AppState> = Cell::new(ptr::null_mut());
}

pub fn provide_app_state(initial_state: AppState) {
    // Only set once; subsequent calls are ignored to avoid panics in tests or re-entry.
    let _ = APP_STATE.set(Mutex::new(initial_state));
}

pub fn with_state<R>(f: impl FnOnce(&mut AppState) -> R) -> R {
    let mut state = APP_STATE
        .get()
        .expect("App state not initialized; call provide_app_state in App::new")
        .lock()
        .expect("App state mutex poisoned");
    STATE_PTR.with(|cell| cell.set(&mut *state));
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            STATE_PTR.with(|cell| cell.set(ptr::null_mut()));
        }
    }
    let _reset = Reset;
    f(&mut state)
}

pub fn set_screen(screen: Screen) {
    if let Some(state) = STATE_PTR.with(|cell| {
        let ptr = cell.get();
        (!ptr.is_null()).then(|| unsafe { &mut *ptr })
    }) {
        state.screen = screen;
        return;
    }
    with_state(|state| state.screen = screen);
}

pub fn stop_app() {
    if let Some(state) = STATE_PTR.with(|cell| {
        let ptr = cell.get();
        (!ptr.is_null()).then(|| unsafe { &mut *ptr })
    }) {
        state.running = false;
        return;
    }
    with_state(|state| state.running = false);
}

// Account management functions
pub fn get_accounts() -> Vec<Account> {
    with_state(|state| state.data.accounts.iter().cloned().collect())
}

pub fn add_account(account: Account) {
    with_state(|state| {
        state.data.accounts.insert(account);
    });
}

pub fn remove_account(account: &Account) -> bool {
    with_state(|state| state.data.accounts.remove(account))
}

pub fn get_account_by_name(name: &str) -> Option<Account> {
    with_state(|state| {
        state
            .data
            .accounts
            .iter()
            .find(|a| a.name() == name)
            .cloned()
    })
}

pub fn update_account<F>(name: &str, f: F) -> bool
where
    F: FnOnce(&mut Account),
{
    with_state(|state| {
        if let Some(mut account) = state
            .data
            .accounts
            .iter()
            .find(|a| a.name() == name)
            .cloned()
        {
            state.data.accounts.remove(&account);
            f(&mut account);
            state.data.accounts.insert(account);
            true
        } else {
            false
        }
    })
}
