//! `describe-resources`: the resources that the client reaches, or one of them, with what it may
//! read and write of each, which the model reads before it lists, reads or writes their records.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Answer, Call, Failure, Tool, can, output, reachable, resource_schema, schema};
use crate::Resource;
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::Interface;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Describe resources",
        "Describes the admin panel's resources that you may reach, or the one you name: what each holds, its \
         fields with the JSON Schema of their values and their options, the filters, sorts and search of its \
         list, the JSON Schemas of what create-record and update-record take, its actions, and the tools that \
         apply to it. Call it before you list, read or write a resource's records.",
        schema(json!({ "resource": resource_schema(slugs) }), &[]),
        output(json!({ "resources": { "type": "array", "items": { "type": "object" } } })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: Option<String>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let Arguments { resource } = super::arguments(arguments)?;
    let resources = match resource {
        Some(slug) => vec![call.resource(&slug, Operation::Describe).await?],
        None => {
            let mut resources = Vec::new();
            for resource in reachable(call.panel) {
                if can(call.caller, resource, Operation::Describe).await?.is_allowed() {
                    resources.push(resource);
                }
            }
            resources
        }
    };
    let mut described = Vec::new();
    for resource in resources {
        described.push(describe(call, resource).await?);
    }
    Ok(Answer {
        about: "the description of the resources that you reach".to_owned(),
        value: json!({ "resources": described }),
    })
}

/// What the client may read and write of `resource`.
async fn describe<U: PanelUser>(call: &Call<'_, U>, resource: &dyn Resource<U>) -> Result<Value, Failure> {
    let schema = call.exposed(resource).schema().await?;
    let exposure = Interface::Mcp.exposure(resource);
    let declared = resource.schema().declared();
    let related = call.panel.related_resources(resource);
    let fields: Vec<Value> = schema
        .fields
        .iter()
        .map(|field| {
            let related = related
                .iter()
                .find(|(column, _)| *column == field.name)
                .map(|(_, related)| related.identity().slug());
            json!({
                "name": field.name,
                "label": field.label,
                "schema": field.schema,
                "relatedResource": related,
            })
        })
        .collect();
    let mut tools = Vec::new();
    for tool in Tool::ALL {
        if tool == Tool::SearchRecords && resource.global_search().is_none() {
            continue;
        }
        if can(call.caller, resource, tool.operation()).await?.is_allowed() {
            tools.push(tool.name());
        }
    }
    let create = match tools.contains(&Tool::CreateRecord.name()) {
        false => Value::Null,
        true if !schema.create_requires.is_empty() => {
            tools.retain(|&tool| tool != Tool::CreateRecord.name());
            json!({
                "unavailable": format!(
                    "A record can't be created here: it requires {}, which only the panel's pages fill.",
                    schema.create_requires.join(", ")
                ),
            })
        }
        true => schema.create,
    };
    let update = match tools.contains(&Tool::UpdateRecord.name()) {
        true => schema.update,
        false => Value::Null,
    };
    let actions: Vec<Value> = schema
        .actions
        .iter()
        .map(|action| {
            json!({
                "name": action.name,
                "runsOn": action.target.as_str(),
                "destructive": action.is_destructive,
                "input": action.input,
            })
        })
        .collect();
    Ok(json!({
        "resource": resource.identity().slug(),
        "label": resource.navigation().navigation_label(),
        "recordLabel": resource.identity().labels().model_label.text(),
        "description": exposure.description(),
        "key": declared.record_route_key_name,
        "titleAttribute": declared.record_title_attribute,
        "fields": fields,
        "filters": schema.filters,
        "sorts": schema.sorts,
        "search": { "searchable": schema.is_searchable, "columns": schema.search_columns },
        "create": create,
        "update": update,
        "actions": actions,
        "tools": tools,
    }))
}
