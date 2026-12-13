//! `describe-resources`: the resources that the client reaches, or one of them, with what it may
//! read and write of each, which the model reads before it lists, reads or writes their records.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    Answer, Call, Failure, Tool, allowed, can, output, reachable, resource_schema, run_action, schema, unknown_resource,
};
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
    let is_named = resource.is_some();
    let resources = match resource {
        // A nested resource is described without a parent record, whose key its records' calls name.
        Some(slug) => {
            let resource = reachable(call.panel)
                .find(|resource| resource.identity().slug() == slug)
                .ok_or_else(|| unknown_resource(&slug))?;
            allowed(can(call.caller, resource, Operation::Describe).await?, &slug)?;
            vec![resource]
        }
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
        match describe(call, resource).await {
            Ok(description) => described.push(description),
            // A resource whose schema no client reads, as one that a store holds, is left out of the
            // whole panel's description.
            Err(Failure::Tool(error)) if error.code == "not_found" && !is_named => {}
            Err(failure) => return Err(failure),
        }
    }
    let panel_actions: Vec<Value> = run_action::panel_actions(call.panel, call.caller)
        .await?
        .into_iter()
        .map(|action| {
            json!({
                "name": action.name,
                "label": action.label,
                "destructive": action.is_destructive,
                "confirms": action.needs_confirmation(),
                "input": action.input,
            })
        })
        .collect();
    Ok(Answer {
        about: "the description of the resources that you reach".to_owned(),
        value: json!({ "resources": described, "panelActions": panel_actions }),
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
        let reaches = match tool.operation() {
            Some(operation) => can(call.caller, resource, operation).await?.is_allowed(),
            None => !run_action::reached(call.panel, call.caller, resource).await?.is_empty(),
        };
        if reaches {
            tools.push(tool.name());
        }
    }
    let parent = call
        .panel
        .parent_of(resource)
        .map(|parent| json!({ "resource": parent.identity().slug(), "required": true }));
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
                "label": action.label,
                "runsOn": action.target.as_str(),
                "destructive": action.is_destructive,
                "confirms": action.needs_confirmation(),
                "queued": action.is_queued,
                "requiresVersion": action.requires_version,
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
        "parent": parent,
        "fields": fields,
        "reads": declared
            .table
            .tabs
            .iter()
            .map(|tab| json!({ "name": tab.name, "label": tab.label }))
            .collect::<Vec<_>>(),
        "filters": schema.filters,
        "sorts": schema.sorts,
        "groups": declared
            .table
            .groups
            .iter()
            .map(|group| json!({ "name": group.name, "label": group.label }))
            .collect::<Vec<_>>(),
        "search": { "searchable": schema.is_searchable, "columns": schema.search_columns },
        "create": create,
        "update": update,
        "actions": actions,
        "tools": tools,
    }))
}
