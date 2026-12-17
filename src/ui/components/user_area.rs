use gpui_kit::component::{
    ActiveTheme, StyledExt,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

use super::nav_button::NavButton;
use crate::state::{AppState, Page};

/// Right side of the top bar. Signed out: a Login button. Signed in: the user's
/// name and a sign-out button. Observes auth (what to show) and navigation
/// (whether Login is the current page).
pub struct UserArea {
    _subscriptions: Vec<Subscription>,
}

impl UserArea {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let auth = AppState::auth(cx);
        let nav = AppState::nav(cx);
        Self {
            _subscriptions: vec![
                cx.observe(&auth, |_, _, cx| cx.notify()),
                cx.observe(&nav, |_, _, cx| cx.notify()),
            ],
        }
    }
}

impl Render for UserArea {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let user = AppState::auth(cx).read(cx).user().cloned();

        match user {
            Some(user) => div()
                .h_flex()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(user.name),
                )
                .child(
                    Button::new("logout")
                        .ghost()
                        .label("Sair")
                        .on_click(|_, _, cx| {
                            let auth = AppState::auth(cx);
                            auth.update(cx, |auth, cx| auth.logout(cx));
                        }),
                )
                .into_any_element(),
            None => {
                let on_login_page = AppState::nav(cx).read(cx).page() == Page::Login;
                NavButton::new(Page::Login, on_login_page).into_any_element()
            }
        }
    }
}
