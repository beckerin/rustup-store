use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::*;

/// Stand-in for a page that is not built yet: its title and "under construction".
pub struct PlaceholderPage {
    title: SharedString,
}

impl PlaceholderPage {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

impl Render for PlaceholderPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .size_full()
            .p_6()
            .gap_2()
            .child(
                div()
                    .text_2xl()
                    .font_semibold()
                    .text_color(cx.theme().foreground)
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child("Em construção"),
            )
    }
}
