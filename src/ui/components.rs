//! Reusable UI pieces. Stateless ones are `RenderOnce` components built from
//! plain data; stateful ones are views that observe the app state.
//!
//! Only what other modules use is re-exported; the rest (`TopBar`, `NavButton`,
//! `UserArea`) are building blocks the components here share.

mod brand_title;
mod card_grid;
mod menu_bar;
mod nav_button;
mod page_header;
mod page_host;
mod placeholder_page;
mod post_card;
mod section_title;
mod top_bar;
mod user_area;

pub use brand_title::BrandTitle;
pub use card_grid::CardGrid;
pub use menu_bar::MenuBar;
pub use page_header::PageHeader;
pub use page_host::PageHost;
pub use placeholder_page::PlaceholderPage;
pub use post_card::PostCard;
pub use section_title::SectionTitle;

/// Serif font for titles. Georgia ships with macOS and Windows.
const SERIF: &str = "Georgia";

/// Gold accent (`0xRRGGBB`) for icons, badges and links.
const ACCENT: u32 = 0xE0B34F;
