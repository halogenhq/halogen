use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Answer, Refusal, Toolbox};
use crate::PanelUser;
use crate::ai::Operation;
use crate::records::Interface;
use crate::records::search::search;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    #[schemars(length(min = 1, max = 1000))]
    query: String,
}

#[derive(Serialize, JsonSchema)]
pub(super) struct Output {
    results: Vec<Hit>,
}

#[derive(Serialize, JsonSchema)]
struct Hit {
    resource: String,
    key: String,
    title: String,
    details: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(toolbox: &Toolbox<'_, U>, arguments: Arguments) -> Result<Answer, Refusal> {
    let Arguments { query } = arguments;
    let mut resources = Vec::new();
    for resource in toolbox
        .reachable()
        .filter(|resource| resource.global_search().is_some())
    {
        if toolbox.can(resource, Operation::Search).await?.is_allowed() {
            resources.push(resource);
        }
    }
    let found = search(toolbox.panel, toolbox.user, &resources, Interface::Ai, &query).await?;
    let results: Vec<Hit> = found
        .into_iter()
        .flat_map(|found| {
            let resource = found.resource;
            found.records.into_iter().map(move |record| {
                let details: Map<String, Value> = record
                    .details
                    .into_iter()
                    .map(|(label, value)| (label, Value::String(value)))
                    .collect();
                Hit {
                    resource: resource.clone(),
                    key: record.key,
                    title: record.title,
                    details,
                }
            })
        })
        .collect();
    Ok(Answer {
        about: "the records that the search found".to_owned(),
        value: super::payload(Output { results }),
    })
}
