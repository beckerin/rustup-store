---
name: gpui-kit
description: Write and fix Rust desktop UI code with gpui-kit (the one-crate facade over GPUI, gpui-component and gpui-base), looking up exact signatures in docs.rs rustdoc JSON instead of guessing. Use this whenever the task touches gpui_kit, gpui, gpui-component, gpui-base, GPUI windows, Render/IntoElement views, div() layouts (flex, v_flex/h_flex, gap, padding), components like Button, Input, Dialog, Table, Sidebar, themes or assets, or when a GPUI build fails with E0599/E0061/E0593-style API mismatches, even if the user only says "the UI", "the window" or "ui.rs".
---

# gpui-kit

GPUI's API moves fast and changes between releases (`Application::new()` disappeared in 0.3, `flex_grow()` started taking an `f32`, `on_window_closed` gained a `WindowId` argument). Code written from memory usually fails to compile. So the working rule here is: **look up the real signature for the exact version in `Cargo.lock` before you write a call you are not sure of.** The bundled script makes that cheap.

## Where each name comes from

`gpui-kit` re-exports everything, so a project lists only `gpui-kit` in `Cargo.toml`. Adding `gpui` or `gpui_platform` separately is redundant: the kit pins them (`gpui = "=0.3.0"` for kit 1.0.0).

| You write | Comes from crate (docs.rs name) | Notes |
|---|---|---|
| `gpui_kit::*` (`div`, `px`, `App`, `Window`, `Render`, `Styled`, `QuitMode`, ...) | `gpui` | core: elements, styling, windows, entities |
| `gpui_kit::application()` | `gpui_platform` | native backend; opens the platform |
| `gpui_kit::component::*` (`button::Button`, `input`, `dialog`, `table`, theme) | `gpui-component` | styled components |
| `gpui_kit::base` (`StyledExt`, `Root`, `v_flex`, `h_flex`) | `gpui-base` | also re-exported through `component` |
| `gpui_kit::assets::Assets` | `gpui-kit-assets` | icons the components draw |
| `gpui_kit::{init, open_window, actions!}` | `gpui-kit` | the facade's own helpers |

When `search` finds nothing in `gpui-component`, try `gpui-base` (many component traits such as `StyledExt` live there and are only re-exported) and then `gpui`.

## Looking up the API

`scripts/rdj.py` downloads a crate's rustdoc JSON from `https://docs.rs/crate/<crate>/<version>/json`, caches it in `~/.cache/rustdoc-json/`, and prints just the part you ask for. These files are large (gpui-component is about 25 MB), so never read them directly: query them. Run it from the project root so it picks the version from `Cargo.lock` (pass `--version` to override). It needs Python 3.14+ or the `zstd` command.

```sh
S=.claude/skills/gpui-kit/scripts/rdj.py

python3 $S search gpui-component button --kind struct    # find types by path
python3 $S show   gpui-component Button                  # docs, methods, trait impls
python3 $S search gpui-component primary --methods       # which type/trait has a method
python3 $S show   gpui-base StyledExt                    # all methods of a trait
python3 $S show   gpui open_window                       # a function's signature
python3 $S show   gpui-kit open_window                   # the facade's helpers
```

How to read `show` output:
- **methods**: inherent methods, callable directly.
- **trait impls**: methods that only work after the trait is imported. `provided:` lists default methods you also get. This is how you find out, for example, that `.primary()` on `Button` needs `ButtonVariants` in scope and `.v_flex()` needs `StyledExt`.
- Blanket and auto-trait impls (`Send`, `Into`, ...) are hidden; add `--all-traits` to see them.

For whole patterns (app setup, focus, actions, lists, async), the crate's own examples beat signatures. After the first `cargo build` they are on disk:

```
~/.cargo/registry/src/*/gpui-<ver>/examples/          # hello_world.rs, input.rs, scrollable.rs, on_window_close_quit.rs, ...
~/.cargo/registry/src/*/gpui-kit-<ver>/README.md        # kit setup
~/.cargo/registry/src/*/gpui-component-<ver>/src/<component>/
```

## App skeleton (gpui-kit 1.0)

Verified against gpui-kit 1.0.0 / gpui 0.3.0. If the version in `Cargo.lock` is different, check each call with the script first.

```rust
use gpui_kit::component::{
    StyledExt,                          // .v_flex() / .h_flex()
    button::{Button, ButtonVariants},   // ButtonVariants gives .primary(), .danger(), ...
};
use gpui_kit::*;

struct MyView;

impl Render for MyView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .gap_2()
            .items_center()
            .child("Hello")
            .child(Button::new("ok").primary().label("OK").on_click(|_, _, _| {}))
    }
}

pub fn run() {
    application()
        .with_assets(gpui_kit::assets::Assets)        // otherwise component icons render blank
        .with_quit_mode(QuitMode::LastWindowClosed)   // macOS default keeps the app alive
        .run(|cx: &mut App| {
            gpui_kit::init(cx);                       // theme + components; before any window
            let bounds = Bounds::centered(None, size(px(600.), px(400.)), cx);
            gpui_kit::open_window(                    // wraps the view in Root
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| MyView),
            )
            .detach_and_log_err(cx);                  // returns a Task, not a Result
            cx.activate(true);
        });
}
```

## Patterns for app structure

Used in this project (`src/state/`, `src/ui/components/`); follow them when adding screens so the app stays consistent.

- **State = entities in a `Global`.** Each piece (`AuthState`, `NavState`) is an `Entity<T>`; an `AppState` struct holds the handles and `impl Global for AppState {}`. `AppState::init(cx)` creates them, wires rules between them and calls `cx.set_global`. Accessors take `&App` and return a clone of the handle: `AppState::auth(cx)`. Views never keep their own copy of that state.
- **Views `observe`, rules `subscribe`.** A view re-renders with `cx.observe(&entity, |_, _, cx| cx.notify())` (the model calls `cx.notify()` after changing). Logic that reacts to something that happened uses `impl EventEmitter<Event> for Model {}`, `cx.emit(..)` in the model and `cx.subscribe(&entity, |..| ..)` in the listener. Keep `Subscription`s in a field (`_subscriptions: Vec<Subscription>`): dropping one cancels it. App-lifetime rules in `init` use `.detach()`.
- **Stateless components** are `#[derive(IntoElement)]` structs with `impl RenderOnce` (`fn render(self, window: &mut Window, cx: &mut App)`), built from plain data (`NavButton::new(page, selected)`). The derive works through the kit. Compose children as `Vec<AnyElement>` via `.into_any_element()`.
- **Stateful components** are views (`impl Render`) that read state in `render` and observe it. A parent holds them as `Entity<V>` and renders them with `.child(entity.clone())`.
- **Routing:** `PageHost` keeps `Vec<(Page, AnyView)>` (`AnyView::from(entity)`) and renders the one for the current `Page`. New page = new `Page` variant + one route.
- **Click handlers** on a view's own elements use `cx.listener(|this, _, _, cx| ..)`; on stateless components there is no `this`, so the handler reads/updates the global state instead (`AppState::nav(cx).update(cx, |nav, cx| nav.go(page, cx))`).
- **Images:** `img(path_buf).w_full().h(px(150.)).object_fit(ObjectFit::Cover)` (`object_fit` is on the `StyledImage` trait, already in `gpui_kit::*`). `application()` has no HTTP client, so URLs do not load without adding one; use local files and check that they exist once, in the model, instead of on every frame.
- **Icons outside `IconName`:** `Icon::empty().path("icons/<name>.svg").small().text_color(..)`. The default `assets::Assets` bundle has about 100 icons; `assets::AllAssets` embeds the full Lucide set (`newspaper`, `arrow-up-right`, ...). Browse names in `gpui-kit-assets-<ver>/assets/icons/`.
- **Grid:** `div().grid().grid_cols(3).gap_4()`; items stretch to equal row height. **Breakpoints:** read `window.viewport_size().width` in `render` (views re-render every frame, so resizes are picked up) and compare with `px(..)`; `CardGrid::new(1).from_width(768., 2).from_width(1368., 3)` does this. `container_query` measures its parent instead, but it fills 100% of the parent's height, which is awkward inside a scrolling column. Wrap long pages in `div().id("..").overflow_y_scroll()` (needs an id: it is `StatefulInteractiveElement`).
- Events carry no payload when the listener can read the new state from the model: payload fields that are never read trigger `dead_code` warnings, and this project builds with `-D warnings`.

## Pitfalls seen in practice

Each of these compiled badly or crashed in this project. Check for them in code you write or review.

- **No `gpui_kit::init(cx)`**: components read the global theme, so the app panics when the first component renders.
- **`cx.open_window` instead of `gpui_kit::open_window`**: the view is missing the `Root` wrapper that dialogs, notifications and focus handling rely on.
- **`Application::new()`**: gone in gpui 0.3. Use `gpui_kit::application()`.
- **`.expect()` / `?` on `open_window`**: it returns a `Task<Result<..>>`. Use `.detach_and_log_err(cx)`, or `.await` it in async code.
- **`flex_grow()` with no argument**: it takes an `f32`. Use `.flex_1()` or `.flex_grow_1()` for "fill the remaining space".
- **`on_window_closed(|cx| ..)`**: the closure takes `(cx, window_id)`. To quit on close, prefer `.with_quit_mode(QuitMode::LastWindowClosed)`.
- **Method not found on a component** (`.primary()`, `.v_flex()`, `.small()`, `.disabled()`): the trait isn't imported. Run `show` on the type and import the trait listed under trait impls (`ButtonVariants`, `StyledExt`, `Sizable`, `Disableable`, ...).
- **`use gpui_kit::*` plus `use gpui_kit::component::*`**: two globs that both export names such as `Size` (a gpui struct and a component enum). Using one of those names is a compile error. Import component items by name.
- **Listing `gpui` / `gpui_platform` next to `gpui-kit`**: redundant, and it drifts from the version the kit pins.
- **Unused imports left behind after edits**: `cargo clippy -- -D warnings` turns them into errors.

## Building and CI

- macOS needs full Xcode (for the `metal` shader compiler), not only the Command Line Tools. The first build takes several minutes.
- Linux needs system libraries (Vulkan, X11/Wayland, fontconfig) before GPUI compiles. A `macos-latest` GitHub runner avoids that.
- To confirm a change compiles, `cargo check` is enough and much faster than a full build. Follow the project's preferences on whether you run commands yourself or hand them to the user.
