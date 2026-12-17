use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt};
use gpui_kit::*;

use super::{ACCENT, SERIF};

/// Heading of a section: an accent-colored icon and a serif title.
/// `icon` is the path of an SVG in the app's assets (e.g. `icons/newspaper.svg`).
#[derive(IntoElement)]
pub struct SectionTitle {
    icon: SharedString,
    text: SharedString,
}

impl SectionTitle {
    pub fn new(icon: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            icon: icon.into(),
            text: text.into(),
        }
    }
}

impl RenderOnce for SectionTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = cx.theme().foreground;

        div()
            .h_flex()
            .gap_3()
            .child(
                Icon::empty()
                    .path(self.icon)
                    .small()
                    .text_color(rgb(ACCENT)),
            )
            .child(
                div()
                    .font_family(SERIF)
                    .text_2xl()
                    .text_color(foreground)
                    .child(self.text),
            )
    }
}
