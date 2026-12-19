//! The Forge's house style: the theme that the magazine's newsroom and its contributors' portal layer over their
//! renderer's stylesheet with `Panel::theme_preset`.

use halogen::Theme;
use laravel::embed::Embedded;

/// The Forge's house style: `.theme_preset::<halogen_forge_theme::Forge>()`.
pub struct Forge;

impl Theme for Forge {
    const ID: &'static str = "forge-theme";
    const CONTRACT: u32 = 2;
    const ASSETS: Embedded = laravel::embed!("dist");
}
