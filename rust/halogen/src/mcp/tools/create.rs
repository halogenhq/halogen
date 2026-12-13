//! `create-record`: a record, created through the resource's own create, with its policy, its form's
//! validation, hooks and transaction, and its write events, whose origin names the client.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Answer, Call, Failure, Key};
use crate::ai::Operation;
use crate::http::PanelUser;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The fields to save, by name.
    values: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        values,
    } = arguments;
    let resource = call.resource(&slug, parent, Operation::Create).await?;
    let saved = call.exposed(&*resource).create(values).await?;
    Ok(Answer {
        about: format!("the record that was created in `{slug}`"),
        value: super::payload(super::Saved {
            resource: slug,
            key: saved.key,
            title: saved.title,
        }),
    })
}
