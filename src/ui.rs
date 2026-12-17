//! #######################################################
//! #                                                     #
//! #                                                     #
//! # Login screen: mobile-width form, centered on desktop #
//! #                                                     #
//! #######################################################

use gpui_kit::component::{
    ActiveTheme, Sizable, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputContentType, InputState},
};
use gpui_kit::*;

/// Width of a typical phone screen. The form never grows past it, so on a
/// desktop window it stays this wide and sits in the middle.
const MOBILE_WIDTH: f32 = 400.;

struct LoginView {
    email: Entity<InputState>,
    password: Entity<InputState>,
}

impl LoginView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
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
        let email = self.email.clone();

        // Full-window background that centers the form both ways.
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
                    // Title: 48px in a decorative script font (falls back if not installed).
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .text_size(px(48.))
                            .font_family("Snell Roundhand")
                            .text_color(cx.theme().foreground)
                            .child("Beckerin Store"),
                    )
                    // Email, password and button, 4pt apart, all full width.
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
                                    .on_click(move |_, _, cx| {
                                        // Placeholder for the real sign-in; never log the password.
                                        println!("Login: {}", email.read(cx).value());
                                    }),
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

pub fn run() {
    application()
        // Icons used by the components; without it they render blank.
        .with_assets(gpui_kit::assets::Assets)
        // Quit when the window is closed (on macOS the default keeps the app running).
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);

            // Desktop-sized window, so the mobile-width form shows centered.
            let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    // Narrowest window still fits the form (mobile layout).
                    window_min_size: Some(size(px(360.), px(480.))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| LoginView::new(window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
