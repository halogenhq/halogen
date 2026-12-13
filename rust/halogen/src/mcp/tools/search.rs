//! `search-records`: the panel's global search (P12) across the resources that the client reaches,
//! with each record's resource and key, which get-record reads.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{Answer, Call, Failure, can, output, reachable, schema};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::{self, Interface};

pub(super) fn definition() -> (&'static str, &'static str, Value, Value) {
    (
        "Search records",
        "Searches the records of every resource that you may search, as the admin panel's global search does, and \
         gives each record found with its resource and key, which get-record reads.",
        schema(
            json!({ "query": { "type": "string", "minLength": 1, "maxLength": 1000 } }),
            &["query"],
        ),
        output(json!({
            "results": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "resource": { "type": "string" },
                        "key": { "type": "string" },
                        "title": { "type": "string" },
                        "details": { "type": "object" },
                    },
                },
            },
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    query: String,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let Arguments { query } = super::arguments(arguments)?;
    let mut resources = Vec::new();
    for resource in reachable(call.panel).filter(|resource| resource.global_search().is_some()) {
        if can(call.caller, resource, Operation::Search).await?.is_allowed() {
            resources.push(resource);
        }
    }
    let found = exposed::search(&call.caller.user, &resources, Interface::Mcp, &query).await?;
    let results: Vec<Value> = found
        .into_iter()
        .flat_map(|found| {
            let resource = found.resource;
            found.records.into_iter().map(move |record| {
                let details: Map<String, Value> = record
                    .details
                    .into_iter()
                    .map(|(label, value)| (label, Value::String(value)))
                    .collect();
                json!({ "resource": resource, "key": record.key, "title": record.title, "details": details })
            })
        })
        .collect();
    Ok(Answer {
        about: "the records that the search found".to_owned(),
        value: json!({ "results": results }),
    })
}
