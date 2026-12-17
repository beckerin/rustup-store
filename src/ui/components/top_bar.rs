use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::*;

/// Full-width bar with content on the left, flexible space, then content on the right.
/// Knows nothing about menus or auth, so any screen can reuse it.
#[derive(IntoElement, Default)]
pub struct TopBar {
    left: Vec<AnyElement>,
    right: Vec<AnyElement>,
}

impl TopBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn left(mut self, element: impl IntoElement) -> Self {
        self.left.push(element.into_any_element());
        self
    }

    pub fn right(mut self, element: impl IntoElement) -> Self {
        self.right.push(element.into_any_element());
        self
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .h_flex()
            .w_full()
            .px_4()
            .py_2()
            .gap_1()
            .border_b_1()
            .border_color(cx.theme().border)
            .children(self.left)
            // Takes all the free width, pushing `right` to the edge.
            .child(div().flex_1())
            .children(self.right)
    }
}
