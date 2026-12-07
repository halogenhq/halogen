use serde::Serialize;

#[derive(halogen::Row, Serialize)]
pub struct CrawlError {
    pub url: String,
    pub clicks: i64,
}

fn main() {}
