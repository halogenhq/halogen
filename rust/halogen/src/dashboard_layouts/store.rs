use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::resource::BoxFuture;
use crate::schema::ColumnSpan;

/// The table of the users' dashboard layouts, which the host's model implements with
/// `#[derive(halogen::DashboardLayoutStore)]`: one layout of a dashboard for each user. `panel` is the
/// panel's path, with the tenant's key after it in a panel with tenants, as `/admin/1`, and `dashboard`
/// the dashboard's path below the panel, empty for the home dashboard.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the dashboard layouts of a `{U}`",
    label = "derive `halogen::DashboardLayoutStore` for this `#[model]`",
    note = "add `#[derive(halogen::DashboardLayoutStore)]` and `#[dashboard_layout(user = {U})]` to `{Self}`, or run \
            `halogen:install --dashboard-layouts`, which writes the model and its migration"
)]
pub trait DashboardLayoutStore<U>: Send + Sync + 'static {
    /// The user's layout of the dashboard, if they have one.
    fn layout(
        user: &U,
        panel: &str,
        dashboard: &str,
    ) -> impl Future<Output = laravel::Result<Option<Vec<PlacedWidget>>>> + Send;

    /// Stores `widgets` as the user's layout of the dashboard, in place of the one before.
    fn put(
        user: &U,
        panel: &str,
        dashboard: &str,
        widgets: Vec<PlacedWidget>,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Drops the user's layout of the dashboard.
    fn delete(user: &U, panel: &str, dashboard: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their layouts. It returns how many
    /// rows it deleted, or `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
    fn forget_user(user: &Value) -> impl Future<Output = laravel::Result<Option<u64>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// Whether the database has the table, which `halogen:doctor` checks.
    fn has_table() -> impl Future<Output = laravel::Result<bool>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            let table = <Self as laravel::model::Model>::META.table;
            crate::model_database::connection::<Self>()?
                .schema()
                .has_table(table)
                .await
        }
    }
}

/// A widget in a user's layout of a dashboard, in the order that the layout keeps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PlacedWidget {
    /// The widget's name.
    pub name: String,
    /// The width that the user chose, or none for the widget's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<ColumnSpan>,
    /// Whether the user removed the widget.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl PlacedWidget {
    /// The widget `name`, shown at its own width.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            column_span: None,
            hidden: false,
        }
    }
}

/// The widgets that the column `widgets` holds, without those that don't read as one.
pub fn placed_widgets(stored: &Value) -> Vec<PlacedWidget> {
    let mut placed: Vec<PlacedWidget> = Vec::new();
    for entry in stored.as_array().into_iter().flatten() {
        let Some(name) = entry["name"].as_str() else {
            continue;
        };
        if placed.iter().any(|widget| widget.name == name) {
            continue;
        }
        placed.push(PlacedWidget {
            name: name.to_owned(),
            column_span: ColumnSpan::deserialize(&entry["columnSpan"]).ok(),
            hidden: entry["hidden"] == true,
        });
    }
    placed
}

pub(crate) trait UserDashboardLayouts<U>: Send + Sync {
    fn layout<'a>(&self, user: &'a U, panel: &'a str, dashboard: &'a str) -> BoxFuture<'a, Option<Vec<PlacedWidget>>>;

    fn put<'a>(&self, user: &'a U, panel: &'a str, dashboard: &'a str, widgets: Vec<PlacedWidget>)
    -> BoxFuture<'a, ()>;

    fn delete<'a>(&self, user: &'a U, panel: &'a str, dashboard: &'a str) -> BoxFuture<'a, ()>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn has_table(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: DashboardLayoutStore<U> + laravel::model::Model, U: Sync + 'static> UserDashboardLayouts<U> for Store<S, U> {
    fn layout<'a>(&self, user: &'a U, panel: &'a str, dashboard: &'a str) -> BoxFuture<'a, Option<Vec<PlacedWidget>>> {
        Box::pin(S::layout(user, panel, dashboard))
    }

    fn put<'a>(
        &self,
        user: &'a U,
        panel: &'a str,
        dashboard: &'a str,
        widgets: Vec<PlacedWidget>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(S::put(user, panel, dashboard, widgets))
    }

    fn delete<'a>(&self, user: &'a U, panel: &'a str, dashboard: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::delete(user, panel, dashboard))
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

pub(crate) fn of<S: DashboardLayoutStore<U> + laravel::model::Model, U: Sync + 'static>()
-> Arc<dyn UserDashboardLayouts<U>> {
    Arc::new(Store::<S, U>(PhantomData))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_entry_that_no_layout_keeps_is_left_out() {
        let stored = json!([
            "orders",
            { "name": 4 },
            { "name": "revenue", "columnSpan": "half" },
            { "name": "revenue", "hidden": true },
            { "name": "fees", "columnSpan": 2, "hidden": true },
        ]);
        let fees = PlacedWidget {
            column_span: Some(ColumnSpan::Columns(2)),
            hidden: true,
            ..PlacedWidget::new("fees")
        };
        assert_eq!(placed_widgets(&stored), [PlacedWidget::new("revenue"), fees]);
        assert!(placed_widgets(&json!({ "widgets": [] })).is_empty());
    }
}
