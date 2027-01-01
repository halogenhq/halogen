// laravel-rust hands a job the context of the code that dispatched it, but a test runs one in a context of its own, so
// queued work carries its `Workplace` besides.

use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use laravel::context::{self, Context};
use serde::{Deserialize, Serialize};

use crate::PanelUser;
use crate::events::{ORIGIN, Origin, PANEL};
use crate::panel::{AnyPanel, CURRENT, CURRENT_URL};
use crate::tenancy::{Identified, Routing};

// Boxed, since the `sync` queue runs a whole import or bulk run inside the request that starts it, and the stack holds
// each future that carries them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Workplace {
    panel: Option<String>,
    panel_url: Option<String>,
    routing: Option<Box<Routing>>,
    tenant: Option<Box<Identified>>,
    #[serde(default)]
    origin: Origin,
    // The request's, so that the job words what it writes and sends as the request would, and reads a time in its zone.
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
}

impl Workplace {
    pub(crate) fn current() -> Self {
        if Context::current().is_none() {
            return Self::default();
        }
        Self {
            panel: context::get_hidden(CURRENT),
            panel_url: context::get_hidden(CURRENT_URL),
            routing: Routing::current().map(Box::new),
            tenant: Identified::current().map(Box::new),
            origin: Origin::current(),
            locale: Context::current().map(|_| crate::i18n::locale()),
            timezone: Context::current().map(|_| crate::i18n::timezone_name()),
        }
    }

    pub(crate) fn of<U: PanelUser>(panel: &AnyPanel<U>, tenant: Option<Identified>) -> Self {
        let root = panel.root_url("");
        Self {
            panel: Some(panel.name()),
            routing: panel
                .tenancy
                .is_enabled()
                .then(|| Box::new(panel.tenancy.routing(root.clone(), &panel.path))),
            panel_url: Some(root),
            tenant: tenant.map(Box::new),
            origin: Origin::current(),
            locale: Context::current().map(|_| crate::i18n::locale()),
            timezone: Context::current().map(|_| crate::i18n::timezone_name()),
        }
    }

    pub(crate) fn key(&self) -> String {
        format!(
            "{} {}",
            self.panel_url.as_deref().unwrap_or_default(),
            self.tenant_key()
        )
    }

    // The panel by its name, since its URL has the host that each request came to.
    pub(crate) fn name(&self) -> String {
        let tenant = crate::resource::key_segment(&self.tenant_key());
        format!("{}/{tenant}", self.panel.as_deref().unwrap_or_default())
    }

    pub(crate) fn tenant_id(&self) -> Option<String> {
        self.tenant.as_ref().map(|tenant| tenant.id())
    }

    pub(crate) fn origin(&self) -> &Origin {
        &self.origin
    }

    fn tenant_key(&self) -> String {
        self.tenant
            .as_ref()
            .map(|tenant| crate::activity_log::key_text(&tenant.key))
            .unwrap_or_default()
    }

    pub(crate) fn enter(&self) {
        if let Some(panel) = &self.panel {
            context::add_hidden(CURRENT, panel);
        }
        if let Some(url) = &self.panel_url {
            context::add_hidden(CURRENT_URL, url);
        }
        if let Some(routing) = &self.routing {
            routing.enter();
        }
        if let Some(tenant) = &self.tenant {
            tenant.enter();
        }
        if self.origin != Origin::Panel {
            self.origin.enter();
        }
        if let Some(locale) = &self.locale {
            crate::i18n::set_locale(locale);
        }
        if let Some(timezone) = &self.timezone {
            crate::i18n::set_timezone(timezone);
        }
    }

    // A job checks it before it reads or writes anything, since the user may have lost either since the request queued
    // it.
    pub(crate) async fn authorize<U: PanelUser>(&self, user: &U) -> laravel::Result<Arc<AnyPanel<U>>> {
        self.enter();
        let panel = crate::panel::current::<U>().await?;
        panel.access.rule.check(user).await?.authorize()?;
        if let Some(tenant) = &self.tenant {
            let key = crate::activity_log::key_text(&tenant.key);
            let members = panel.tenancy.members().ok_or_else(|| laravel::abort(403))?;
            if members
                .membership(user, &key, panel.tenancy.attribute())
                .await?
                .is_none()
            {
                return Err(laravel::abort(403));
            }
        }
        // As the panel's middleware does, which a job's own writes are told by, and whose content locales name an
        // export's and an import's columns of a translatable field.
        context::add_hidden(PANEL, panel.path.clone());
        crate::form::translatable::share(
            &panel.localization.content_locales,
            None,
            panel.localization.translation_driver.as_ref(),
        )
        .await;
        Ok(panel)
    }

    // Then puts back the workplace that the context held, for work that shares its caller's context.
    pub(crate) async fn scope<F: Future>(&self, work: F) -> F::Output {
        let _before = Before(Self::current());
        self.enter();
        work.await
    }

    // As `scope`, or the tenant that the context is under already. A context has one set of values, which every task
    // that shares it reads, so a second tenant would be the first one's too.
    pub(crate) async fn scope_alone<F: Future>(&self, work: F) -> Result<F::Output, Box<Identified>> {
        let _alone = {
            let _turn = turn();
            let before = Self::current();
            if let Some(tenant) = before.tenant {
                return Err(tenant);
            }
            self.enter();
            Alone(Some(Before(before)))
        };
        Ok(work.await)
    }

    fn restore(&self) {
        match &self.panel {
            Some(panel) => context::add_hidden(CURRENT, panel),
            None => context::forget_hidden(CURRENT),
        }
        match &self.panel_url {
            Some(url) => context::add_hidden(CURRENT_URL, url),
            None => context::forget_hidden(CURRENT_URL),
        }
        match &self.routing {
            Some(routing) => routing.enter(),
            None => Routing::leave(),
        }
        match &self.tenant {
            Some(tenant) => tenant.enter(),
            None => Identified::leave(),
        }
        match &self.origin {
            Origin::Panel => context::forget_hidden(ORIGIN),
            origin => origin.enter(),
        }
        if let Some(locale) = &self.locale {
            crate::i18n::set_locale(locale);
        }
        if let Some(timezone) = &self.timezone {
            crate::i18n::set_timezone(timezone);
        }
    }
}

// Dropped also by work that a timeout or a panic ends early.
struct Before(Workplace);

impl Drop for Before {
    fn drop(&mut self) {
        if Context::current().is_some() {
            self.0.restore();
        }
    }
}

// Two tasks of one context may enter from two threads.
fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Alone(Option<Before>);

impl Drop for Alone {
    fn drop(&mut self) {
        let _turn = turn();
        drop(self.0.take());
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tenancy::Current;

    #[test]
    fn work_queued_outside_a_request_comes_from_nowhere() {
        assert_eq!(Workplace::current(), Workplace::default());
    }

    #[test]
    fn a_workplace_travels_with_its_job() {
        let workplace = Workplace {
            panel: Some("app::write::Write@app::models::User".into()),
            panel_url: Some("http://localhost/write".into()),
            routing: None,
            tenant: Some(Box::new(Identified {
                key: json!(1),
                current: Current {
                    model: "app::models::Publication".into(),
                    segment: "forge".into(),
                    route_key: Some("1".into()),
                    name: "The Forge".into(),
                    avatar_url: None,
                    label: None,
                },
            })),
            origin: Origin::Mcp {
                client: "Claude".into(),
                token: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
            },
            locale: Some("vi".into()),
            timezone: Some("Asia/Ho_Chi_Minh".into()),
        };
        assert_eq!(workplace.name(), "app::write::Write@app::models::User/1");
        let json = serde_json::to_value(&workplace).unwrap();
        assert_eq!(
            json["origin"],
            json!({ "kind": "mcp", "client": "Claude", "token": "01K7XRWX0E4CMFRGZ8F5T0XFJN" })
        );
        assert_eq!(serde_json::from_value::<Workplace>(json).unwrap(), workplace);
        assert_eq!(
            serde_json::from_value::<Workplace>(json!({})).unwrap(),
            Workplace::default(),
            "a job queued before its workplace was kept"
        );
    }
}
