//! What a page's form shares, a schema page's and a record page's: what its fields need that a page
//! hasn't, its `unique` rules, what it shows of the mounted data, and the files that its save keeps
//! until the save's transaction ends.

use std::any::Any;
use std::collections::BTreeMap;

use laravel::auth::Access;
use serde_json::{Map, Value};

use crate::action::Input;
use crate::form::{FieldAccess, Form, Operation, StoredFiles, file_urls, item_form_fields};

/// What keeps the fields of `form`, a page's, from showing, each naming the page `name`: a `unique`
/// rule without the column that `unique_in` names, since a page's data has no table, a relationship
/// select whose related model is unknown, so that no resource can serve its options, and one that
/// opens an option form, which only a resource's form serves.
pub(super) fn field_problems<M: 'static>(name: &str, form: &Form<M>) -> Vec<String> {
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
                "its related model is unknown, so no resource can serve its options"
            } else if options.is_some_and(|options| options.has_create_option_form() || options.has_edit_option_form())
            {
                "a page serves no option form: create and edit the record on its resource's pages"
            } else {
                return None;
            };
            Some(format!("{name} can't show `{path}`: {need}"))
        })
        .collect()
}

/// The `unique` rules of `form`'s fields, which their `unique_in` name, ignoring `record`, the
/// record that the form edits, when it is a record of the column's model. A form without a table of
/// its own, a page's, an action modal's or an auth page's, refuses a `unique` field without
/// `unique_in` before it validates.
pub(crate) fn unique_in<'a, M: 'static>(
    form: &'a Form<M>,
    record: Option<&'a (dyn Any + Send + Sync)>,
) -> impl FnMut(&'static str) -> laravel::validation::Rule + 'a {
    move |name| {
        form.fields()
            .find(|field| field.name() == name)
            .and_then(|field| field.unique_in_rule(record))
            .expect("a form without a table refuses a `unique` field without `unique_in`")
    }
}

/// What a page's form shows of `data`, its mounted data: the form's fields other than passwords,
/// with the states of its entries and without the fields hidden from the user, then the URLs of the
/// files that its file fields hold and the URLs of its entries.
pub(crate) async fn mounted_record<D: Input>(
    form: &Form<D>,
    operation: Operation,
    data: D,
    access: &FieldAccess,
) -> laravel::Result<(Map<String, Value>, Map<String, Value>, BTreeMap<String, String>)> {
    let attributes = object(serde_json::to_value(&data)?)?;
    let entries = form.entry_states(operation, &data, &attributes)?;
    let fields: Vec<&str> = form
        .fields()
        .filter(|field| !field.is_password())
        .map(|field| field.name())
        .collect();
    let shown = attributes
        .into_iter()
        .filter(|(name, _)| fields.contains(&name.as_str()))
        .collect();
    let mut record = object(form.format_states(Value::Object(shown))?)?;
    record.extend(entries.values);
    access.hide_in(&mut record);
    let urls = file_urls(form.fields(), &Value::Object(record.clone()), true).await?;
    Ok((record, urls, entries.urls))
}

/// Settles the files that a save kept in `stored` once its transaction has ended: commits them,
/// which deletes the uploads and the files the record no longer holds, when it `committed`, or else
/// deletes the copies it stored, as a rollback or a failed `COMMIT` left no row that holds them.
pub(crate) async fn settle(stored: Option<StoredFiles>, committed: bool) -> laravel::Result<()> {
    let Some(files) = stored else {
        return Ok(());
    };
    if committed {
        return files.commit().await;
    }
    files.discard().await;
    Ok(())
}

/// Whether a save whose transaction ended with `outcome` wrote its rows: it succeeded, or it
/// committed and the work that waited for the commit failed.
pub(crate) fn has_committed<T>(outcome: &laravel::Result<T>) -> bool {
    match outcome {
        Ok(_) => true,
        Err(error) => error.is::<laravel::db::AfterCommitError>(),
    }
}

/// The message of `access`'s denial, which the page shows above its read-only form.
pub(crate) fn denial(access: Access) -> Option<String> {
    access.authorize().err().map(|error| error.to_string())
}

/// A page's data as a JSON object, which a struct that derives `halogen::Input` always is.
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
    fn a_pages_unique_field_names_its_table_and_its_selects_open_no_option_form() {
        use crate::form::{Select, TextInput, Textarea};
        use crate::model_column::fixtures::{Post, User};

        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).unique(),
            Textarea::new(Post::BODY).unique_in(User::EMAIL),
            Select::relationship(Post::ID, User::NAME).create_option_form(),
        ));
        assert_eq!(
            field_problems("The `settings` page", &form),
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
    fn a_save_settles_its_files_as_its_transaction_ended() {
        assert!(has_committed(&Ok(())));
        // A save that failed, or whose `COMMIT` failed, rolled back: its copies go, and its uploads stay.
        assert!(!has_committed::<()>(&Err(laravel::abort(422))));
        assert!(!has_committed::<()>(&Err(laravel::Error::msg(
            "could not serialize access"
        ))));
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
