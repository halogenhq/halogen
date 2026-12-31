use std::time::{Duration, Instant};

use laravel::task;

use super::Interface;
use crate::panel::AnyPanel;
use crate::resource::asked_text;
use crate::{PanelUser, Resource};

const SEARCH_BUDGET: Duration = Duration::from_secs(2);
const SEARCH_CONCURRENCY: usize = 4;

const MAX_SEARCH_LENGTH: usize = 1_000;

/// A record that [`ResourceGlobalSearch::search_records`](crate::resource::ResourceGlobalSearch::search_records)
/// finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundRecord {
    /// The record's route key.
    pub key: String,
    /// The record's title, as the global search shows it.
    pub title: String,
    /// The details that the global search shows under the title, by label.
    pub details: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FoundRecords {
    pub(crate) resource: String,
    pub(crate) records: Vec<FoundRecord>,
}

pub(crate) async fn search<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resources: &[&dyn Resource<U>],
    interface: Interface,
    search: &str,
) -> laravel::Result<Vec<FoundRecords>> {
    let search: String = asked_text(search).chars().take(MAX_SEARCH_LENGTH).collect();
    let search = search.trim_end();
    if search.is_empty() {
        return Ok(Vec::new());
    }
    let search = panel.search_text(search);
    let deadline = Instant::now() + SEARCH_BUDGET;
    let found = task::map(
        resources.iter(),
        SEARCH_CONCURRENCY,
        async |resource: &&dyn Resource<U>| {
            let Some(searchable) = resource.global_search() else {
                return Ok::<_, laravel::Error>(None);
            };
            let excluded = interface.exposure(*resource).excluded_fields();
            let left = deadline.saturating_duration_since(Instant::now());
            match task::timeout(left, searchable.search_records(user, search, excluded)).await {
                Ok(records) => Ok(Some(FoundRecords {
                    resource: resource.identity().slug().to_owned(),
                    records: records?,
                })),
                Err(_) => {
                    tracing::warn!(
                        resource = resource.identity().slug(),
                        "a client's search left out a resource whose query ran over its budget"
                    );
                    Ok(None)
                }
            }
        },
    )
    .await?;
    Ok(found
        .into_iter()
        .flatten()
        .filter(|found| !found.records.is_empty())
        .collect())
}
