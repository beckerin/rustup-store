use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt};
use gpui_kit::*;

use super::{ACCENT, SERIF};
use crate::state::Post;

const BANNER_HEIGHT: f32 = 150.;

/// Card for an update post: banner with a category badge, then title, date and a
/// "Ler mais" link. The link is only visual for now.
#[derive(IntoElement)]
pub struct PostCard {
    post: Post,
}

impl PostCard {
    pub fn new(post: Post) -> Self {
        Self { post }
    }
}

/// Stable color for a post without a banner image, derived from its title.
fn fallback_color(title: &str) -> Hsla {
    let mut hash = 0u32;
    for byte in title.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    hsla((hash % 360) as f32 / 360., 0.45, 0.3, 1.)
}

impl RenderOnce for PostCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let post = self.post;
        let surface = cx.theme().popover;
        let border = cx.theme().border;
        let foreground = cx.theme().foreground;
        let muted = cx.theme().muted_foreground;

        let banner = match &post.banner {
            Some(path) => img(path.clone())
                .w_full()
                .h(px(BANNER_HEIGHT))
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => div()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h(px(BANNER_HEIGHT))
                .px_4()
                .bg(fallback_color(&post.title))
                .font_family(SERIF)
                .text_xl()
                .text_color(white())
                .child(post.title.clone())
                .into_any_element(),
        };

        let badge = div()
            .absolute()
            .top_3()
            .left_3()
            .h_flex()
            .gap_1()
            .px_3()
            .py_1()
            .rounded_full()
            .border_1()
            .border_color(rgb(ACCENT))
            .bg(rgba(0x000000b3))
            .text_xs()
            .text_color(rgb(ACCENT))
            .child(
                Icon::empty()
                    .path("icons/newspaper.svg")
                    .xsmall()
                    .text_color(rgb(ACCENT)),
            )
            .child(post.category);

        let read_more = div()
            .h_flex()
            .gap_1()
            .text_sm()
            .text_color(rgb(ACCENT))
            .child("Ler mais")
            .child(
                Icon::empty()
                    .path("icons/arrow-up-right.svg")
                    .xsmall()
                    .text_color(rgb(ACCENT)),
            );

        div()
            .v_flex()
            .w_full()
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(border)
            .bg(surface)
            .child(div().relative().w_full().child(banner).child(badge))
            .child(
                div()
                    .v_flex()
                    .gap_1()
                    .px_4()
                    .py_3()
                    .child(
                        div()
                            .font_family(SERIF)
                            .text_lg()
                            .text_color(foreground)
                            .child(post.title),
                    )
                    .child(
                        div()
                            .h_flex()
                            .justify_between()
                            .child(div().text_sm().text_color(muted).child(post.date))
                            .child(read_more),
                    ),
            )
    }
}
