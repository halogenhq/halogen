//! The application's mounted panels, and the panel of the request or the job that the context names.

use std::any::{Any, TypeId};
use std::sync::{Arc, PoisonError, RwLock};

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::AnyPanel;
use crate::boot::short_name;
use crate::console::{PanelDoctor, PanelFiles};
use crate::discussions::notifications::PanelDiscussions;
use crate::panel_id::PanelKey;
use crate::plugin::InstalledPlugin;

/// The key of the request's or the job's panel in the context, its [name](AnyPanel::name), which
/// [`SetLocale`](crate::http::middleware::SetLocale) adds.
pub(crate) const CURRENT: &str = "halogen.panel_type";

/// The [name](AnyPanel::name) of the request's or the job's panel, which the context holds.
pub(crate) fn current_name() -> Option<String> {
    laravel::context::Context::current().and_then(|_| laravel::context::get_hidden::<String>(CURRENT))
}

/// The path of the ID type of the request's or the job's panel, as `halogen::Admin`.
pub(crate) fn current_id() -> Option<String> {
    current_name().map(|name| name.split('@').next().unwrap_or_default().to_owned())
}

/// The key of the own URL of the request's or the job's panel in the context, which
/// [`SetLocale`](crate::http::middleware::SetLocale) adds, and which the URLs of the resources' pages
/// that a run leads to start with.
pub(crate) const CURRENT_URL: &str = "halogen.panel_url";

/// The application's panels, which each adds itself to as it boots: the registry that [`current`]
/// reads, and that keeps two panels from sharing a domain and a path.
#[derive(Default)]
pub(crate) struct Panels(RwLock<Vec<Mounted>>);

/// A panel of the application, its type erased.
struct Mounted {
    user: TypeId,
    /// The panel's [name](AnyPanel::name) in the context.
    name: String,
    key: PanelKey,
    domain: Option<String>,
    path: String,
    panel: Arc<dyn Any + Send + Sync>,
    plugins: Vec<InstalledPlugin>,
    files: PanelFiles,
    doctor: PanelDoctor,
    discussions: Option<PanelDiscussions>,
    /// The OpenAPI document of the panel's API, when it has one.
    openapi: Option<OpenApiDocument>,
}

/// Builds the OpenAPI document of a panel's API as JSON.
pub(crate) type OpenApiDocument = Arc<dyn Fn() -> laravel::Result<String> + Send + Sync>;

impl Panels {
    /// Adds `panel`, or says why it can't share the application with the panels before it: one of
    /// its user type with its ID, or one on its domain at its path.
    pub(crate) fn mount<U: Authenticatable + Serialize>(&self, panel: Arc<AnyPanel<U>>) -> Result<(), String> {
        let mut panels = self.0.write().unwrap_or_else(PoisonError::into_inner);
        let path = panel.path.trim_end_matches('/').to_owned();
        let domain = panel.domain.as_deref().map(str::to_ascii_lowercase);
        let key = panel.id;
        let id = key.id;
        for other in panels.iter() {
            if other.user == TypeId::of::<U>() && other.key.id == id {
                return Err(format!(
                    "two panels of the users `{}` have the ID `{id}`: give each its own with `.id::<W>()`",
                    short_name::<U>()
                ));
            }
            if other.domain == domain && other.path == path {
                let host = domain
                    .as_deref()
                    .map_or_else(String::new, |domain| format!(" on `{domain}`"));
                let at = if path.is_empty() { "/" } else { &path };
                return Err(format!(
                    "the panels `{}` and `{id}` are both at `{at}`{host}: give each its own path or domain",
                    other.key.id,
                ));
            }
        }
        panels.push(Mounted {
            user: TypeId::of::<U>(),
            name: panel.name(),
            key,
            domain,
            path,
            files: PanelFiles::of(&panel),
            doctor: PanelDoctor::of(&panel),
            discussions: PanelDiscussions::of(&panel),
            openapi: panel.ai.api.is_some().then(|| {
                let panel = Arc::clone(&panel);
                Arc::new(move || Ok(serde_json::to_string_pretty(&crate::api::openapi::document(&panel)?)?))
                    as OpenApiDocument
            }),
            plugins: panel.installed_plugins.clone(),
            panel,
        });
        Ok(())
    }

    /// What `halogen:prune` cleans of each panel, in the order they booted.
    pub(crate) fn files(&self) -> Vec<PanelFiles> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels.iter().map(|panel| panel.files.clone()).collect()
    }

    /// The checkup of each panel, with its ID, in the order they booted.
    pub(crate) fn doctors(&self) -> Vec<(&'static str, PanelDoctor)> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .map(|panel| (panel.key.id, panel.doctor.clone()))
            .collect()
    }

    /// The OpenAPI document of each panel with an API, by the panel's ID, in the order they booted.
    pub(crate) fn openapi(&self) -> Vec<(&'static str, OpenApiDocument)> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter_map(|panel| Some((panel.key.id, Arc::clone(panel.openapi.as_ref()?))))
            .collect()
    }

    /// What delivers the discussions' notifications of the panel that a delivery names `name`.
    pub(crate) fn discussions(&self, name: &str) -> Option<PanelDiscussions> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter_map(|panel| panel.discussions.as_ref())
            .find(|discussions| discussions.is(name))
            .cloned()
    }

    /// The plugin `P` of the panel whose [name](AnyPanel::name) is `name`, or without one, of the
    /// first that booted with it.
    pub(crate) fn plugin<P: Send + Sync + 'static>(&self, name: Option<&str>) -> Option<Arc<P>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| name.is_none_or(|name| panel.name == name))
            .flat_map(|panel| &panel.plugins)
            .find_map(InstalledPlugin::value::<P>)
    }

    /// The panels of the users `U`, in the order they booted.
    pub(crate) fn all<U: Send + Sync + 'static>(&self) -> Vec<Arc<AnyPanel<U>>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| panel.user == TypeId::of::<U>())
            .filter_map(|panel| Arc::clone(&panel.panel).downcast().ok())
            .collect()
    }

    /// The panel of the users `U` whose ID type's path is `name`, or without one, the first that
    /// booted.
    pub(crate) fn find<U: Send + Sync + 'static>(&self, name: Option<&str>) -> Option<Arc<AnyPanel<U>>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| panel.user == TypeId::of::<U>())
            .find(|panel| name.is_none_or(|name| panel.key.name == name))
            .and_then(|panel| Arc::clone(&panel.panel).downcast().ok())
    }
}

/// The panel of the users `U` that serves the current request, or whose request dispatched the
/// current job, for the code that doesn't know its type: an action's handler, a page's hook or a
/// queued run. Outside a panel's request, the panel of `U` that booted first.
///
/// # Errors
///
/// Fails when the application has no panel of the users `U`.
pub(crate) async fn current<U: Send + Sync + 'static>() -> laravel::Result<Arc<AnyPanel<U>>> {
    let name = current_id();
    let panels = laravel::resolve::<Panels>().await?;
    panels
        .find::<U>(name.as_deref())
        .ok_or_else(|| laravel::Error::msg(format!("no panel of the users `{}` is registered", short_name::<U>())))
}
