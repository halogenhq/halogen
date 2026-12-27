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
    url: Option<String>,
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
    let mut results = Vec::new();
    for found in found {
        let keys: Vec<String> = found.records.iter().map(|record| record.key.clone()).collect();
        let pages = match resources
            .iter()
            .find(|resource| resource.identity().slug() == found.resource)
        {
            Some(resource) => toolbox.pages(*resource, &keys).await?,
            None => vec![None; keys.len()],
        };
        for (record, url) in found.records.into_iter().zip(pages) {
            let details = record.details.into_iter();
            results.push(Hit {
                resource: found.resource.clone(),
                key: record.key,
                title: record.title,
                url,
                details: details.map(|(label, value)| (label, Value::String(value))).collect(),
            });
        }
    }
    Ok(Answer {
        about: "the records that the search found".to_owned(),
        value: super::payload(Output { results }),
    })
}
