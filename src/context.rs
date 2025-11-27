use std::{cell::Cell, ptr, sync::{Mutex, OnceLock}};

use crate::screens::Screen;

#[derive(Debug)]
pub struct AppState {
    pub running: bool,
    pub screen: Screen,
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
