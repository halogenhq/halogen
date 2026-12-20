use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use laravel::inertia::ScrollMetadata;
use laravel::pagination::CursorPaginator;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::pages::Listing;
use super::records::Records;

// The framework's cursor tells the values that its record's order compares, which a list may mask or never show, and
// reads the records around any others that a request writes in one. So a list's cursors travel sealed, each for the
// list that gave it.
#[derive(Serialize, Deserialize)]
struct ListCursor {
    panel: Option<String>,
    resource: String,
    cursor: String,
}

impl ListCursor {
    fn seal(resource: &str, cursor: String) -> laravel::Result<String> {
        let sealed = laravel::crypt::encrypt(&Self {
            panel: crate::panel::current_id(),
            resource: resource.to_owned(),
            cursor,
        })?;
        Ok(URL_SAFE_NO_PAD.encode(STANDARD.decode(sealed)?))
    }

    // `None` for text that isn't a cursor of this list, which reads as its first page.
    fn open(resource: &str, sealed: &str) -> Option<String> {
        let sealed = STANDARD.encode(URL_SAFE_NO_PAD.decode(sealed).ok()?);
        let opened: Self = laravel::crypt::decrypt(&sealed).ok()?;
        (opened.panel == crate::panel::current_id() && opened.resource == resource).then_some(opened.cursor)
    }
}

// A page of a cursor-paginated list, with the cursors around it as the client gets them.
#[derive(Debug)]
pub(crate) struct CursorPage {
    page: CursorPaginator<()>,
    requested: Option<String>,
    previous: Option<String>,
    next: Option<String>,
}

impl CursorPage {
    pub(super) async fn read(
        resource: &str,
        listing: &Listing<'_>,
        per_page: u64,
        requested: Option<String>,
    ) -> laravel::Result<(Records, Self)> {
        let cursor = requested
            .as_deref()
            .and_then(|sealed| ListCursor::open(resource, sealed));
        let (records, page) = listing.cursor_page(per_page, cursor).await?;
        let seal = |cursor: Option<String>| cursor.map(|cursor| ListCursor::seal(resource, cursor)).transpose();
        Ok((
            records,
            Self {
                requested,
                previous: seal(page.previous_cursor())?,
                next: seal(page.next_cursor())?,
                page,
            },
        ))
    }

    pub(super) fn with_query_string(self) -> Self {
        Self {
            page: self.page.with_query_string(),
            ..self
        }
    }

    pub(super) fn scroll(&self) -> ScrollMetadata {
        let current = self.requested.clone().filter(|_| !self.page.on_first_page());
        ScrollMetadata::cursors(
            self.page.cursor_name(),
            self.previous.clone(),
            self.next.clone(),
            current,
        )
    }

    pub(super) fn fill(self, row: impl FnMut(()) -> Option<Value>) -> laravel::Result<Value> {
        let page = &self.page;
        let edges = [
            ("next", self.next, page.next_cursor(), page.next_page_url()),
            ("prev", self.previous, page.previous_cursor(), page.previous_page_url()),
        ];
        let mut filled = serde_json::to_value(self.page.map(row))?;
        for (edge, sealed, cursor, url) in edges {
            let (Some(sealed), Some(cursor), Some(url)) = (sealed, cursor, url) else {
                continue;
            };
            filled[format!("{edge}_page_url")] = Value::String(url.replace(&cursor, &sealed));
            filled[format!("{edge}_cursor")] = Value::String(sealed);
        }
        Ok(filled)
    }
}
