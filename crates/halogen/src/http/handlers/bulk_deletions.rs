use std::collections::BTreeSet;

use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;

use crate::http::PanelUser;
use crate::schema::Status;
use crate::{Notification, Panel, TableQuery};

/// The most records one bulk delete takes, whether listed in `keys` or matched with `all`.
const MAX_BULK_DELETIONS: u64 = 1000;

/// The records to delete: the route keys in `keys`, or with `all`, every record that the table's
/// search and filters in the query string match, as the "select all" banner offers.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct BulkDeletion {
    #[serde(default)]
    #[validate(max_items(1000))]
    keys: Vec<String>,
    #[serde(default)]
    all: bool,
}

/// Deletes the selected records under the `delete` policy of each, and reports what it skipped
/// rather than failing the whole selection. The panel's middleware authenticates the request.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    input: ValidRequest<BulkDeletion>,
) -> laravel::Result<Redirect> {
    let resource = panel.find(&slug)?;
    let (input, request) = input.into_parts();
    let keys = if input.all {
        let query = TableQuery::parse(request.uri().query().unwrap_or_default());
        let keys = resource.matching_keys(&user, query, MAX_BULK_DELETIONS + 1).await?;
        if keys.len() as u64 > MAX_BULK_DELETIONS {
            Notification::new(panel.trans("bulk_deletions.too_many", &[("max", &MAX_BULK_DELETIONS)]))
                .status(Status::Danger)
                .send()?;
            return Ok(Redirect::back());
        }
        keys
    } else {
        input.keys.into_iter().collect::<BTreeSet<_>>().into_iter().collect()
    };
    let deleted = resource.destroy_many(&user, &keys, panel.database_transactions).await?;
    let skipped = keys.len() as u64 - deleted;
    let status = if deleted == 0 && skipped > 0 {
        Status::Danger
    } else {
        Status::Success
    };
    let summary = match skipped {
        0 => panel.trans("bulk_deletions.deleted", &[("deleted", &deleted)]),
        _ => panel.trans(
            "bulk_deletions.deleted_and_skipped",
            &[("deleted", &deleted), ("skipped", &skipped)],
        ),
    };
    Notification::new(summary).status(status).send()?;
    Ok(Redirect::back())
}
