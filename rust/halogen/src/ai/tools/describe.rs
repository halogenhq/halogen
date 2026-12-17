use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{Answer, Call, Failure, allowed, can, reachable, run_action, unknown_resource};
use crate::ai::{Operation, Tool};
use crate::resource::exposed::Interface;
use crate::schema::TableGroup;
use crate::{PanelUser, Resource};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Output {
    #[schemars(with = "Vec<rmcp::model::JsonObject>")]
    resources: Vec<Value>,
    #[schemars(with = "Vec<rmcp::model::JsonObject>")]
    panel_actions: Vec<Value>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
    let Arguments { resource } = arguments;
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
        value: super::payload(Output {
            resources: described,
            panel_actions,
        }),
    })
}

async fn describe<U: PanelUser>(call: &Call<'_, U>, resource: &dyn Resource<U>) -> Result<Value, Failure> {
    let schema = call.exposed(resource).schema().await?;
    let exposure = Interface::Ai.exposure(resource);
    let declared = resource.schema().declared();
    let related = call.panel.related_resources(resource);
    let form = resource.schema().form_fields();
    let fields: Vec<Value> = schema
        .fields
        .iter()
        .map(|field| {
            let morph = form
                .iter()
                .filter(|declared| declared.name() == field.name)
                .find_map(|declared| declared.morph());
            let related = related
                .iter()
                .find(|(column, _)| *column == field.name && morph.is_none())
                .map(|(_, related)| related.identity().slug());
            let mut described = json!({
                "name": field.name,
                "label": field.label,
                "schema": field.schema,
                "relatedResource": related,
            });
            if let Some(morph) = morph {
                described["relatedResources"] = morph
                    .types
                    .iter()
                    .filter_map(|(kind, options)| {
                        let related = call.panel.resource_of(options.model()?)?;
                        Some(((*kind).to_owned(), Value::from(related.identity().slug())))
                    })
                    .collect::<Map<String, Value>>()
                    .into();
            }
            described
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
    let create = if !tools.contains(&Tool::CreateRecord.name()) {
        Value::Null
    } else if schema.create_requires.is_empty() {
        schema.create
    } else {
        tools.retain(|&tool| tool != Tool::CreateRecord.name());
        json!({
            "unavailable": format!(
                "A record can't be created here: it requires {}, which only the panel's pages fill.",
                schema.create_requires.join(", ")
            ),
        })
    };
    let update = if tools.contains(&Tool::UpdateRecord.name()) {
        schema.update
    } else {
        Value::Null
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
    let mut reads: Vec<Value> = declared
        .table
        .tabs
        .iter()
        .map(|tab| json!({ "name": tab.name, "label": tab.label }))
        .collect();
    for lens in resource.navigation().lenses() {
        if let Some(shown) = resource.lens(lens.name()) {
            let schema = call.exposed(&*shown).schema().await?;
            reads.push(json!({
                "name": lens.name(),
                "label": lens.label(),
                "filters": schema.filters,
                "sorts": schema.sorts,
                "groups": groups(&schema.groups),
                "search": { "searchable": schema.is_searchable, "columns": schema.search_columns },
            }));
        }
    }
    Ok(json!({
        "resource": resource.identity().slug(),
        "label": resource.navigation().navigation_label(),
        "recordLabel": resource.identity().labels().model_label.text(),
        "description": exposure.description(),
        "key": declared.record_route_key_name,
        "titleAttribute": declared.record_title_attribute,
        "parent": parent,
        "fields": fields,
        "reads": reads,
        "filters": schema.filters,
        "sorts": schema.sorts,
        "groups": groups(&schema.groups),
        "search": { "searchable": schema.is_searchable, "columns": schema.search_columns },
        "create": create,
        "update": update,
        "actions": actions,
        "tools": tools,
    }))
}

fn groups(groups: &[TableGroup]) -> Vec<Value> {
    groups
        .iter()
        .map(|group| json!({ "name": group.name, "label": group.label }))
        .collect()
}
