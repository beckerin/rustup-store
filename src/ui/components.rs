//! Reusable UI pieces. Stateless ones are `RenderOnce` components built from
//! plain data; stateful ones are views that observe the app state.
//!
//! Only what other modules use is re-exported; the rest (`TopBar`, `NavButton`,
//! `UserArea`) are building blocks the components here share.

mod brand_title;
mod menu_bar;
mod nav_button;
mod page_host;
mod placeholder_page;
mod top_bar;
mod user_area;

pub use brand_title::BrandTitle;
pub use menu_bar::MenuBar;
pub use page_host::PageHost;
pub use placeholder_page::PlaceholderPage;
