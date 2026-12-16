//! #######################################################
//! #                                                     #
//! #                                                     #
//! # Minimal gpui-kit example: a centered column with a label and a primary button.                                                    #
//! #                                                     #
//! #######################################################

use gpui_kit::component::{
    StyledExt,
    button::{Button, ButtonVariants},
};
use gpui_kit::*;

struct LayoutDemo;

impl Render for LayoutDemo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .gap_2()
            .items_center()
            .child("Hello World!")
            .child(
                Button::new("ok")
                    .primary()
                    .label("Let's go")
                    .on_click(|_, _, _| println!("Clicked!")),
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

            let bounds = Bounds::centered(None, size(px(600.), px(400.)), cx);

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                |_window, cx| cx.new(|_cx| LayoutDemo),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
