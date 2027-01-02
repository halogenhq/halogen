use laravel::crypt::Encrypter;
use serde_json::{Map, Value};

use crate::hash::keyed_hash;
use crate::schema;

/// The version token of a record (D24), which its edit and View pages receive as `version` and a
/// save sends back: the value of its version column or of its `updated_at`, when the model has one
/// and it holds a value, or else a hash of `projected`, the record as the edit page receives it, under
/// the application's key.
///
/// The hash changes only when a column of the form's fields does, so a save can't tell that another
/// save changed a column the form doesn't show.
pub(crate) fn version_token(column: Option<Value>, projected: &Value) -> laravel::Result<Value> {
    match column {
        Some(version) => Ok(version),
        None => {
            let encrypter = Encrypter::from_config(&laravel::config().app)?;
            Ok(Value::String(keyed_hash(&encrypter, projected.to_string())))
        }
    }
}

// The names in `shown` that hold another value than in `stored`.
pub(crate) fn changed_values(shown: &Map<String, Value>, stored: &Value) -> Vec<String> {
    shown
        .iter()
        .filter(|(name, value)| stored.get(name.as_str()).is_some_and(|stored| stored != *value))
        .map(|(name, _)| name.clone())
        .collect()
}

/// The attributes that the list page receives of each record: its route key, its title, and the
/// table's columns with the columns of their descriptions.
pub fn index_attributes(schema: &schema::Resource) -> Vec<String> {
    let columns = schema.table.columns.iter().flat_map(|column| {
        let description = column.props.get("description").and_then(Value::as_str);
        std::iter::once(column.name.clone()).chain(description.map(Into::into))
    });
    let board = schema.table.board.iter().map(|board| board.column.clone());
    let calendar = schema.table.calendar.iter().flat_map(|calendar| {
        std::iter::once(&calendar.start)
            .chain(&calendar.end)
            .chain(&calendar.title)
            .cloned()
    });
    let planner = schema.table.planner.iter().flat_map(|planner| {
        [&planner.start, &planner.row]
            .into_iter()
            .chain(&planner.end)
            .chain(&planner.title)
            .cloned()
    });
    unique(
        record_keys(schema)
            .chain(columns)
            .chain(board)
            .chain(calendar)
            .chain(planner),
    )
}

/// The attributes that the edit and View pages receive of the record: its route key, its title, and
/// the form's fields other than passwords, whose inputs start blank. The form's entries add their own
/// values to it. The View page of a
/// resource with an infolist receives only its route key, its title and the infolist's entries.
pub fn edit_attributes(schema: &schema::Resource) -> Vec<String> {
    let mut fields = Vec::new();
    for component in &schema.form.components {
        form_attributes(&component.component, &component.props, &mut fields);
    }
    unique(record_keys(schema).chain(fields))
}

/// The attributes that a client reads of one record, as the View page shows it: its route key, its
/// title and the infolist's entries but those of a lazy section, or the form's fields without an
/// infolist.
pub(crate) fn view_attributes(schema: &schema::Resource) -> Vec<String> {
    let Some(infolist) = &schema.infolist else {
        return edit_attributes(schema);
    };
    let mut entries = Vec::new();
    for component in &infolist.components {
        entry_names(&component.component, &component.props, &mut entries);
    }
    unique(record_keys(schema).chain(entries))
}

// A repeatable entry's children show its items rather than the record.
fn entry_names(component: &str, props: &Map<String, Value>, names: &mut Vec<String>) {
    if let Some(Value::String(name)) = props.get("name") {
        names.push(name.clone());
        return;
    }
    if component == "Section" && props.get("lazy").is_some_and(Value::is_string) {
        return;
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            entry_names(component, props, names);
        }
    }
}

fn record_keys(schema: &schema::Resource) -> impl Iterator<Item = String> {
    [
        Some(schema.record_route_key_name.clone()),
        schema.record_title_attribute.clone(),
    ]
    .into_iter()
    .flatten()
}

/// The name of the field that a form's component draws from `props`: its own, or the relation's whose
/// record a layout edits, whose fields are that record's.
pub(crate) fn field_name(props: &Map<String, Value>) -> Option<&str> {
    let related = || props.get("relationship")?.get("name")?.as_str();
    props.get("name").and_then(Value::as_str).or_else(related)
}

// A repeater's children fill its items rather than the record.
fn form_attributes(component: &str, props: &Map<String, Value>, names: &mut Vec<String>) {
    // Whatever the host calls its own component, which says whether it is an entry.
    let is_entry = match props.get("custom") {
        Some(custom) => custom == "entry",
        None => component.ends_with("Entry"),
    };
    let is_password = component == "TextInput" && props.get("type") == Some(&"password".into());
    if let Some(name) = field_name(props) {
        if !is_entry && !is_password {
            names.push(name.to_owned());
        }
        return;
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            form_attributes(component, props, names);
        }
    }
}

fn unique(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut unique = Vec::new();
    for name in names {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An entry of the host's, whose name doesn't say that it is one.
    struct Rating;

    impl crate::custom::CustomEntry for Rating {
        const COMPONENT: &'static str = "Rating";

        type Props = ();
        type Value = i32;
    }

    fn post_schema(record_title_attribute: Option<&str>) -> schema::Resource {
        use crate::custom::CustomEntry;
        use crate::entries::{CodeEntry, TextEntry};
        use crate::form::{Form, Grid, TextInput, Textarea};
        use crate::model_column::fixtures::Post;
        use crate::table::{Table, TextColumn};

        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Grid::new().schema((Textarea::new(Post::BODY), TextEntry::new(Post::CREATED_AT))),
            TextEntry::computed("notice", |_| "Shown as it is."),
            CodeEntry::new(Post::SECRET),
            Rating::new(Post::VIEWS, ()),
        ));
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).description(Post::BODY),
            TextColumn::new(Post::ID),
        ));
        schema::Resource {
            v: schema::Version,
            slug: "posts".into(),
            lens: None,
            model_label: "post".into(),
            plural_model_label: "posts".into(),
            navigation_label: "Posts".into(),
            record_route_key_name: "id".into(),
            record_title_attribute: record_title_attribute.map(Into::into),
            form: form.to_schema(),
            infolist: None,
            table: table.to_schema(),
            max_content_width: None,
            form_actions_are_sticky: true,
            without_record_navigation: false,
            autosave: None,
            breadcrumbs: Vec::new(),
            open_to_ai: false,
            icon_nodes: schema::IconNodes::new(),
        }
    }

    #[test]
    fn the_list_receives_the_key_the_title_and_the_table_columns_with_their_descriptions() {
        assert_eq!(index_attributes(&post_schema(None)), ["id", "title", "body"]);
        assert_eq!(
            index_attributes(&post_schema(Some("slug"))),
            ["id", "slug", "title", "body"]
        );
    }

    #[test]
    fn the_edit_page_receives_the_form_fields_but_not_the_entries() {
        assert_eq!(edit_attributes(&post_schema(Some("title"))), ["id", "title", "body"]);
    }

    #[test]
    fn the_edit_page_receives_no_password() {
        use crate::form::{Form, Grid, TextInput};
        use crate::model_column::fixtures::Post;

        let mut schema = post_schema(None);
        schema.form = Form::<Post>::new()
            .components((
                TextInput::new(Post::TITLE).password(),
                Grid::new().schema((TextInput::new(Post::SECRET).email(),)),
            ))
            .to_schema();
        assert_eq!(edit_attributes(&schema), ["id"]);
    }

    #[test]
    fn a_version_columns_value_is_the_records_version() -> laravel::Result<()> {
        use serde_json::json;
        let record = json!({ "id": 1, "title": "Hello", "body": null });
        let updated_at = json!("2026-12-02T10:00:00Z");
        assert_eq!(version_token(Some(updated_at.clone()), &record)?, updated_at);
        assert_eq!(version_token(Some(json!(4)), &record)?, json!(4));
        Ok(())
    }
}
