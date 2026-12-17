use gpui_kit::component::ActiveTheme;
use gpui_kit::*;

/// Large title, 48px, in a decorative script font (falls back if it is not installed).
#[derive(IntoElement)]
pub struct BrandTitle {
    text: SharedString,
}

impl BrandTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for BrandTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .justify_center()
            .text_size(px(48.))
            .font_family("Snell Roundhand")
            .text_color(cx.theme().foreground)
            .child(self.text)
    }
}
