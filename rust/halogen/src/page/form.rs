use std::any::Any;
use std::collections::BTreeMap;

use laravel::auth::Access;
use serde_json::{Map, Value};

use crate::action::Input;
use crate::form::item_passwords::{ItemPasswords, leave_item_passwords_out};
use crate::form::{
    FieldAccess, FormSpec, Operation, ViewableFiles, download_urls, file_details, file_urls, item_form_fields,
};
use crate::resource::{ErasedRecord, RecordOptions};
use crate::schema::props::{FileDetailsByPath, FileUrls};

// A page's data has no table, and only a resource's form serves its selects' modals.
pub(super) fn field_problems(name: &str, form: &FormSpec) -> Vec<String> {
    let fields = form
        .fields()
        .map(|field| (field.name().to_owned(), field))
        .chain(item_form_fields(form.fields()));
    fields
        .filter_map(|(path, field)| {
            let options = field.relationship();
            let need = if field.is_unique() && !field.has_unique_in() {
                "a `unique` rule needs a table: name the column it checks with `unique_in`"
            } else if options.is_some_and(|options| options.model().is_none()) {
                "its related model is unknown, so no resource can serve its options: list them with `options`"
            } else if field.record_options().any(RecordOptions::opens_option_form) {
                "a page serves no option form: create and edit the record on its resource's pages"
            } else if field.record_options().any(RecordOptions::has_table_select) {
                "a page serves no table to choose from: drop `table_select`, and let the select search its options"
            } else {
                return None;
            };
            Some(field.site().of(format!("{name} can't show `{path}`: {need}")))
        })
        .collect()
}

// A form without a table of its own refuses a `unique` field without `unique_in` before it validates.
pub(crate) fn unique_in<'a>(
    form: &'a FormSpec,
    record: Option<&'a (dyn Any + Send + Sync)>,
) -> impl FnMut(&'static str) -> laravel::validation::Rule + 'a {
    move |name| {
        form.fields()
            .find(|field| field.name() == name)
            .and_then(|field| field.unique_in_rule(record))
            .expect("a form without a table refuses a `unique` field without `unique_in`")
    }
}

#[derive(Default)]
pub(crate) struct MountedRecord {
    pub(crate) record: Map<String, Value>,
    pub(crate) file_urls: FileUrls,
    pub(crate) download_urls: FileUrls,
    pub(crate) file_details: Option<FileDetailsByPath>,
    pub(crate) entry_urls: BTreeMap<String, String>,
}

pub(crate) async fn mounted_record<D: Input + Sync>(
    form: &FormSpec,
    operation: Operation,
    data: D,
    access: &FieldAccess,
) -> laravel::Result<MountedRecord> {
    let mut attributes = object(serde_json::to_value(&data)?)?;
    // An entry reads the attributes too, so a password and a `Secret`, which no read returns, leave them before
    // either, with a field or without one.
    for field in form.fields().filter(|field| field.is_password()) {
        attributes.remove(field.name());
    }
    if let Some(Value::Object(properties)) = D::json_schema().get("properties") {
        for (name, property) in properties {
            if property.get("writeOnly") == Some(&Value::Bool(true)) {
                attributes.remove(name);
            }
        }
    }
    let mut entries = form
        .entry_states(operation, &ErasedRecord::new("", &data), &attributes, access, true)
        .await?;
    leave_item_passwords_out(form.fields(), &mut entries.values);
    let passwords = ItemPasswords::of(form.fields())?.map(|passwords| (passwords, attributes.clone()));
    let fields: Vec<&str> = form.fields().map(|field| field.name()).collect();
    let shown = attributes
        .into_iter()
        .filter(|(name, _)| fields.contains(&name.as_str()))
        .collect();
    let mut record = object(form.format_states(Value::Object(shown))?)?;
    if let Some((passwords, stored)) = &passwords {
        passwords.hide(&mut record, stored);
    }
    record.extend(entries.values);
    access.unseen().leave_out_of(&mut record);
    access.unseen().leave_out_of_urls(&mut entries.urls);
    let shown = Value::Object(record.clone());
    Ok(MountedRecord {
        file_urls: file_urls(form.fields(), &shown, &ViewableFiles::all()).await?,
        download_urls: download_urls(form.fields(), &shown, &ViewableFiles::all()).await?,
        file_details: file_details(form.fields(), &shown, &ViewableFiles::all()).await?,
        record,
        entry_urls: entries.urls,
    })
}

pub(crate) fn denial(access: Access) -> Option<String> {
    access.authorize().err().map(|error| error.to_string())
}

pub(crate) fn object(value: Value) -> laravel::Result<Map<String, Value>> {
    match value {
        Value::Object(object) => Ok(object),
        _ => Err(laravel::Error::msg("a page's data must serialize to a JSON object")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pages_unique_field_names_its_table_and_its_selects_open_no_modal() {
        use crate::form::{Form, Select, TextInput, Textarea};
        use crate::model_column::fixtures::{Post, User};

        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).unique(),
            Textarea::new(Post::BODY).unique_in(User::EMAIL),
            Select::relationship(Post::ID, User::NAME).create_option_form(),
        ));
        assert_eq!(
            field_problems("The `settings` page", &form.spec),
            [
                "The `settings` page can't show `title`: a `unique` rule needs a table: name the column it checks \
                 with `unique_in`",
                "The `settings` page can't show `id`: a page serves no option form: create and edit the record on \
                 its resource's pages",
            ]
        );
        assert!(form.fields().nth(1).unwrap().unique_in_rule(None).is_some());
    }

    #[test]
    fn a_denial_shows_its_own_message() {
        assert_eq!(denial(Access::allow()), None);
        assert_eq!(
            denial(Access::deny("Only editors change the settings.")).as_deref(),
            Some("Only editors change the settings."),
        );
    }
}
