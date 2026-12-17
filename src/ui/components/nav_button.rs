use gpui_kit::component::{
    Selectable,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

use crate::state::{AppState, Page};

/// Ghost button that navigates to a page. `selected` highlights the current one;
/// the parent decides it, because the parent already observes the navigation state.
#[derive(IntoElement)]
pub struct NavButton {
    page: Page,
    selected: bool,
}

impl NavButton {
    pub fn new(page: Page, selected: bool) -> Self {
        Self { page, selected }
    }
}

impl RenderOnce for NavButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let page = self.page;
        Button::new(page.label())
            .ghost()
            .label(page.label())
            .selected(self.selected)
            .on_click(move |_, _, cx| {
                let nav = AppState::nav(cx);
                nav.update(cx, |nav, cx| nav.go(page, cx));
            })
    }
}
