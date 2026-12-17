//! Application-wide state, stored as a GPUI global.
//!
//! Each piece of state is an entity. Views never keep a copy: they read it at
//! render time and `observe` it, so they re-render when it changes. Rules that
//! connect pieces of state (e.g. auth -> navigation) live here, as subscriptions.

mod auth;
mod nav;
mod updates;

use gpui_kit::*;

pub use auth::{AuthEvent, AuthState, User};
pub use nav::{NavState, Page};
pub use updates::{Post, UpdatesState};

pub struct AppState {
    auth: Entity<AuthState>,
    nav: Entity<NavState>,
    updates: Entity<UpdatesState>,
}

impl Global for AppState {}

impl AppState {
    /// Creates the state and wires the rules between its parts.
    /// Call once at startup, before any window opens.
    pub fn init(cx: &mut App) {
        let auth = cx.new(|_| AuthState::default());
        let nav = cx.new(|_| NavState::default());
        let updates = cx.new(|_| UpdatesState::default());

        // Rule: signing in or out always lands on the first page.
        // Detached because it lives as long as the app.
        cx.subscribe(&auth, {
            let nav = nav.clone();
            move |_auth, _event: &AuthEvent, cx| {
                nav.update(cx, |nav, cx| nav.go(Page::Updates, cx));
            }
        })
        .detach();

        cx.set_global(AppState { auth, nav, updates });
    }

    /// Handle to the auth state, to read it, observe it or call `login`/`logout`.
    pub fn auth(cx: &App) -> Entity<AuthState> {
        cx.global::<Self>().auth.clone()
    }

    /// Handle to the navigation state, to read it, observe it or call `go`.
    pub fn nav(cx: &App) -> Entity<NavState> {
        cx.global::<Self>().nav.clone()
    }

    /// Handle to the update posts, to read them or observe them.
    pub fn updates(cx: &App) -> Entity<UpdatesState> {
        cx.global::<Self>().updates.clone()
    }
}
