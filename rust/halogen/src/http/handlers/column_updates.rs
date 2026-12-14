use laravel::prelude::*;
use laravel::str::Str;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::field_options::FieldOptions;
use super::resources::ROW;
use crate::PanelId;
use crate::form::save_alone;
use crate::http::PanelUser;
use crate::resource::Update;
use crate::schema::{self, BuiltinColumn, Status};
use crate::table::columns::write_cell;
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource};

/// Writes one column of a record from its cell in the list: `PATCH {panel}/{resource}/{key}/columns/{column}`
/// with `{ "value", "version" }`, for a `ToggleColumn`, `CheckboxColumn`, `SelectColumn` or
/// `TextInputColumn` that the user's table shows.
///
/// The write is the edit page's update of that field alone, through the resource's form field of
/// the column's name: it checks the policy's `update`, the field's rules, its `visible_for` and
/// `editable_for`, the column's `disabled_with` on the record, the hooks and events of a save, and
/// the row's version, so that a write over a change made since the list loaded writes nothing. A
/// select column's value must be one of its options but the disabled ones, or a related record's
/// key, and `null` only where the column may be cleared.
///
/// It goes back with a toast: the save's, or, on a version conflict, one that tells the record
/// changed. Back on a list that scrolls infinitely, the query string's `row` names the record, so
/// that the visit's partial reload reads its row alone. A policy that denies the write, or a cell
/// that `disabled_with` makes read-only for the record, is a `403`, a column that the user's table
/// doesn't edit is a `404`, and an invalid value is a `422` with the field's error, so that the
/// cell rolls back.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, column))): Params<Segments<(String, String, String)>>,
    Json(mut update): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let (schema, infinite) = editable_column(&**resource, &user, &column).await?;
    if resource.schema().is_table_read_only(&user).await? {
        return Err(laravel::abort(403));
    }
    let (_, access) = resource.schema().form_for(&user).await?;
    if access.is_locked(&column) {
        return Err(laravel::abort(403));
    }
    if let BuiltinColumn::SelectColumn(select) = &schema
        && !is_option(select, update.get("value").unwrap_or(&Value::Null))
    {
        // laravel-rust's own wording of its `in` rule, as the form's choices word it.
        let label = select.column.label.to_lowercase();
        let mut errors = InvalidInput::new();
        errors.add(&column, format!("The selected {label} is invalid."));
        return Err(errors.into());
    }
    let value = update.remove("value").unwrap_or_default();
    let mut input = Map::from_iter([(column.clone(), value)]);
    if let Some(version) = update.remove("version").filter(|version| !version.is_null()) {
        input.insert("version".into(), version);
    }
    write_cell(&column);
    save_alone(vec![column]);
    let related = panel.related_resources(&**resource);
    let updated = resource
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(&user, &key, input, &related, panel.writes.database_transactions)
        .await;
    let label = resource.schema().declared().model_label;
    let toast = match updated {
        Ok(Update::Saved(saved)) => {
            let message = panel.trans("resources.notifications.saved", &[("label", &label)]);
            let toast = Notification::new(message.upper_first()).status(Status::Success);
            match saved.title {
                Some(title) => toast.body(title),
                None => toast,
            }
        }
        // Inertia reads a 409 as a version or location change, so a conflict goes back with a toast,
        // and the list's fresh rows show the record as it is.
        Ok(Update::Conflict(_)) => {
            Notification::new(panel.trans("actions.changed_since_opened", &[("label", &label)])).status(Status::Danger)
        }
        Err(error) => return Err(error),
    };
    toast.send()?;
    Ok(match infinite {
        true => Redirect::back().with_query([(ROW, key)]),
        false => Redirect::back(),
    }
    .into_response())
}

/// The options of a relationship select column: `GET {panel}/{resource}/columns/{column}/options`
/// answers the page of the related records that `?search=` finds, as `?page=` names it, as
/// laravel-rust's paginator, at most the column's options limit of them, ordered by title.
///
/// The user must be allowed to `view_any` the resource's records, to write the column as its cell
/// does, and to `view_any` the related model's records by its resource in the panel, whose query scope
/// the options keep to. A column that the user's table doesn't show, or that chooses no related
/// record, is a `404`, and one that they may not write a `403`.
pub(crate) async fn options<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, column))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = &panel.resource_at(&user, &slug).await?;
    if !resource.authorization().can_view_any(Some(&user)).await? {
        return Err(laravel::abort(403));
    }
    let (schema, _) = editable_column(&**resource, &user, &column).await?;
    let BuiltinColumn::SelectColumn(select) = &schema else {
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
    let (_, access) = resource.schema().form_for(&user).await?;
    if access.is_locked(&column) {
        return Err(laravel::abort(403));
    }
    let related = options
        .model()
        .and_then(|model| panel.resource_of(model))
        .ok_or_else(|| laravel::abort(403))?;
    if !related.authorization().can_view_any(Some(&user)).await? {
        return Err(laravel::abort(403));
    }
    let query = |name: &str| {
        form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    options.set_search(query("search").as_deref());
    // A page that isn't a number is the first.
    options.set_page(query("page").map_or(1, |page| page.parse().unwrap_or(1)));
    Ok(Json(FieldOptions::Page(
        related.reads().record_options(&user, &options).await?,
    )))
}

/// The editable column `name` of the resource's table as `user` sees it, with whether the table
/// scrolls infinitely, or a `404`.
async fn editable_column<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    name: &str,
) -> laravel::Result<(BuiltinColumn, bool)> {
    let schema = resource.schema().index_schema(Some(user), &[]).await?;
    let infinite = schema.table.infinite_scroll;
    let column = schema
        .table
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
        .ok_or_else(|| laravel::abort(404))?;
    Ok((column, infinite))
}

/// Whether `value` is one of the select column's options but the disabled ones, or `null` on a
/// nullable column whose choice may be cleared. A relationship column's key passes, since the
/// form's relationship select that writes it checks the record it chooses.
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
