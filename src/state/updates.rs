//! Update posts shown on the "Novidades" page.

use std::path::{Path, PathBuf};

use gpui_kit::*;

#[derive(Clone, Debug)]
pub struct Post {
    pub title: SharedString,
    pub category: SharedString,
    pub date: SharedString,
    /// Banner image on disk, or `None` when the file is not there (the card then
    /// draws a colored banner instead).
    pub banner: Option<PathBuf>,
}

pub struct UpdatesState {
    posts: Vec<Post>,
}

const CATEGORY: &str = "NOTAS DE ATUALIZAÇÃO";

/// Folder (inside the project) where the banner images go.
const BANNER_DIR: &str = "assets/updates";

/// Sample posts: (title, date, banner file name), newest first.
const SAMPLE_POSTS: [(&str, &str, &str); 6] = [
    (
        "Crimson Plunder and Master Tamer!",
        "MAR 11, 2026",
        "crimson-plunder.jpg",
    ),
    ("Minions are now adoptable!", "DEZ 22, 2024", "minions.jpg"),
    (
        "New Hellfire Catacombs Raid!",
        "SET 17, 2024",
        "hellforged.jpg",
    ),
    (
        "Etherborne Boss Expansion out now!",
        "ABR 24, 2023",
        "etherborne.jpg",
    ),
    ("New Cave Dungeon Raids!", "ABR 24, 2023", "the-cave.png"),
    (
        "Professions, Dungeons, Relics and Item Sockets!",
        "ABR 24, 2023",
        "luminous-vein.jpg",
    ),
];

impl Default for UpdatesState {
    fn default() -> Self {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(BANNER_DIR);

        let posts = SAMPLE_POSTS
            .iter()
            .map(|(title, date, file)| {
                // Checked once here, not on every frame.
                let banner = dir.join(file);
                Post {
                    title: (*title).into(),
                    category: CATEGORY.into(),
                    date: (*date).into(),
                    banner: banner.is_file().then_some(banner),
                }
            })
            .collect();

        Self { posts }
    }
}

impl UpdatesState {
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }
}
