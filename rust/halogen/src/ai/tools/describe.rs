use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{Answer, Refusal, Toolbox, allowed, run_action, unknown_resource};
use crate::ai::{Operation, Tool};
use crate::records::{ActionTarget, Interface};
use crate::resource::pages::table_schema;
use crate::resource::{TableAnswer, shown_lenses};
use crate::schema::TableGroup;
use crate::{PanelUser, Resource};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    resource: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Output {
    #[schemars(with = "Vec<Map<String, Value>>")]
    resources: Vec<Value>,
    #[schemars(with = "Vec<Map<String, Value>>")]
    panel_actions: Vec<Value>,
}

pub(super) async fn call<U: PanelUser>(toolbox: &Toolbox<'_, U>, arguments: Arguments) -> Result<Answer, Refusal> {
    let Arguments { resource } = arguments;
    let is_named = resource.is_some();
    let resources = match resource {
        // A nested resource is described without a parent record, whose key its records' calls name.
        Some(slug) => {
            let resource = toolbox
                .reachable()
                .find(|resource| resource.identity().slug() == slug)
                .ok_or_else(|| unknown_resource(&slug))?;
            allowed(toolbox.can(resource, Operation::Describe).await?, &slug)?;
            vec![resource]
        }
        None => {
            let mut resources = Vec::new();
            for resource in toolbox.reachable() {
                if toolbox.can(resource, Operation::Describe).await?.is_allowed() {
                    resources.push(resource);
                }
            }
            resources
        }
    };
    let mut described = Vec::new();
    for resource in resources {
        match describe(toolbox, resource).await {
            Ok(description) => described.push(description),
            // A resource whose schema no client reads, as one that a store holds, is left out of the
            // whole panel's description.
            Err(Refusal::Tool(error)) if error.code == "not_found" && !is_named => {}
            Err(failure) => return Err(failure),
        }
    }
    let panel_actions: Vec<Value> = run_action::panel_actions(toolbox)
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

async fn describe<U: PanelUser>(toolbox: &Toolbox<'_, U>, resource: &dyn Resource<U>) -> Result<Value, Refusal> {
    let mut schema = toolbox.records(resource).schema().await?;
    tell_related(toolbox, resource, &mut schema.filters).await?;
    let exposure = Interface::Ai.exposure(resource);
    let declared = resource.schema().declared();
    let related = toolbox.panel.related_resources(resource);
    let form = resource.schema().form_fields();
    let mut fields = Vec::with_capacity(schema.fields.len());
    for field in &schema.fields {
        let morph = form
            .iter()
            .filter(|declared| declared.name() == field.name)
            .find_map(|declared| declared.morph());
        let related = match related
            .iter()
            .find(|(column, _)| *column == field.name && morph.is_none())
        {
            Some((_, related)) => reached_slug(toolbox, *related).await?,
            None => None,
        };
        let mut field_description = json!({
            "name": field.name,
            "label": field.label,
            "schema": field.schema,
            "relatedResource": related,
        });
        if let Some(morph) = morph {
            let mut kinds = Map::new();
            for (kind, options) in &morph.types {
                let Some(related) = options.model().and_then(|model| toolbox.panel.resource_of(model)) else {
                    continue;
                };
                if let Some(slug) = reached_slug(toolbox, &**related).await? {
                    kinds.insert((*kind).to_owned(), Value::from(slug));
                }
            }
            field_description["relatedResources"] = kinds.into();
        }
        fields.push(field_description);
    }
    let reached = run_action::reached(toolbox, resource).await?;
    let mut tools = Vec::new();
    for tool in Tool::ALL {
        if tool == Tool::SearchRecords && resource.global_search().is_none() {
            continue;
        }
        let reaches = match tool.operation() {
            Some(operation) => toolbox.can(resource, operation).await?.is_allowed(),
            None => !reached.is_empty() || !super::relationships::reached(toolbox, resource).await?.is_empty(),
        };
        if reaches {
            tools.push(tool.name());
        }
    }
    let relationships = relationships(toolbox, resource).await?;
    let parent = toolbox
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
    let actions: Vec<Value> = reached
        .iter()
        .map(|action| {
            let tool = exposure
                .action_tool(&action.name)
                .filter(|_| action.target != ActionTarget::Records);
            let input = match tool.and_then(|tool| tool.input.as_ref()) {
                Some(mapping) => Some(mapping.schema()),
                None => action.input.clone(),
            };
            json!({
                "name": action.name,
                "label": action.label,
                "description": tool.and_then(|tool| tool.description.as_deref()),
                "runsOn": action.target.as_str(),
                "destructive": action.is_destructive,
                "confirms": action.needs_confirmation(),
                "queued": action.is_queued,
                "requiresVersion": action.requires_version,
                "input": input,
            })
        })
        .collect();
    let tabs: Vec<Value> = table_schema(resource, Some(toolbox.user))
        .await?
        .tabs
        .iter()
        .map(|tab| json!({ "name": tab.name, "label": tab.label }))
        .collect();
    let mut lenses = Vec::new();
    for lens in shown_lenses(resource, toolbox.user).await? {
        if let Some(shown) = resource.lens(lens.name()) {
            let mut schema = toolbox.records(&*shown).schema().await?;
            tell_related(toolbox, &*shown, &mut schema.filters).await?;
            lenses.push(json!({
                "name": lens.name(),
                "label": lens.label(),
                "columns": columns(&*shown, &schema.columns),
                "filters": schema.filters,
                "sorts": schema.sorts,
                "groups": groups(&schema.groups),
                "search": { "searchable": schema.is_searchable, "columns": schema.search_columns },
            }));
        }
    }
    let title_attribute = declared
        .record_title_attribute
        .filter(|attribute| !exposure.excluded_fields().contains(&attribute.as_str()));
    Ok(json!({
        "resource": resource.identity().slug(),
        "label": resource.navigation().navigation_label(),
        "recordLabel": resource.identity().model_label(),
        "description": exposure.description(),
        "key": declared.record_route_key_name,
        "titleAttribute": title_attribute,
        "parent": parent,
        "fields": fields,
        "tabs": tabs,
        "lenses": lenses,
        "columns": columns(resource, &schema.columns),
        "filters": schema.filters,
        "sorts": schema.sorts,
        "groups": groups(&schema.groups),
        "search": { "searchable": schema.is_searchable, "columns": schema.search_columns },
        "create": create,
        "update": update,
        "actions": actions,
        "relationships": relationships,
        "tools": tools,
    }))
}

// The relations whose records run-action links and unlinks, with the actions that their managers offer and the join
// row's values that an attach takes.
async fn relationships<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    resource: &dyn Resource<U>,
) -> Result<Vec<Value>, Refusal> {
    let mut relationships = Vec::new();
    for registered in resource.schema().relation_managers() {
        let manager = registered.manager();
        let relation = manager.relationship();
        if !toolbox
            .can(resource, Operation::Relationship(relation))
            .await?
            .is_allowed()
        {
            continue;
        }
        let related = match toolbox.panel.resource_of(manager.related_model()) {
            Some(related) => reached_slug(toolbox, &**related).await?,
            None => None,
        };
        relationships.push(json!({
            "name": relation,
            "label": manager.title(),
            "relatedResource": related,
            "actions": manager.link_actions(),
            "input": manager.join_row_schema(toolbox.user).await?,
        }));
    }
    Ok(relationships)
}

// Says of each filter of a relationship which resource's records its keys are, to a caller who may describe it.
async fn tell_related<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    resource: &dyn Resource<U>,
    filters: &mut Value,
) -> laravel::Result<()> {
    for (filter, model) in resource.schema().filter_models() {
        let Some(related) = toolbox.panel.resource_of(model) else {
            continue;
        };
        let identity = related.identity();
        if identity.record_key_name() != identity.record_route_key_name() || filters["properties"][filter].is_null() {
            continue;
        }
        if let Some(slug) = reached_slug(toolbox, &**related).await? {
            filters["properties"][filter]["description"] = format!("The key of a `{slug}` record.").into();
        }
    }
    Ok(())
}

// The slug of `related` to a caller who may describe it, as describe-resources lists it: naming a resource that they
// can't describe would disclose it.
async fn reached_slug<'r, U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    related: &'r dyn Resource<U>,
) -> laravel::Result<Option<&'r str>> {
    let slug = related.identity().slug();
    if !toolbox.reachable().any(|resource| resource.identity().slug() == slug) {
        return Ok(None);
    }
    let decision = toolbox.can(related, Operation::Describe).await?;
    Ok(decision.is_allowed().then_some(slug))
}

// The columns of the list that `read` names, in the list's order. A screen names one by them: a program can't tell from
// the fields whether a list shows an author as `user_id` or as `user__name`. The declared table leaves out the columns
// that only some users see.
fn columns<U>(resource: &dyn Resource<U>, read: &[&str]) -> Vec<Value> {
    resource
        .schema()
        .table_schema_for(&TableAnswer::default())
        .columns
        .iter()
        .filter(|column| read.contains(&column.name.as_str()))
        .map(|column| json!({ "name": column.name, "label": column.label }))
        .collect()
}

fn groups(groups: &[TableGroup]) -> Vec<Value> {
    groups
        .iter()
        .map(|group| json!({ "name": group.name, "label": group.label }))
        .collect()
}
