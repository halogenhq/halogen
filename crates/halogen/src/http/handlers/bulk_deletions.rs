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
            Notification::new(format!(
                "Select at most {MAX_BULK_DELETIONS} records to delete at once."
            ))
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
    Notification::new(summary(deleted, skipped)).status(status).send()?;
    Ok(Redirect::back())
}

fn summary(deleted: u64, skipped: u64) -> String {
    match skipped {
        0 => format!("Deleted {deleted}."),
        _ => format!("Deleted {deleted}, skipped {skipped}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_what_was_deleted_and_skipped() {
        assert_eq!(summary(4, 0), "Deleted 4.");
        assert_eq!(summary(4, 1), "Deleted 4, skipped 1.");
        assert_eq!(summary(0, 2), "Deleted 0, skipped 2.");
    }
}
