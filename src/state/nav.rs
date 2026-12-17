//! Navigation state: which page the child view area is showing.

use gpui_kit::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Updates,
    Marketplace,
    BossTimers,
    Ranking,
    Login,
}

impl Page {
    /// Pages shown as items in the top menu, in order.
    pub const MENU: [Page; 4] = [
        Page::Updates,
        Page::Marketplace,
        Page::BossTimers,
        Page::Ranking,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Page::Updates => "Atualizações",
            Page::Marketplace => "Marketplace",
            Page::BossTimers => "Boss Timers",
            Page::Ranking => "Ranking",
            Page::Login => "Login",
        }
    }
}

/// Emitted when the current page changes. Read the new page from [`NavState`].
#[derive(Clone, Copy, Debug)]
pub enum NavEvent {
    Changed,
}

#[derive(Default)]
pub struct NavState {
    page: Page,
}

impl EventEmitter<NavEvent> for NavState {}

impl NavState {
    pub fn page(&self) -> Page {
        self.page
    }

    pub fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            cx.emit(NavEvent::Changed);
            cx.notify();
        }
    }
}
