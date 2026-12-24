//! What draws the panels: React, or the renderer that `FORGE_RENDERER` names, on which the browser suite runs the same
//! Forge.

use halogen::{AssetModule, Panel, PanelId};
use halogen_react::React;
use halogen_svelte::Svelte;
use halogen_vue::Vue;

use crate::models::User;

#[derive(Debug, Clone, Copy)]
pub enum ForgeRenderer {
    React,
    Vue,
    Svelte,
}

impl ForgeRenderer {
    pub fn chosen() -> Self {
        match std::env::var("FORGE_RENDERER").as_deref() {
            Ok("vue") => Self::Vue,
            Ok("svelte") => Self::Svelte,
            Err(_) | Ok("" | "react") => Self::React,
            Ok(other) => panic!("FORGE_RENDERER is `{other}`: use react, vue or svelte."),
        }
    }

    pub fn draw<P: PanelId>(self, panel: Panel<User, P>) -> Panel<User, P> {
        match self {
            Self::React => panel.renderer::<React>(),
            Self::Vue => panel.renderer::<Vue>(),
            Self::Svelte => panel.renderer::<Svelte>(),
        }
    }

    /// The Forge's own components, written for the renderer.
    pub fn asset_module(self) -> AssetModule {
        match self {
            Self::React => AssetModule::new(React, "/build/halogen-extensions/extensions.js"),
            Self::Vue => AssetModule::new(Vue, "/build/vue/halogen-extensions/extensions.js"),
            Self::Svelte => AssetModule::new(Svelte, "/build/svelte/halogen-extensions/extensions.js"),
        }
    }

    /// The renderer's stylesheet, compiled with the utilities of The Forge's components.
    pub fn theme(self) -> &'static str {
        match self {
            Self::React => "/build/halogen/theme.css",
            Self::Vue => "/build/vue/halogen/theme.css",
            Self::Svelte => "/build/svelte/halogen/theme.css",
        }
    }
}
