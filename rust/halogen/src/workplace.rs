//! Where queued work happens: the panel and the tenant of the request that queued it, and the origin
//! of its writes, which the request keeps in its hidden context.
//!
//! laravel-rust's queue hands a job the hidden context of the code that dispatched it, and a batch's
//! callback and a workflow's steps theirs, so in production a job of Halogen's reads its request's
//! panel, tenant and origin as the request did. Halogen's queued work carries its [`Workplace`]
//! besides and enters it as it starts, so that it reads them however it runs: a test runs a job, a
//! callback or a workflow in a context of its own (`app.job(..)`, `app.callback(..)`,
//! `app.workflow(..)`), which holds nothing of the request's. A tenant-owned resource's queries then
//! keep to the tenant that the request was under, the URLs that the work builds lead under it, and
//! its writes carry the request's [`Origin`].

use std::future::Future;
use std::sync::Arc;

use laravel::context::{self, Context};
use serde::{Deserialize, Serialize};

use crate::events::{ORIGIN, Origin};
use crate::http::PanelUser;
use crate::panel::{AnyPanel, CURRENT, CURRENT_URL};
use crate::tenancy::{Identified, Routing};

/// The panel and the tenant of a request, and the origin of its writes, as its hidden context holds
/// them. The tenant and its routing are boxed, since the `sync` queue runs a whole import or bulk run
/// inside the request that starts it, and the stack holds each future that carries them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Workplace {
    /// The panel's [name](AnyPanel::name).
    panel: Option<String>,
    /// The panel's own URL.
    panel_url: Option<String>,
    /// How the panel routes its tenants, in a panel with tenants.
    routing: Option<Box<Routing>>,
    /// The tenant that the request was under.
    tenant: Option<Box<Identified>>,
    /// Where the request's writes come from.
    #[serde(default)]
    origin: Origin,
}

impl Workplace {
    /// The workplace of the current request, or of the job that a request dispatched: none outside
    /// one.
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
        }
    }

    /// The workplace of a request of `panel`, under `tenant` when it has one, whose writes come from
    /// the current request's origin.
    pub(crate) fn of<U: laravel::auth::Authenticatable + Serialize>(
        panel: &AnyPanel<U>,
        tenant: Option<Identified>,
    ) -> Self {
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
        }
    }

    /// The panel's URL and the tenant's key, as one text, which names the workplace among the
    /// panels and their tenants, whatever the origin of its writes.
    pub(crate) fn key(&self) -> String {
        let tenant = self
            .tenant
            .as_ref()
            .map(|tenant| crate::activity_log::key_text(&tenant.key));
        format!(
            "{} {}",
            self.panel_url.as_deref().unwrap_or_default(),
            tenant.unwrap_or_default()
        )
    }

    /// Keeps the workplace in the current context's hidden values, as its request did: what a job
    /// does first, in the context that the queue gave it.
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
    }

    /// Enters the workplace, then checks that `user` may still work in it, as a request would: the
    /// panel's access rule, and under a tenant, that they still belong to the tenant and may open it.
    /// A queued run's, an import's or an export's job checks it before it reads or writes anything,
    /// since the user may have lost either since the request queued it; a `403` otherwise.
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
        Ok(panel)
    }

    /// Runs `work` with the workplace in the current context's hidden values, then puts back the
    /// workplace that the context held before, for work that shares the context of its caller, as a
    /// delivery that a test runs in its own.
    pub(crate) async fn scope<F: Future>(&self, work: F) -> F::Output {
        let before = Self::current();
        self.enter();
        let output = work.await;
        before.restore();
        output
    }

    /// Puts the context's hidden values back as they were when the workplace was taken.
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
                    name: "The Forge".into(),
                    avatar_url: None,
                    label: None,
                },
            })),
            origin: Origin::Mcp {
                client: "Claude".into(),
                token: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
            },
        };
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
