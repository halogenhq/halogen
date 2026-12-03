use laravel::prelude::*;

use crate::http::PanelUser;
use crate::schema::Status;
use crate::{Notification, Panel, TableQuery};

/// Downloads the list's records as a CSV file, as the list's query string, the same as the list
/// page's, selects them: its search, filters, tab and sort, with the table's defaults. The resource
/// reads and streams them a page at a time during the request (see [`crate::export`]).
///
/// A list that matches more records than the export's row cap isn't exported: the list opens again,
/// with a toast that asks to narrow it. The panel's access rule is checked again before the first
/// byte, since counting the records may have taken long enough for it to change.
pub async fn show<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    let query_string = request.uri().query().unwrap_or_default();
    let query = TableQuery::parse(query_string).with_defaults(&resource.schema().table, query_string);
    let export = resource
        .export(&user, query)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if export.is_above_row_cap() {
        let (rows, cap) = (export.rows(), export.row_cap());
        Notification::new(panel.trans("exports.too_many_rows.title", &[]))
            .body(panel.trans("exports.too_many_rows.body", &[("rows", &rows), ("max", &cap)]))
            .status(Status::Danger)
            .send()?;
        let list = match query_string {
            "" => format!("/{slug}"),
            query => format!("/{slug}?{query}"),
        };
        return Ok(Redirect::to(panel.url(&list)).into_response());
    }
    panel.access.check(&user).await?.authorize()?;
    Ok(export.download(format!("{slug}.csv")).into_response())
}
