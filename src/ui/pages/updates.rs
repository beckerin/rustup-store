//! "Novidades": the latest update posts in a grid.

use gpui_kit::component::StyledExt;
use gpui_kit::*;

use crate::state::AppState;
use crate::ui::components::{CardGrid, PageHeader, PostCard, SectionTitle};

const TITLE: &str = "Novidades";
const SUBTITLE: &str =
    "Notas de atualização, anúncios e o que a equipe está construindo a seguir para o Wartale.";
const SECTION: &str = "Últimas Atualizações";

/// Window widths (px) where the grid gets more columns.
const TWO_COLUMNS_FROM: f32 = 768.;
const THREE_COLUMNS_FROM: f32 = 1368.;

/// 6 posts fill the grid evenly at every width: 1 column x 6 rows, 2 x 3 or 3 x 2.
const MAX_POSTS: usize = 6;

pub struct UpdatesView {
    _subscription: Subscription,
}

impl UpdatesView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let updates = AppState::updates(cx);
        Self {
            _subscription: cx.observe(&updates, |_, _, cx| cx.notify()),
        }
    }
}

impl Render for UpdatesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let updates = AppState::updates(cx);
        let posts: Vec<_> = updates
            .read(cx)
            .posts()
            .iter()
            .take(MAX_POSTS)
            .cloned()
            .collect();

        div()
            .id("updates")
            .v_flex()
            .size_full()
            .p_8()
            .gap_6()
            // Scrolls when the window is shorter than the content.
            .overflow_y_scroll()
            .child(PageHeader::new(TITLE, SUBTITLE))
            .child(SectionTitle::new("icons/newspaper.svg", SECTION))
            .child(
                CardGrid::new(1)
                    .from_width(TWO_COLUMNS_FROM, 2)
                    .from_width(THREE_COLUMNS_FROM, 3)
                    .children(posts.into_iter().map(PostCard::new)),
            )
    }
}
