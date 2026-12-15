use halogen::table::{Row, SourcePage, SourceQuery, Table, TableSource, TextColumn, source_problems};
use serde::Serialize;

/// A crawl error that a search engine's API reports, keyed by its URL.
#[derive(halogen::Row, Serialize)]
pub struct CrawlError {
    #[row(key)]
    pub url: String,
    pub clicks: i64,
    pub detected_on: Option<String>,
}

struct Report;

impl TableSource<()> for Report {
    type Row = CrawlError;

    const SORTABLE: &'static [&'static str] = &["clicks", "url"];

    async fn records(&self, _query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<CrawlError>> {
        Ok(SourcePage {
            rows: Vec::new(),
            total: Some(0),
        })
    }
}

#[test]
fn a_row_is_keyed_by_its_field() {
    let table = Table::<CrawlError>::new().columns((
        TextColumn::new(CrawlError::url),
        TextColumn::new(CrawlError::clicks).sortable(),
        TextColumn::new(CrawlError::detected_on),
    ));
    assert_eq!(<CrawlError as Row>::KEY, "url");
    assert!(source_problems::<(), Report>("The crawl errors", &table).is_empty());
}
