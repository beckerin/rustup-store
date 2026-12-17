//! Authentication state. A model (GPUI entity): views observe it to re-render,
//! and other parts of the app subscribe to its events to react to login/logout.

use gpui_kit::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    pub name: SharedString,
}

impl User {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self { name: name.into() }
    }
}

/// Emitted after the session changes. Read the new state from [`AuthState`].
#[derive(Clone, Copy, Debug)]
pub enum AuthEvent {
    LoggedIn,
    LoggedOut,
}

#[derive(Default)]
pub struct AuthState {
    user: Option<User>,
}

impl EventEmitter<AuthEvent> for AuthState {}

impl AuthState {
    /// The signed-in user, or `None` when signed out.
    pub fn user(&self) -> Option<&User> {
        self.user.as_ref()
    }

    /// Single place to replace with a real sign-in (server call, token storage, ...).
    pub fn login(&mut self, user: User, cx: &mut Context<Self>) {
        self.user = Some(user);
        cx.emit(AuthEvent::LoggedIn);
        cx.notify();
    }

    pub fn logout(&mut self, cx: &mut Context<Self>) {
        if self.user.take().is_some() {
            cx.emit(AuthEvent::LoggedOut);
            cx.notify();
        }
    }
}
