use gpui_kit::*;

/// Grid of equal columns whose count follows the window width.
///
/// `new(n)` is the column count for narrow windows; each `from_width(min, n)` switches
/// to `n` columns once the window is at least `min` pixels wide. For example,
/// `CardGrid::new(1).from_width(768., 2).from_width(1368., 3)` is one column below
/// 768px, two from 768px and three from 1368px.
#[derive(IntoElement)]
pub struct CardGrid {
    columns: u16,
    breakpoints: Vec<(f32, u16)>,
    items: Vec<AnyElement>,
}

impl CardGrid {
    pub fn new(columns: u16) -> Self {
        Self {
            columns,
            breakpoints: Vec::new(),
            items: Vec::new(),
        }
    }

    pub fn from_width(mut self, min_width: f32, columns: u16) -> Self {
        self.breakpoints.push((min_width, columns));
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.items
            .extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for CardGrid {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        // Views are re-rendered on every frame, so a resize picks up the new width.
        let width = window.viewport_size().width;

        // The widest breakpoint that the window reaches wins.
        let columns = self
            .breakpoints
            .iter()
            .filter(|(min_width, _)| width >= px(*min_width))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(self.columns, |(_, columns)| *columns);

        div()
            .grid()
            .grid_cols(columns)
            .gap_4()
            .w_full()
            .children(self.items)
    }
}
