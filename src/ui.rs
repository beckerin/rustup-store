//! Window setup and the app shell. The app state lives in `crate::state`;
//! the reusable pieces in `components`, the full pages in `pages`.

mod components;
mod pages;
mod shell;

use gpui_kit::*;

use crate::state::AppState;
use shell::AppShell;

pub fn run() {
    application()
        // Icons used by the components; without it they render blank. The full
        // catalog, because pages use icons that are not in the default bundle
        // (e.g. `icons/newspaper.svg`).
        .with_assets(gpui_kit::assets::AllAssets)
        // Quit when the window is closed (on macOS the default keeps the app running).
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            // Before any window, so every view finds the state when it is built.
            AppState::init(cx);

            let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    // Narrowest window that still fits the menu.
                    window_min_size: Some(size(px(720.), px(480.))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| AppShell::new(window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
