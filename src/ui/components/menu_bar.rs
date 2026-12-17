use gpui_kit::*;

use super::{nav_button::NavButton, top_bar::TopBar, user_area::UserArea};
use crate::state::{AppState, Page};

/// Top menu: one button per page on the left, the account area on the right.
/// Observes navigation to keep the current item highlighted.
pub struct MenuBar {
    user_area: Entity<UserArea>,
    _subscription: Subscription,
}

impl MenuBar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let user_area = cx.new(UserArea::new);
        let nav = AppState::nav(cx);
        let subscription = cx.observe(&nav, |_, _, cx| cx.notify());
        Self {
            user_area,
            _subscription: subscription,
        }
    }
}

impl Render for MenuBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = AppState::nav(cx).read(cx).page();

        let mut bar = TopBar::new();
        for page in Page::MENU {
            bar = bar.left(NavButton::new(page, page == current));
        }

        bar.right(self.user_area.clone())
    }
}
