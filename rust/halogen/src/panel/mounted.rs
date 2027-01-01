use std::any::{Any, TypeId};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use super::AnyPanel;
use crate::PanelUser;
use crate::accounts::ForgetsUsers;
use crate::ai::oauth::sites::{Place, Site, Sites, TenantSites};
use crate::boot::{short, short_name};
use crate::console::{PanelDoctor, PanelFiles, PanelSsr};
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::DevelopmentPanel;
use crate::discussions::notifications::PanelDiscussions;
use crate::i18n::{self, Translator};
use crate::panel_id::PanelKey;
use crate::plugin::InstalledPlugin;
use crate::schema::names;

pub(crate) const CURRENT: &str = "halogen.panel_type";

pub(crate) fn current_name() -> Option<String> {
    laravel::context::Context::current().and_then(|_| laravel::context::get_hidden::<String>(CURRENT))
}

pub(crate) fn current_id() -> Option<String> {
    current_name().map(|name| name.split('@').next().unwrap_or_default().to_owned())
}

pub(crate) const CURRENT_URL: &str = "halogen.panel_url";

#[derive(Default)]
pub(crate) struct Panels(RwLock<Vec<Mounted>>, Arc<Sites>);

struct Mounted {
    user: TypeId,
    user_type: &'static str,
    name: String,
    key: PanelKey,
    domain: Option<String>,
    path: String,
    shares_path: Arc<AtomicBool>,
    panel: Arc<dyn Any + Send + Sync>,
    translator: Arc<Translator>,
    plugins: Vec<InstalledPlugin>,
    notifications: Option<(TypeId, &'static str)>,
    files: PanelFiles,
    doctor: PanelDoctor,
    discussions: Option<PanelDiscussions>,
    openapi: Option<OpenApiDocument>,
    forgetting: Arc<dyn ForgetsUsers>,
    ssr: Arc<dyn Fn() -> Option<PanelSsr> + Send + Sync>,
    #[cfg(feature = "dev-mcp")]
    development: Arc<dyn DevelopmentPanel>,
}

pub(crate) type OpenApiDocument = Arc<dyn Fn() -> laravel::Result<String> + Send + Sync>;

impl Panels {
    pub(crate) fn mount<U: PanelUser>(&self, panel: Arc<AnyPanel<U>>) -> Result<(), String> {
        let mut panels = self.0.write().unwrap_or_else(PoisonError::into_inner);
        let path = panel.path.trim_end_matches('/').to_owned();
        let domain = panel.domain.as_deref().map(str::to_ascii_lowercase);
        let key = panel.id;
        let id = key.id;
        let notifications = panel.notifications.database.as_ref().map(|store| store.model());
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
            if let (Some((kept, first)), Some((model, second))) = (other.notifications, notifications)
                && kept != model
            {
                return Err(format!(
                    "the panels `{}` and `{id}` keep their users' notifications in different models, `{first}` and \
                     `{second}`, and a notification is stored in one: give both panels the same",
                    other.key.id,
                ));
            }
        }
        for other in panels.iter().filter(|other| other.path == path) {
            other.shares_path.store(true, Ordering::Relaxed);
            panel.shares_path.store(true, Ordering::Relaxed);
        }
        let index = self.1.add(Site {
            domain: domain.clone(),
            path: path.clone(),
            tenants: panel.tenancy.is_enabled().then(|| TenantSites {
                domain: panel.tenancy.domain.as_deref().map(str::to_owned),
                prefix: panel.tenancy.route_prefix.as_deref().map(str::to_owned),
            }),
        });
        if let Some(oauth) = &panel.ai.oauth {
            oauth.is_at(Place {
                sites: Arc::clone(&self.1),
                index,
            });
        }
        panels.push(Mounted {
            user: TypeId::of::<U>(),
            user_type: std::any::type_name::<U>(),
            name: panel.name(),
            key,
            domain,
            path,
            shares_path: Arc::clone(&panel.shares_path),
            files: PanelFiles::of(&panel),
            doctor: PanelDoctor::of(&panel),
            discussions: PanelDiscussions::of(&panel),
            openapi: panel.ai.api.is_some().then(|| {
                let panel = Arc::clone(&panel);
                Arc::new(move || Ok(serde_json::to_string_pretty(&crate::api::openapi::document(&panel)?)?))
                    as OpenApiDocument
            }),
            forgetting: Arc::clone(&panel) as Arc<dyn ForgetsUsers>,
            ssr: {
                let panel = Arc::clone(&panel);
                Arc::new(move || panel.server_rendering())
            },
            translator: Arc::clone(&panel.localization.translator),
            plugins: panel.installed_plugins.clone(),
            notifications,
            #[cfg(feature = "dev-mcp")]
            development: Arc::clone(&panel) as Arc<dyn DevelopmentPanel>,
            panel,
        });
        Ok(())
    }

    // What tells the keys of the users `U` from those of the application's other user types, or none with one type alone.
    pub(crate) fn user_type<U: 'static>(&self) -> Option<String> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        let declared = std::any::type_name::<U>();
        let mut others = panels
            .iter()
            .filter(|panel| panel.user != TypeId::of::<U>())
            .map(|panel| panel.user_type)
            .peekable();
        others.peek()?;
        let (name, whole) = type_names(declared);
        let is_shared = others.any(|other| type_names(other).0 == name);
        Some(if is_shared { whole } else { name })
    }

    pub(crate) fn files(&self) -> Vec<PanelFiles> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels.iter().map(|panel| panel.files.clone()).collect()
    }

    pub(crate) fn doctors(&self) -> Vec<(&'static str, PanelDoctor)> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .map(|panel| (panel.key.id, panel.doctor.clone()))
            .collect()
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn development(&self) -> Vec<Arc<dyn DevelopmentPanel>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels.iter().map(|panel| Arc::clone(&panel.development)).collect()
    }

    pub(crate) fn openapi(&self) -> Vec<(&'static str, OpenApiDocument)> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter_map(|panel| Some((panel.key.id, Arc::clone(panel.openapi.as_ref()?))))
            .collect()
    }

    // The panels of the users of the panel `id`, or every panel's where they all have users of one type.
    pub(crate) fn forgetting(&self, id: Option<&str>) -> Result<Vec<Arc<dyn ForgetsUsers>>, String> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        let named: Vec<&Mounted> = panels
            .iter()
            .filter(|panel| id.is_none_or(|id| panel.key.id == id))
            .collect();
        let Some(first) = named.first() else {
            return Err(match id {
                Some(id) => format!("No panel has the ID `{id}`."),
                None => "The application has no panel.".to_owned(),
            });
        };
        if named.iter().any(|panel| panel.user != first.user) {
            let ids: Vec<&str> = named.iter().map(|panel| panel.key.id).collect();
            return Err(format!(
                "The panels {} don't share their users: name one that the user logs in to with `--panel`.",
                ids.join(", ")
            ));
        }
        Ok(panels
            .iter()
            .filter(|panel| panel.user == first.user)
            .map(|panel| Arc::clone(&panel.forgetting))
            .collect())
    }

    pub(crate) fn ssr(&self) -> Vec<PanelSsr> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels.iter().filter_map(|panel| (panel.ssr)()).collect()
    }

    pub(crate) fn discussions(&self, name: &str) -> Option<PanelDiscussions> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter_map(|panel| panel.discussions.as_ref())
            .find(|discussions| discussions.is(name))
            .cloned()
    }

    pub(crate) fn plugin<P: Send + Sync + 'static>(&self, name: Option<&str>) -> Option<Arc<P>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| name.is_none_or(|name| panel.name == name))
            .flat_map(|panel| &panel.plugins)
            .find_map(InstalledPlugin::value::<P>)
    }

    pub(crate) fn all<U: Send + Sync + 'static>(&self) -> Vec<Arc<AnyPanel<U>>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| panel.user == TypeId::of::<U>())
            .filter_map(|panel| Arc::clone(&panel.panel).downcast().ok())
            .collect()
    }

    pub(crate) fn find<U: Send + Sync + 'static>(&self, name: Option<&str>) -> Option<Arc<AnyPanel<U>>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| panel.user == TypeId::of::<U>())
            .find(|panel| name.is_none_or(|name| panel.key.name == name))
            .and_then(|panel| Arc::clone(&panel.panel).downcast().ok())
    }
}

// The message of `key` in the catalogs of the request's panel, whatever its users' type, or in Halogen's own outside one.
pub(crate) async fn message(key: &'static str) -> laravel::Result<String> {
    Ok(translator().await?.message(&i18n::locale(), key))
}

// The catalogs of the request's panel, whatever its users' type, or Halogen's own outside one, as in a unit test.
pub(crate) async fn translator() -> laravel::Result<Arc<Translator>> {
    static HALOGEN: LazyLock<Arc<Translator>> = LazyLock::new(Arc::default);
    if laravel::context::Context::current().is_none() {
        return Ok(Arc::clone(&HALOGEN));
    }
    let panels = laravel::resolve::<Panels>().await?;
    let name = current_id();
    let mounted = panels.0.read().unwrap_or_else(PoisonError::into_inner);
    Ok(mounted
        .iter()
        .find(|panel| name.as_deref() == Some(panel.key.name))
        .map_or_else(|| Arc::clone(&HALOGEN), |panel| Arc::clone(&panel.translator)))
}

const TYPE_NAME_LENGTH: usize = 64;

// A user type's name by the contract's naming rule, as `customer`, and one that no other type has. A channel's name takes
// ASCII alone and is short.
fn type_names(declared: &str) -> (String, String) {
    let hash = &crate::hash::sha256_hex(declared)[..16];
    let name = names::words(short(declared)).join("-");
    if name.is_empty() || !name.is_ascii() || name.len() > TYPE_NAME_LENGTH {
        return (hash.to_owned(), hash.to_owned());
    }
    let whole = format!("{name}-{hash}");
    (name, whole)
}

// As `user_type`, for an assertion, which awaits nothing. The container holds the panels from the start.
pub(crate) fn user_type_now<U: 'static>() -> Option<String> {
    let resolving = std::pin::pin!(user_type::<U>());
    match resolving.poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(user_type) => user_type,
        std::task::Poll::Pending => None,
    }
}

pub(crate) async fn user_type<U: 'static>() -> Option<String> {
    // An application without a panel may send a user a notification too, and has no `Panels`.
    laravel::resolve::<Panels>().await.ok()?.user_type::<U>()
}

/// The panel of the users `U` that the request reached, or that the request which dispatched the job
/// did. Outside both, it is the first panel of those users that booted.
///
/// ```ignore
/// let panel = halogen::panel::<User>().await?;
/// let orders = panel.records(&user, "orders").await?;
/// ```
///
/// # Errors
///
/// Fails when no panel of the users `U` is registered.
pub async fn panel<U: PanelUser>() -> laravel::Result<Arc<AnyPanel<U>>> {
    current().await
}

/// Whether the access rule of any panel lets `user` in, as at a login: what `make:halogen-user` asks
/// before it keeps a new user. A panel that needs a verified address or a second factor asks for it
/// after the login, so it counts.
///
/// # Errors
///
/// Fails when an access rule does.
pub async fn can_open_a_panel<U: PanelUser>(user: &U) -> laravel::Result<bool> {
    Ok(panel_url_for(user).await?.is_some())
}

/// The address of the first panel whose access rule lets `user` in, as
/// [`can_open_a_panel`] asks them, where `make:halogen-user` sends the user to log in.
///
/// # Errors
///
/// Fails when an access rule does.
pub async fn panel_url_for<U: PanelUser>(user: &U) -> laravel::Result<Option<String>> {
    for panel in laravel::resolve::<Panels>().await?.all::<U>() {
        if panel.access.rule.check(user).await?.allowed() {
            return Ok(Some(panel.address()));
        }
    }
    Ok(None)
}

/// The name that the panel of the request, or of the request that dispatched the job, shows for
/// `user`, as its user menu does: what [`user_name_with`](crate::Panel::user_name_with) gives, or
/// else the user's `name` attribute, their login or their key. A plugin names the user who did
/// something with it, such as who started a backup.
///
/// ```ignore
/// let by = halogen::user_name(&user).await?;
/// ```
///
/// # Errors
///
/// Fails when no panel of the users `U` is registered, or the user doesn't serialize.
pub async fn user_name<U: PanelUser>(user: &U) -> laravel::Result<String> {
    let panel = current::<U>().await?;
    let attributes = serde_json::to_value(user)?;
    Ok(crate::http::middleware::panel_user(&panel, user, &attributes)?.name)
}

pub(crate) async fn current<U: Send + Sync + 'static>() -> laravel::Result<Arc<AnyPanel<U>>> {
    let name = current_id();
    let panels = laravel::resolve::<Panels>().await?;
    panels
        .find::<U>(name.as_deref())
        .ok_or_else(|| laravel::Error::msg(format!("no panel of the users `{}` is registered", short_name::<U>())))
}
