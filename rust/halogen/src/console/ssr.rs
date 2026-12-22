use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::panel::Panels;
use crate::renderer::PanelRenderer;

const BUNDLE: &str = "halogen.js";
const PANELS: &str = "halogen.json";
const SERVER: &str = "app.js";

// An application with pages of its own writes its own server, which hands Halogen's pages to `halogen.js`.
const PANELS_ALONE: &str = "import { serve } from './halogen.js';\n\nawait serve();\n";

pub(crate) struct PanelSsr {
    pub(crate) id: &'static str,
    pub(crate) renderer: PanelRenderer,
    // By the URL that the panel's pages load them from.
    pub(crate) messages: BTreeMap<String, BTreeMap<String, String>>,
    pub(crate) version: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Rendered {
    messages: BTreeMap<String, BTreeMap<String, String>>,
    versions: BTreeSet<String>,
}

impl PanelSsr {
    pub(crate) fn is_written(&self) -> bool {
        let directory = directory();
        let panels = fs::read(directory.join(PANELS))
            .ok()
            .and_then(|file| serde_json::from_slice::<Rendered>(&file).ok())
            .unwrap_or_default();
        panels.versions.contains(&self.version)
            && self.messages.keys().all(|url| panels.messages.contains_key(url))
            && fs::read(directory.join(BUNDLE)).is_ok_and(|file| Some(file.as_slice()) == self.renderer.ssr)
            && directory.join(SERVER).is_file()
    }
}

// Where Inertia's gateway looks for the server's `app.js`.
fn directory() -> PathBuf {
    laravel::config().app.base_path.join("bootstrap/ssr")
}

/// Write what renders the pages of the panels with `Panel::ssr` on the server to `bootstrap/ssr`:
/// the renderer's `halogen.js`, the panels' messages and versions in `halogen.json`, and `app.js`,
/// which serves them, unless the application has one of its own. Run it on each deploy, after the
/// application's frontend builds and before `node bootstrap/ssr/app.js` starts.
#[command("halogen:ssr")]
pub(super) async fn ssr(panels: Inject<Panels>, console: &mut Console) -> laravel::Result<u8> {
    let panels = panels.ssr();
    let Some(first) = panels.first() else {
        console.error("No panel renders on the server: add `.ssr()` to one.");
        return Ok(1);
    };
    if let Some(other) = panels.iter().find(|panel| panel.renderer.id() != first.renderer.id()) {
        console.error(format!(
            "The panels `{}` and `{}` have different renderers, and the application's one SSR server runs one: drop \
             `.ssr()` from either.",
            first.id, other.id
        ));
        return Ok(1);
    }
    let bundle = first
        .renderer
        .ssr
        .ok_or_else(|| laravel::Error::msg("the renderer has no server module"))?;
    let mut rendered = Rendered::default();
    for panel in panels {
        rendered.messages.extend(panel.messages);
        rendered.versions.insert(panel.version);
    }
    let directory = directory();
    fs::create_dir_all(&directory)?;
    fs::write(directory.join(BUNDLE), bundle)?;
    fs::write(directory.join(PANELS), serde_json::to_vec(&rendered)?)?;
    let server = directory.join(SERVER);
    if is_own_server(&server)? {
        console.info("`bootstrap/ssr/app.js` is the application's own: hand it Halogen's pages with `halogen.js`.");
    } else {
        fs::write(&server, PANELS_ALONE)?;
    }
    console.success("Wrote the panels' server-side rendering to `bootstrap/ssr`.");
    console.line("Set `INERTIA_SSR=true`, and run `node bootstrap/ssr/app.js` beside the application.");
    Ok(0)
}

fn is_own_server(path: &Path) -> laravel::Result<bool> {
    Ok(path.is_file() && fs::read(path)? != PANELS_ALONE.as_bytes())
}
