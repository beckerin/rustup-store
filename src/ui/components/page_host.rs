use gpui_kit::*;

use crate::state::{AppState, Page};

/// The child-view area. Holds a route table (page -> view) and shows the view of
/// the current page, observing navigation. A new page is one more route; the host
/// does not know what the views are.
pub struct PageHost {
    routes: Vec<(Page, AnyView)>,
    _subscription: Subscription,
}

impl PageHost {
    pub fn new(routes: Vec<(Page, AnyView)>, cx: &mut Context<Self>) -> Self {
        let nav = AppState::nav(cx);
        let subscription = cx.observe(&nav, |_, _, cx| cx.notify());
        Self {
            routes,
            _subscription: subscription,
        }
    }
}

impl Render for PageHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = AppState::nav(cx).read(cx).page();

        div().size_full().children(
            self.routes
                .iter()
                .find(|(page, _)| *page == current)
                .map(|(_, view)| view.clone()),
        )
    }
}
