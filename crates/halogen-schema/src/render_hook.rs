use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

/// A place in the panel's layout where a component of an asset module renders, as Filament's
/// `PanelsRenderHook` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum RenderHook {
    /// In the document's `<head>`, which takes the `<meta>`, `<link>` and `<title>` that the
    /// component renders, on every page.
    HeadEnd,
    /// The end of the document's body, on every page, such as a support chat.
    BodyEnd,
    /// Above the login form.
    LoginFormBefore,
    /// Below the login form, such as a link to single sign-on.
    LoginFormAfter,
    /// The start of the sidebar's navigation.
    SidebarNavStart,
    /// The end of the sidebar's navigation.
    SidebarNavEnd,
    /// Above each page's heading.
    ContentBefore,
    /// Below each page's content.
    ContentAfter,
    /// Above the user menu, at the foot of the sidebar.
    UserMenuBefore,
    /// Below the user menu.
    UserMenuAfter,
}

/// A component that a [`RenderHook`] renders, by the name its asset module registers it under.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RenderHookComponent {
    /// Where it renders.
    pub hook: RenderHook,
    /// The name that the asset module registers the component under.
    pub component: String,
    /// What the component receives as `props`.
    pub props: Value,
}
