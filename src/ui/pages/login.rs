//! Login page: mobile-width form, centered on desktop.

use gpui_kit::component::{
    ActiveTheme, Sizable, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputContentType, InputState},
};
use gpui_kit::*;

use crate::state::{AppState, User};
use crate::ui::components::BrandTitle;

/// Width of a typical phone screen. The form never grows past it, so on a
/// desktop window it stays this wide and sits in the middle.
const MOBILE_WIDTH: f32 = 400.;

pub struct LoginView {
    email: Entity<InputState>,
    password: Entity<InputState>,
}

impl LoginView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let email = cx.new(|cx| InputState::new(window, cx).placeholder("Email"));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Senha")
                .masked(true)
        });
        Self { email, password }
    }
}

impl Render for LoginView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Full-area background that centers the form both ways.
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .bg(cx.theme().background)
            .child(
                // The form: fills the width on small windows, capped at mobile width.
                div()
                    .v_flex()
                    .w_full()
                    .max_w(px(MOBILE_WIDTH))
                    .gap_6()
                    .child(BrandTitle::new("Beckerin Store"))
                    // Email, password and button, all full width.
                    .child(
                        div()
                            .v_flex()
                            .gap_3()
                            .child(
                                Input::new(&self.email)
                                    .content_type(InputContentType::EmailAddress)
                                    .w_full(),
                            )
                            .child(
                                Input::new(&self.password)
                                    .content_type(InputContentType::Password)
                                    .mask_toggle()
                                    .w_full(),
                            )
                            .child(
                                Button::new("login")
                                    .primary()
                                    .label("Entrar")
                                    .w_full()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        // Placeholder sign-in: any non-empty email is accepted.
                                        // The password is never read or logged.
                                        let email = this.email.read(cx).value();
                                        let name = email.trim();
                                        if name.is_empty() {
                                            return;
                                        }
                                        let user = User::new(name.to_string());
                                        let auth = AppState::auth(cx);
                                        auth.update(cx, |auth, cx| auth.login(user, cx));
                                    })),
                            ),
                    )
                    // Caption: sign in or create an account.
                    .child(
                        div()
                            .h_flex()
                            .justify_center()
                            .gap_1()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(
                                Button::new("sign-in")
                                    .link()
                                    .small()
                                    .label("Faça login")
                                    .on_click(|_, _, _| println!("Faça login")),
                            )
                            .child(" ou ")
                            .child(
                                Button::new("sign-up")
                                    .link()
                                    .small()
                                    .label("crie uma conta")
                                    .on_click(|_, _, _| println!("Criar conta")),
                            ),
                    ),
            )
    }
}
