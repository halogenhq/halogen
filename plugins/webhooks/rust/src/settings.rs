use std::sync::{PoisonError, RwLock};

use crate::Webhooks;

struct InstalledIn {
    panel: &'static str,
    has_tenancy: bool,
    settings: Webhooks,
}

/// The plugin as each panel added it, which a job reads, since a job may run for a panel without it.
#[derive(Default)]
pub(crate) struct Installed(RwLock<Vec<InstalledIn>>);

impl Installed {
    pub(crate) fn add(&self, panel: &'static str, has_tenancy: bool, settings: Webhooks) {
        let mut panels = self.0.write().unwrap_or_else(PoisonError::into_inner);
        panels.retain(|installed| installed.panel != panel);
        panels.push(InstalledIn {
            panel,
            has_tenancy,
            settings,
        });
    }

    pub(crate) fn has_panel_without_tenants(&self) -> bool {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels.iter().any(|installed| !installed.has_tenancy)
    }

    // The first panel that keeps webhooks of the same kind: a tenant's, or the application's.
    fn of(&self, has_tenancy: bool) -> Option<Webhooks> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .find(|installed| installed.has_tenancy == has_tenancy)
            .or_else(|| panels.first())
            .map(|installed| installed.settings.clone())
    }
}

/// The settings that a webhook of `tenant` is sent with.
pub(crate) async fn of(tenant: Option<&str>) -> laravel::Result<Webhooks> {
    laravel::resolve::<Installed>()
        .await?
        .of(tenant.is_some())
        .ok_or_else(|| laravel::Error::msg("no panel has the plugin `Webhooks`"))
}
