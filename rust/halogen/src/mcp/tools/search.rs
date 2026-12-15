//! `search-records`: the panel's global search (P12) across the resources that the client reaches,
//! with each record's resource and key, which get-record reads.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Answer, Call, Failure, can, reachable};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::{self, Interface};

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

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
    let Arguments { query } = arguments;
    let mut resources = Vec::new();
    for resource in reachable(call.panel).filter(|resource| resource.global_search().is_some()) {
        if can(call.caller, resource, Operation::Search).await?.is_allowed() {
            resources.push(resource);
        }
    }
    let found = exposed::search(&call.caller.ai.user, &resources, Interface::Mcp, &query).await?;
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
