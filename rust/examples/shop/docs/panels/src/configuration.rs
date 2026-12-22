//! The samples of docs/reference/panel-methods.md.

pub mod registration {
    //#region panels/configuration/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel).renderer::<React>()
    }
    //#endregion panels/configuration/1
}

pub mod requests_writes {
    //#region panels/configuration/2
    use halogen::{Panel, RedirectPage};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_transactions()
            .resource_create_page_redirect(RedirectPage::Index)
            .resource_edit_page_redirect(RedirectPage::Index)
            .unsaved_changes_alerts()
    }
    //#endregion panels/configuration/2
}

pub mod files {
    //#region panels/configuration/3
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .max_pending_upload_bytes(64 * 1024 * 1024)
            .files_disk("local")
            .exports_retention(2.days())
    }
    //#endregion panels/configuration/3
}

pub mod reading {
    //#region reference/panel-methods/records
    use halogen::records::ListQuery;

    use crate::models::User;

    /// The keys of the pending orders that `user` may see.
    pub async fn pending_orders(user: &User) -> laravel::Result<Vec<String>> {
        let panel = halogen::panel::<User>().await?;
        let orders = panel.records(user, "orders").await?;
        let page = orders
            .list(ListQuery {
                read: Some("pending".to_owned()),
                ..ListQuery::default()
            })
            .await?;
        Ok(page.records.into_iter().map(|order| order.key).collect())
    }
    //#endregion reference/panel-methods/records
}

pub mod lookup {
    //#region reference/panel-methods/lookup
    use crate::admin::plugins::StockAlerts;
    use crate::models::User;

    /// The reports that the shop can write: one for each resource, and the stock report.
    pub async fn reports() -> laravel::Result<Vec<String>> {
        let panel = halogen::panel::<User>().await?;
        let mut reports: Vec<String> = panel
            .resources()
            .map(|resource| resource.slug().to_owned())
            .collect();
        if panel.has_plugin::<StockAlerts>() {
            reports.push("low-stock".to_owned());
        }
        Ok(reports)
    }
    //#endregion reference/panel-methods/lookup
}
