//! A plugin's related value, which a field took with `CustomField::related`, as the write path asks every related
//! value: the engine erases the plugin's typed [`RelatedValue`](crate::form::RelatedValue).

use std::any::Any;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::InvalidInput;
use schemars::Schema;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::related_values::{RelatedFiles, RelatedValue, RelatedWrite, Taken};
use super::writer::Writer;
use super::writes::EditForm;
use crate::PolicyAbility;
use crate::events::FieldChange;
use crate::form::input::{FormInput, FormValue};
use crate::form::spec::FormSpec;
use crate::form::{Check, FileRules, ItemKeys, Offer, Read, RelatedAbility, Save};
use crate::panel::Decider;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::CheckboxListOptions;
use crate::table::option_text;

pub(crate) struct PluginValue<M, R> {
    name: &'static str,
    value: Arc<R>,
    model: PhantomData<fn() -> M>,
}

impl<M, R> PluginValue<M, R> {
    pub(crate) fn new(name: &'static str, value: Arc<R>) -> Self {
        Self {
            name,
            value,
            model: PhantomData,
        }
    }
}

impl<M, R> fmt::Debug for PluginValue<M, R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PluginValue")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<M, R> RelatedValue for PluginValue<M, R>
where
    M: Any + Send + Sync,
    R: crate::form::RelatedValue<M>,
{
    fn name(&self) -> &'static str {
        self.name
    }

    fn abilities(&self) -> Vec<(PolicyAbility, Decider)> {
        self.value
            .abilities()
            .into_iter()
            .filter_map(RelatedAbility::named)
            .collect()
    }

    fn problems(&self) -> Vec<String> {
        self.value.problems()
    }

    // A field that formats its state otherwise holds what its value doesn't read, which versions as it is.
    fn versioned(&self, value: Value) -> Value {
        match serde_json::from_value::<R::Value>(value.clone()) {
            Ok(typed) => self.value.version(&typed),
            Err(_) => value,
        }
    }

    fn options<'a>(
        &'a self,
        record: Option<&'a ErasedRecord<'a>>,
        user: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, Option<CheckboxListOptions>> {
        Box::pin(async move {
            if !R::OPTIONS {
                return Ok(None);
            }
            let record = record.map(ErasedRecord::downcast_ref::<M>).transpose()?;
            let offer = Offer {
                field: self.name,
                user,
                locale: crate::i18n::locale(),
            };
            Ok(Some(self.value.options(record, &offer).await?.into_schema()))
        })
    }

    fn load<'a>(&'a self, _: &'a EditForm<'a>, record: &'a ErasedRecord<'a>, _: bool) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async move {
            let record = record.downcast_ref::<M>()?;
            let read = Read::current().await;
            let value = self.value.load(&[record], &read).await?.into_iter().next();
            let value = value.ok_or_else(|| {
                laravel::Error::msg(format!(
                    "the `{}` field's `load` gave no value for its record",
                    self.name
                ))
            })?;
            Ok(Some(serde_json::to_value(value)?))
        })
    }

    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        record: Option<&'a ErasedRecord<'a>>,
        stored: Option<&'a Map<String, Value>>,
        files: &'a RelatedFiles,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let Some(sent) = input.value(self.name) else {
                return Ok(());
            };
            let value = decode::<R::Value>(self.name, sent.clone())?;
            if let Some(options) = self.options(record, writer.user().as_any()).await? {
                let held = stored
                    .and_then(|stored| stored.get(self.name))
                    .map(texts)
                    .unwrap_or_default();
                offered(form, self.name, &options, &held, &texts(sent)).await?;
            }
            let record = record.map(ErasedRecord::downcast_ref::<M>).transpose()?;
            let check = Check {
                field: self.name,
                user: writer.user().as_any(),
                creates: stored.is_none(),
                locale: crate::i18n::locale(),
                files: Some(files),
                rules: uploads_of(form, self.name),
            };
            self.value.check(record, &value, &check).await
        })
    }

    fn take(&self, _: &EditForm<'_>, form: &mut FormInput, _: &ItemKeys) -> Option<Taken> {
        form.take::<Sent>(self.name).map(|value| Box::new(value) as Taken)
    }

    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let sent = *taken
                .downcast::<Value>()
                .map_err(|_| laravel::Error::msg("a plugin's related value takes the JSON of its field"))?;
            let value = decode::<R::Value>(self.name, sent)?;
            let record = write.record.downcast_ref::<M>()?;
            let change = self.value.save(record, value, &saving(self.name, write)).await?;
            Ok(change.map(|change| FieldChange {
                field: self.name.to_owned(),
                label: None,
                old: change.old,
                new: change.new,
                ..FieldChange::default()
            }))
        })
    }

    fn replicate<'a>(&'a self, write: RelatedWrite<'a>, source: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let copy = write.record.downcast_ref::<M>()?;
            let source = source.downcast_ref::<M>()?;
            self.value.replicate(source, copy, &saving(self.name, write)).await
        })
    }

    fn imports(&self) -> bool {
        R::IMPORTS
    }

    fn import<'a>(&'a self, cell: &'a str, user: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let check = Check {
                user,
                creates: true,
                locale: crate::i18n::locale(),
                field: self.name,
                files: None,
                rules: None,
            };
            Ok(serde_json::to_value(self.value.import(cell, &check).await?)?)
        })
    }
}

fn saving<'a>(field: &'static str, write: RelatedWrite<'a>) -> Save<'a> {
    Save {
        user: write.writer.user().as_any(),
        created: write.created,
        locale: crate::i18n::locale(),
        field,
        files: write.files,
        rules: uploads_of(write.edit.form, field),
    }
}

// Each value that a save sends is an option or one that the record holds, and a disabled option one that it holds.
async fn offered(
    form: &FormSpec,
    name: &str,
    options: &CheckboxListOptions,
    held: &[String],
    sent: &[String],
) -> laravel::Result<()> {
    let offered = options
        .options
        .iter()
        .chain(options.option_groups.iter().flat_map(|group| &group.options));
    let values: Vec<&str> = offered.map(|option| option.value.as_str()).collect();
    let refused = sent.iter().any(|value| {
        !held.contains(value) && (!values.contains(&value.as_str()) || options.disabled_options.contains(value))
    });
    if !refused {
        return Ok(());
    }
    let label = form.fields().find(|field| field.name() == name).map_or_else(
        || name.to_owned(),
        |field| field.field_rules().attribute(&field.label()),
    );
    let message = crate::form::with_attribute(&crate::form::word("validation.in").await, &label);
    Err(InvalidInput::new().with(name, message).into())
}

fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(values) => values.iter().filter_map(option_text).collect(),
        value => option_text(value).into_iter().collect(),
    }
}

// The rules of the files that the field `name` of `form` uploads.
fn uploads_of<'a>(form: &'a FormSpec, name: &str) -> Option<&'a FileRules> {
    form.fields()
        .find(|field| field.name() == name)
        .and_then(|field| field.related_uploads())
}

/// The JSON that the input holds under the field's name, which [`decode`] reads as the plugin's value.
struct Sent;

impl FormValue for Sent {
    type Input = Value;

    fn decode(value: Value) -> Option<Value> {
        Some(value)
    }

    fn encode(value: Value) -> Value {
        value
    }

    fn json_schema() -> Schema {
        Schema::default()
    }
}

// A value that isn't one of the field's is its error, a `422`, never a `500`.
fn decode<T: DeserializeOwned>(name: &str, value: Value) -> laravel::Result<T> {
    serde_json::from_value(value).map_err(|_| {
        let mut errors = InvalidInput::new();
        errors.add(name, format!("The {name} field is invalid."));
        errors.into()
    })
}
