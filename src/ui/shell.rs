use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::*;

use super::{
    components::{MenuBar, PageHost, PlaceholderPage},
    pages::{LoginView, UpdatesView},
};
use crate::state::Page;

/// Root view: the top menu over the child-view area. It only composes; the
/// parts react to the app state on their own.
pub struct AppShell {
    menu_bar: Entity<MenuBar>,
    page_host: Entity<PageHost>,
}

impl AppShell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let menu_bar = cx.new(MenuBar::new);

        // The route table: to add a page, add a line here (and a `Page` variant).
        let mut routes: Vec<(Page, AnyView)> = Vec::new();

        let updates = cx.new(UpdatesView::new);
        routes.push((Page::Updates, AnyView::from(updates)));

        // Pages not built yet.
        routes.extend(
            [Page::Marketplace, Page::BossTimers, Page::Ranking]
                .into_iter()
                .map(|page| {
                    let view = cx.new(|_| PlaceholderPage::new(page.label()));
                    (page, AnyView::from(view))
                }),
        );

        let login = cx.new(|cx| LoginView::new(window, cx));
        routes.push((Page::Login, AnyView::from(login)));

        let page_host = cx.new(|cx| PageHost::new(routes, cx));

        Self {
            menu_bar,
            page_host,
        }
    }
}

impl Render for AppShell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .size_full()
            .bg(cx.theme().background)
            .child(self.menu_bar.clone())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.page_host.clone()),
            )
    }
}
