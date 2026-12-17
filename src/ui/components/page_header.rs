use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::*;

use super::SERIF;

/// Top of a page: a large serif title with a muted line under it.
#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    subtitle: SharedString,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
        }
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = cx.theme().foreground;
        let muted = cx.theme().muted_foreground;

        div()
            .v_flex()
            .gap_2()
            .child(
                div()
                    .font_family(SERIF)
                    .text_size(px(44.))
                    .text_color(foreground)
                    .child(self.title),
            )
            .child(div().text_color(muted).child(self.subtitle))
    }
}
