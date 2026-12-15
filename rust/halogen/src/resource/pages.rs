//! What the pages of a resource share with the panel's other ways in, its API, its AI clients and its
//! tests: the schema that a user sees of it, the query that its list applies, the refusal of an
//! action that a read-only table doesn't offer, and where a saved record's page goes with its toast.

use laravel::str::Str;
use serde_json::Value;

use crate::form::FieldAccess;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::{SavedRecord, TableQuery, key_segment};
use crate::schema::{self, Status};
use crate::table::{EMPTY_OPTION, FilterValue, TAB};
use crate::{ActionResult, Notification, NotificationAction, RedirectPage, Resource};

/// What the list applies of the query that the request asks for, which the `query` prop returns,
/// so that the list shows what its records hold rather than what the query string said: the levels
/// of the sort by what the table sorts by, a group among the table's, a page size that the table
/// offers or else its default, a search of a table that searches, the searches of the columns that
/// search on their own, and the filters that the table has, a select filter with only the options
/// it offers.
pub(crate) fn applied(mut query: TableQuery, table: &schema::Table) -> TableQuery {
    let sorts = |name: &str| {
        table
            .columns
            .iter()
            .any(|column| column.sortable && column.name == name)
            || table
                .default_sort
                .iter()
                .chain(&table.default_sort_then)
                .any(|sort| sort.column == name)
    };
    query.sort.retain(|level| sorts(&level.name));
    if !query
        .group
        .as_ref()
        .is_some_and(|group| table.groups.iter().any(|known| known.name == group.name))
    {
        query.group = None;
    }
    query.search_columns.retain(|name, _| {
        table
            .columns
            .iter()
            .any(|column| column.searchable_individually && column.name == *name)
    });
    query.per_page = query
        .per_page
        .map(|size| match table.pagination_page_options.contains(&size) {
            true => size,
            false => table.default_pagination_page_option,
        });
    if !table.searchable {
        query.search = None;
    }
    query.filters.retain(|name, value| {
        if name == TAB {
            return true;
        }
        let Some(filter) = table.filters.iter().find(|filter| filter.name == *name) else {
            return false;
        };
        let (Some(Value::Object(options)), None) = (filter.props.get("options"), filter.props.get("relationship"))
        else {
            return true;
        };
        let empty = filter.props.get("emptyOption") == Some(&Value::Bool(true));
        let offered = |value: &String| options.contains_key(value) || (empty && value == EMPTY_OPTION);
        match value {
            FilterValue::One(one) => offered(one),
            FilterValue::Many(many) => {
                many.retain(offered);
                !many.is_empty()
            }
            FilterValue::Fields(_) => false,
        }
    });
    query
}

/// The resource's schema as `user` may see it on every page of the resource, its list's table and
/// its form without what they may not see, with no relationship filter's options, which are records
/// rather than what the user may see; and what they may do with the form's fields.
pub(crate) async fn visible_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    with_form(resource, user, resource.schema().form_for(user).await?).await
}

/// The resource's schema as [`visible_schema`] gives it, with `form` as the user may see it. A
/// table that is read-only for the user offers no action, in its rows, its toolbar, its header or its
/// columns.
pub(crate) async fn with_form<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    (form, access): (schema::Form, FieldAccess),
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    let mut schema = schema::Resource {
        form,
        ..resource.schema().index_schema(Some(user), &[]).await?
    };
    if schema.table.read_only {
        without_actions(&mut schema.table);
    }
    Ok((schema, access))
}

/// `table` without its actions: those of its rows, its toolbar, its header, its columns and its
/// empty state.
pub(crate) fn without_actions(table: &mut schema::Table) {
    table.record_actions.clear();
    table.toolbar_actions.clear();
    table.header_actions.clear();
    table.empty_state_actions.clear();
    for column in &mut table.columns {
        column.props.remove("action");
    }
}

/// What an action that a request runs works on, which tells the pages besides the table that may
/// offer it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Run {
    /// One record, as a row's action or the record pages' header actions do.
    Record,
    /// No record, as a toolbar's action or a page's header actions do.
    NoRecord,
    /// The selected records, as a bulk action does.
    Selection,
}

/// Refuses with a `403` a run of `action`, which works on `run`, when the table of `resource` is
/// read-only for `user` and no page besides the table offers the action: the record pages' headers
/// for a record's action, and every page's header for one that runs on no record.
pub(crate) async fn refuse_read_only<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    action: &str,
    run: Run,
) -> laravel::Result<()> {
    if !resource.schema().is_table_read_only(user).await? {
        return Ok(());
    }
    let first = action.split('.').next().unwrap_or_default();
    let headers = resource.schema().page_headers();
    let pages = match run {
        Run::Record => vec![&headers.edit, &headers.view],
        Run::NoRecord => vec![&headers.index, &headers.create, &headers.edit, &headers.view],
        Run::Selection => Vec::new(),
    };
    let offered = pages
        .into_iter()
        .flatten()
        .flat_map(schema::ActionItem::actions)
        .any(|action| action.name == first);
    match offered {
        true => Ok(()),
        false => Err(laravel::abort(403)),
    }
}

/// Where a saved record's page goes when its resource has no hook that chooses (see [`saved_path`]).
pub(crate) fn saved_url<U: PanelUser>(
    panel: &AnyPanel<U>,
    slug: &str,
    saved: &SavedRecord,
    page: RedirectPage,
) -> String {
    panel.url(&saved_path(slug, saved, page))
}

/// The path in the panel of the panel's `page` for a saved record, at its key as saved. A record page
/// that the user may not open falls back to the edit page, then the View page, then the list.
pub(crate) fn saved_path(slug: &str, saved: &SavedRecord, page: RedirectPage) -> String {
    let key = key_segment(&saved.key);
    let (update, view) = (saved.can.contains(&"update"), saved.can.contains(&"view"));
    match page {
        RedirectPage::Index => format!("/{slug}"),
        RedirectPage::View if view => format!("/{slug}/{key}"),
        _ if update => format!("/{slug}/{key}/edit"),
        _ if view => format!("/{slug}/{key}"),
        _ => format!("/{slug}"),
    }
}

/// The result of a [`ReplicateAction`](crate::action::ReplicateAction)'s run that created `saved`, a copy
/// of a record of `resource`: the create's toast, then the copy's edit page, or else the page of it
/// that the user may open.
pub async fn replicated<U: PanelUser>(resource: &dyn Resource<U>, saved: SavedRecord) -> laravel::Result<ActionResult> {
    let panel = crate::panel::current::<U>().await?;
    let result = match saved_toast(&panel, resource, &saved, "resources.notifications.created") {
        Some(toast) => ActionResult::notify(toast),
        None => ActionResult::none(),
    };
    Ok(result.redirect(saved_url(
        &panel,
        resource.identity().slug(),
        &saved,
        RedirectPage::Edit,
    )))
}

/// The toast of a saved record: the one that the resource's hook gives, or else `message`, which
/// names the model, with the record's title and a link to its View page when the user may view it.
pub(crate) fn saved_toast<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    saved: &SavedRecord,
    message: &str,
) -> Option<Notification> {
    if let Some(notification) = &saved.notification {
        return notification.clone();
    }
    let schema = resource.schema().declared();
    let label = panel.trans(message, &[("label", &schema.model_label)]).upper_first();
    let mut toast = Notification::new(label).status(Status::Success);
    if let Some(title) = &saved.title {
        toast = toast.body(title);
    }
    if saved.can.contains(&"view") {
        let url = panel.url(&format!("/{}/{}", schema.slug, key_segment(&saved.key)));
        toast = toast.actions([NotificationAction::new(panel.trans("actions.view", &[])).url(url)]);
    }
    Some(toast)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_record_goes_to_the_panels_page_or_the_next_one_the_user_may_open() {
        let saved = |can: &[&'static str]| SavedRecord {
            key: "a b".into(),
            model_key: Value::from(1),
            can: can.to_vec(),
            title: None,
            redirect: None,
            notification: None,
        };
        let all = saved(&["view", "update"]);
        assert_eq!(saved_path("posts", &all, RedirectPage::Edit), "/posts/a%20b/edit");
        assert_eq!(saved_path("posts", &all, RedirectPage::View), "/posts/a%20b");
        assert_eq!(saved_path("posts", &all, RedirectPage::Index), "/posts");
        let viewer = saved(&["view"]);
        assert_eq!(saved_path("posts", &viewer, RedirectPage::Edit), "/posts/a%20b");
        let editor = saved(&["update"]);
        assert_eq!(saved_path("posts", &editor, RedirectPage::View), "/posts/a%20b/edit");
        for page in [RedirectPage::Edit, RedirectPage::View] {
            assert_eq!(saved_path("posts", &saved(&[]), page), "/posts");
        }
    }
}
