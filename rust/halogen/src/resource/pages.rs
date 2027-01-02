use std::sync::Arc;

use serde_json::Value;

use crate::action::{ActionsSpec, BulkActionsSpec};
use crate::form::FieldAccess;
use crate::panel::AnyPanel;
use crate::resource::{PageAnswer, PageForm, RunsOn, SavedRecord, TableAnswer, TableQuery, key_segment};
use crate::schema;
use crate::schema::props::{ListLayout, RecordAbility};
use crate::table::{EMPTY_OPTION, FilterValue};
use crate::{ActionResult, Notification, NotificationAction, PanelUser, RedirectPage, Resource, ResourcePage};

// The list shows what its records hold rather than what the query string said.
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
    query.per_page = query.per_page.map(|size| {
        if table.pagination_page_options.contains(&size) {
            size
        } else {
            table.default_pagination_page_option
        }
    });
    query.layout = query.layout.filter(|layout| match layout {
        ListLayout::Board => table.board.is_some(),
        ListLayout::Calendar => table.calendar.is_some(),
    });
    if query.layout != Some(ListLayout::Board) {
        query.limits.clear();
    }
    if query.layout != Some(ListLayout::Calendar) {
        query.calendar = None;
        query.date = None;
    }
    if !table.searchable {
        query.search = None;
    }
    query.filters.retain(|name, value| {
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

/// The query that the list of `resource` runs of `query_string`, with the defaults of `table`, its schema as `user` sees
/// it. A run on every record that the page's query matches selects those that the page shows, so the query holds no
/// filter that the list doesn't read.
pub(crate) async fn list_query<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: Option<&U>,
    table: &schema::Table,
    query_string: &str,
) -> laravel::Result<TableQuery> {
    let mut query = applied(TableQuery::parse(query_string), table);
    if !query.filters.is_empty() {
        let answer = resource.schema().table_answer(user).await?;
        for name in resource.schema().unread_filters(&answer, &query) {
            query.filters.remove(&name);
        }
    }
    Ok(query.apply_defaults(table, query_string))
}

// Where the pages show the action named `name`, of `lists`: the rows', then those of the headers of the list, the create,
// the edit and the View page.
pub(crate) fn action_page<'a, U: Send + Sync + 'static>(
    lists: [&ActionsSpec<U>; 5],
    toolbar: &BulkActionsSpec<U>,
    on: RunsOn<'a>,
    name: &str,
) -> Option<ResourcePage<'a, str>> {
    let [rows, index, create, edit, view] = lists;
    match on {
        RunsOn::Record(key) => [
            (rows, ResourcePage::Index),
            (edit, ResourcePage::Edit(key)),
            (view, ResourcePage::View(key)),
        ]
        .into_iter()
        .find_map(|(actions, page)| actions.find(name).is_ok().then_some(page)),
        RunsOn::NoRecord if index.find_record_less(name).is_ok() || toolbar.find_record_less(name).is_ok() => {
            Some(ResourcePage::Index)
        }
        RunsOn::NoRecord => create.find_record_less(name).is_ok().then_some(ResourcePage::Create),
        RunsOn::Selection => toolbar.find(name).is_ok().then_some(ResourcePage::Index),
    }
}

pub(crate) fn summarizes(table: &schema::Table) -> bool {
    table
        .columns
        .iter()
        .any(|column| column.props.contains_key("summarizers"))
}

// The list's table as `user`, or a guest, may see it, without its actions and the records that its filters offer.
pub(crate) async fn table_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: Option<&U>,
) -> laravel::Result<schema::Table> {
    let answer = resource.schema().table_answer(user).await?;
    Ok(table_schema_for(resource, &answer, user.is_none()))
}

pub(super) fn table_schema_for<U>(resource: &dyn Resource<U>, answer: &TableAnswer, is_guest: bool) -> schema::Table {
    let mut table = resource.schema().table_schema_for(answer);
    if is_guest {
        without_related_filters(&mut table);
    }
    table
}

// The records that `user` may see, in the relationship filters of the resource's `table`.
pub(crate) async fn offer_related<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    table: &mut schema::Table,
) -> laravel::Result<()> {
    let mut related = Vec::new();
    for (column, _) in resource.schema().relationships() {
        if let Some(found) = panel.related(Some(user), resource, column).await?
            && panel.refused_offer(found).await?.is_none()
        {
            related.push((column, found));
        }
    }
    resource.schema().offer_related(Some(user), &related, table).await
}

// Without a relationship filter's options, which are records rather than what the user may see.
pub(crate) async fn visible_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<(schema::Resource, Arc<FieldAccess>)> {
    let access = resource.schema().form_access(user).await?;
    let form = PageForm::Seen(Box::new(FieldAccess::clone(&access)));
    let answer = PageAnswer::of(resource, Some(user), Some(form), None).await?;
    Ok((answer.schema(resource), access))
}

pub(super) fn without_actions(table: &mut schema::Table) {
    table.record_actions.clear();
    table.toolbar_actions.clear();
    table.header_actions.clear();
    table.empty_state_actions.clear();
    for column in &mut table.columns {
        column.props.remove("action");
    }
}

// A guest is offered no record.
pub(super) fn without_related_filters(table: &mut schema::Table) {
    table
        .filters
        .retain(|filter| !filter.props.contains_key("relationship"));
    let parts = std::mem::take(&mut table.filters_form_schema);
    table.filters_form_schema =
        crate::table::shown_parts(parts, |name| table.filters.iter().any(|filter| filter.name == name));
}

pub(crate) async fn refuse_read_only<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    action: &str,
    on: RunsOn<'_>,
) -> laravel::Result<()> {
    if !resource.schema().is_table_read_only(user).await? {
        return Ok(());
    }
    let first = action.split('.').next().unwrap_or_default();
    let headers = resource.schema().page_headers();
    let others = headers.others.iter().map(|(_, actions)| actions);
    let pages: Vec<&Vec<schema::ActionItem>> = match on {
        RunsOn::Record(_) => [&headers.edit, &headers.view].into_iter().chain(others).collect(),
        RunsOn::NoRecord => [&headers.index, &headers.create, &headers.edit, &headers.view]
            .into_iter()
            .chain(others)
            .collect(),
        RunsOn::Selection => Vec::new(),
    };
    let offered = pages
        .into_iter()
        .flatten()
        .flat_map(schema::ActionItem::actions)
        .any(|action| action.name == first);
    if offered { Ok(()) } else { Err(laravel::abort(403)) }
}

pub(crate) fn saved_url<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    saved: &SavedRecord,
    page: RedirectPage,
) -> String {
    let access = resource.authorization();
    let has = (access.has_edit_page(), access.has_view_page());
    panel.url(&saved_path(resource.identity().slug(), saved, has, page))
}

fn saved_path(slug: &str, saved: &SavedRecord, (has_edit, has_view): (bool, bool), page: RedirectPage) -> String {
    let key = key_segment(&saved.key);
    let (update, view) = (
        has_edit && saved.can.contains(&RecordAbility::Update),
        has_view && saved.can.contains(&RecordAbility::View),
    );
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
/// that the user may open. The toast names `left`, the items that the copy goes without.
pub(crate) async fn replicated<U: PanelUser>(
    resource: &dyn Resource<U>,
    saved: SavedRecord,
    left: &[String],
) -> laravel::Result<ActionResult> {
    let panel = crate::panel::current::<U>().await?;
    let result = match saved_toast(&panel, resource, &saved, "resources.notifications.created") {
        Some(toast) if saved.notification.is_none() && !left.is_empty() => {
            let items = left.join(", ");
            ActionResult::notify(
                toast.body(match saved.title.as_deref().filter(|title| !title.is_empty()) {
                    Some(title) => panel.trans(
                        "resources.notifications.copied_without",
                        &[("record", &title), ("items", &items)],
                    ),
                    None => panel.trans("resources.notifications.not_copied", &[("items", &items)]),
                }),
            )
        }
        Some(toast) => ActionResult::notify(toast),
        None => ActionResult::none(),
    };
    Ok(result.redirect(saved_url(&panel, resource, &saved, RedirectPage::Edit)))
}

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
    let message = panel.trans(message, &[("label", &schema.model_label)]);
    let mut toast = Notification::about(message, saved.title.clone());
    if resource.authorization().has_view_page() && saved.can.contains(&RecordAbility::View) {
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
        let saved = |can: &[RecordAbility]| SavedRecord {
            key: "a b".into(),
            model_key: Value::from(1),
            can: can.to_vec(),
            title: None,
            redirect: None,
            notification: None,
        };
        let all = saved(&[RecordAbility::View, RecordAbility::Update]);
        assert_eq!(
            saved_path("posts", &all, (true, true), RedirectPage::Edit),
            "/posts/a%20b/edit"
        );
        assert_eq!(
            saved_path("posts", &all, (true, true), RedirectPage::View),
            "/posts/a%20b"
        );
        assert_eq!(saved_path("posts", &all, (true, true), RedirectPage::Index), "/posts");
        let viewer = saved(&[RecordAbility::View]);
        assert_eq!(
            saved_path("posts", &viewer, (true, true), RedirectPage::Edit),
            "/posts/a%20b"
        );
        assert_eq!(
            saved_path("posts", &all, (false, true), RedirectPage::Edit),
            "/posts/a%20b"
        );
        assert_eq!(saved_path("posts", &all, (false, false), RedirectPage::Edit), "/posts");
        let editor = saved(&[RecordAbility::Update]);
        assert_eq!(
            saved_path("posts", &editor, (true, true), RedirectPage::View),
            "/posts/a%20b/edit"
        );
        for page in [RedirectPage::Edit, RedirectPage::View] {
            assert_eq!(saved_path("posts", &saved(&[]), (true, true), page), "/posts");
        }
    }
}
