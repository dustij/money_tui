use std::{cell::Cell, collections::BTreeSet, ptr, sync::{Mutex, OnceLock}};

use crate::{history::MutationHistory, models::Account, notifications::AccountNotification, screens::Screen};

#[derive(Debug)]
pub struct AppData {
    pub accounts: BTreeSet<Account>,
    pub history: MutationHistory,
    pub notifications: Vec<AccountNotification>,
    modified: bool,  // Track if data changed during session
}

impl AppData {
    pub fn new() -> Self {
        Self {
            accounts: BTreeSet::new(),
            history: MutationHistory::new(),
            notifications: Vec::new(),
            modified: false,
        }
    }

    pub fn mark_modified(&mut self) {
        self.modified = true;
    }

    pub fn is_modified(&self) -> bool {
        self.modified
    }

    pub fn reset_modified(&mut self) {
        self.modified = false;
    }

    pub fn refresh_notifications(&mut self) {
        let accounts_vec: Vec<_> = self.accounts.iter().cloned().collect();
        self.notifications = crate::notifications::detect_notifications(&accounts_vec);
    }

    pub fn import_from_csv(&mut self, file_path: &str) -> Result<Vec<String>, String> {
        use crate::history::{Mutation, MutationKind};

        let import_result = crate::import::import_from_csv(file_path)?;

        let mut warnings = import_result.errors.clone();
        let mut accounts_added = 0;
        let mut transactions_added = 0;

        for account in import_result.accounts {
            let txn_count = account.transactions().len();
            let account_name = account.name().to_string();

            // Check if account already exists
            if self.accounts.iter().any(|a| a.name() == account_name) {
                warnings.push(format!("Account '{}' already exists, skipping", account_name));
                continue;
            }

            self.accounts.insert(account);
            accounts_added += 1;
            transactions_added += txn_count;

            // Record mutation
            self.history.add(Mutation::new(MutationKind::AccountAdded {
                name: account_name,
            }));
        }

        // Refresh notifications after import
        self.refresh_notifications();

        // Add summary to warnings
        if accounts_added > 0 {
            self.mark_modified();
            warnings.insert(0, format!("Successfully imported {} accounts with {} transactions", accounts_added, transactions_added));
        } else {
            warnings.insert(0, "No new accounts imported".to_string());
        }

        Ok(warnings)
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
        state.data.mark_modified();
    });
}

pub fn remove_account(account: &Account) -> bool {
    with_state(|state| {
        let removed = state.data.accounts.remove(account);
        if removed {
            state.data.mark_modified();
        }
        removed
    })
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
            state.data.mark_modified();
            true
        } else {
            false
        }
    })
}
