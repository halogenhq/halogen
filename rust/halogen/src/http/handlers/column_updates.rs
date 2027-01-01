use laravel::http::HeaderMap;
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::resources::ROW;
use crate::form::options::FieldOptions;
use crate::resource::pages::table_schema;
use crate::resource::{Update, Write, WriteKind, asked_text};
use crate::schema::{self, BuiltinColumn, Status};
use crate::tenancy::Segments;
use crate::version::ExpectedVersion;
use crate::{Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

// The write is the edit page's update of that field alone, with its policy, rules, hooks, events and version check.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, column))): Params<Segments<(String, String, String)>>,
    headers: HeaderMap,
    Json(mut update): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = &panel.list_at(&user, &slug).await?;
    let written = editable_column(&**resource, &user, &column).await?;
    if resource.schema().is_table_read_only(&user).await? {
        return Err(laravel::abort(403));
    }
    let access = resource.schema().field_access(&user).await?;
    if access.is_locked(&column) {
        return Err(laravel::abort(403));
    }
    let value = update.remove("value").unwrap_or_default();
    let refusal = match &written.cell {
        Some(BuiltinColumn::SelectColumn(select)) if !is_option(select, &value) => {
            let label = select.column.label.to_lowercase();
            let message = crate::form::with_attribute(&crate::form::word("validation.in").await, &label);
            Some((column.clone(), message))
        }
        _ => None,
    };
    let mut values = Map::from_iter([(column.clone(), value)]);
    // A record that moves on the calendar or the planner takes its end along.
    if let (Some(end), Some(value)) = (written.end, update.remove("end")) {
        if access.is_locked(&end) {
            return Err(laravel::abort(403));
        }
        values.insert(end, value);
    }
    // One that moves to another row of the planner takes the row's key, which the form's field checks.
    if let (Some(row), Some(value)) = (written.row, update.remove("row")) {
        if access.is_locked(&row) {
            return Err(laravel::abort(403));
        }
        values.insert(row, value);
    }
    let write = Write {
        refusal,
        ..Write::new(
            WriteKind::Cell(column),
            values,
            ExpectedVersion::of_request(&headers, &key),
        )
    };
    let related = panel.related_resources(&**resource);
    let updated = resource
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(&user, &key, write, &related)
        .await;
    let label = resource.schema().declared().model_label;
    let toast = match updated {
        Ok(Update::Saved(saved)) => {
            let message = panel.trans("resources.notifications.saved", &[("label", &label)]);
            Notification::about(message, saved.title)
        }
        // Inertia reads a 409 as a version or location change, so a conflict goes back with a toast,
        // and the list's fresh rows show the record as it is.
        Ok(Update::Conflict(_)) => {
            Notification::new(panel.trans("actions.changed_since_opened", &[("label", &label)])).status(Status::Danger)
        }
        Err(error) => return Err(error),
    };
    toast.send()?;
    Ok(if written.infinite {
        Redirect::back().with_query([(ROW, key)])
    } else {
        Redirect::back()
    }
    .into_response())
}

// Only for a user who may write the column as its cell does and `view_any` both resources' records.
pub(crate) async fn options<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, column))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = &panel.list_at(&user, &slug).await?;
    if !resource.authorization().can_view_any(Some(&user)).await? {
        return Err(laravel::abort(403));
    }
    let written = editable_column(&**resource, &user, &column).await?;
    let Some(BuiltinColumn::SelectColumn(select)) = &written.cell else {
        return Err(laravel::abort(404));
    };
    let mut options = match select.relationship {
        Some(_) => resource
            .reads()
            .relationship_column_options(&column)
            .ok_or_else(|| laravel::abort(404))?,
        None => return Err(laravel::abort(404)),
    };
    if resource.schema().is_table_read_only(&user).await? {
        return Err(laravel::abort(403));
    }
    let access = resource.schema().field_access(&user).await?;
    if access.is_locked(&column) {
        return Err(laravel::abort(403));
    }
    let related = options
        .model()
        .and_then(|model| panel.resource_of(model))
        .ok_or_else(|| laravel::abort(403))?;
    panel.authorize_offered(&user, &**related).await?;
    let query = |name: &str| {
        form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| asked_text(&value))
            .filter(|value| !value.is_empty())
    };
    options.set_search(query("search").as_deref());
    // A page that isn't a number is the first.
    options.set_page(query("page").map_or(1, |page| page.parse().unwrap_or(1)));
    Ok(Json(FieldOptions::Page(
        related.reads().record_options(&user, &options).await?,
    )))
}

struct EditableColumn {
    // None for a column that only a move on the calendar or the planner writes.
    cell: Option<BuiltinColumn>,
    // The column that a move on the calendar or the planner writes beside this one.
    end: Option<String>,
    // The column that a move to another row of the planner writes beside this one.
    row: Option<String>,
    infinite: bool,
}

async fn editable_column<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    name: &str,
) -> laravel::Result<EditableColumn> {
    let table = table_schema(resource, Some(user)).await?;
    let cell = table
        .columns
        .iter()
        .filter(|column| column.name == name)
        .find_map(|column| {
            let column = serde_json::to_value(column).ok()?;
            match serde_json::from_value(column).ok()? {
                editable @ (BuiltinColumn::ToggleColumn(_)
                | BuiltinColumn::CheckboxColumn(_)
                | BuiltinColumn::SelectColumn(_)
                | BuiltinColumn::TextInputColumn(_)) => Some(editable),
                _ => None,
            }
        })
        // A board's column, which a card's move writes whether or not a cell shows it.
        .or_else(|| {
            let declared = resource.schema().board_column()?;
            table
                .board
                .as_ref()
                .filter(|board| board.column == name)
                .map(|_| BuiltinColumn::SelectColumn(declared))
        });
    let calendar = table.calendar.filter(|calendar| !calendar.without_moves);
    let planner = table.planner.filter(|planner| !planner.without_moves);
    let spans: Vec<(&str, Option<&str>)> = calendar
        .iter()
        .map(|calendar| (&*calendar.start, calendar.end.as_deref()))
        .chain(planner.iter().map(|planner| (&*planner.start, planner.end.as_deref())))
        .collect();
    if cell.is_none() && !spans.iter().any(|&(start, end)| start == name || end == Some(name)) {
        return Err(laravel::abort(404));
    }
    Ok(EditableColumn {
        cell,
        end: spans
            .iter()
            .filter(|(start, _)| *start == name)
            .find_map(|(_, end)| end.map(str::to_owned)),
        row: planner
            .as_ref()
            .filter(|planner| planner.start == name)
            .map(|planner| planner.row.clone()),
        infinite: table.infinite_scroll,
    })
}

// A relationship column's key passes, since the form's relationship select that writes it checks the record it chooses.
fn is_option(select: &schema::SelectColumn, value: &Value) -> bool {
    let value = match value {
        Value::Null => return select.nullable && !select.without_selectable_placeholder,
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => return false,
    };
    select.relationship.is_some()
        || (select.options.iter().any(|option| option.value == value) && !select.disabled_options.contains(&value))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::{ColumnBase, Relationship, SelectOption};

    fn status(nullable: bool) -> schema::SelectColumn {
        schema::SelectColumn {
            column: ColumnBase {
                name: "status".into(),
                ..ColumnBase::default()
            },
            options: vec![SelectOption::new("1", "One"), SelectOption::new("spam", "Spam")],
            disabled_options: vec!["spam".into()],
            nullable,
            ..schema::SelectColumn::default()
        }
    }

    #[test]
    fn a_select_column_writes_an_option_but_a_disabled_one() {
        assert!(is_option(&status(false), &json!("1")));
        assert!(is_option(&status(false), &json!(1)));
        assert!(!is_option(&status(false), &json!("spam")));
        assert!(!is_option(&status(false), &json!("2")));
        assert!(!is_option(&status(false), &json!(true)));
    }

    #[test]
    fn only_a_nullable_select_column_clears_its_choice() {
        assert!(!is_option(&status(false), &Value::Null));
        assert!(is_option(&status(true), &Value::Null));
        let placeholderless = schema::SelectColumn {
            without_selectable_placeholder: true,
            ..status(true)
        };
        assert!(!is_option(&placeholderless, &Value::Null));
    }

    #[test]
    fn a_relationship_column_clears_its_choice_only_where_a_static_one_would() {
        let category = |nullable: bool, without_selectable_placeholder: bool| schema::SelectColumn {
            column: ColumnBase {
                name: "category_id".into(),
                ..ColumnBase::default()
            },
            relationship: Some(Relationship::default()),
            nullable,
            without_selectable_placeholder,
            ..schema::SelectColumn::default()
        };
        assert!(is_option(&category(false, false), &json!(7)));
        assert!(is_option(&category(false, false), &json!("7")));
        assert!(!is_option(&category(false, false), &json!(true)));
        assert!(!is_option(&category(false, false), &Value::Null));
        assert!(!is_option(&category(true, true), &Value::Null));
        assert!(is_option(&category(true, false), &Value::Null));
    }
}
