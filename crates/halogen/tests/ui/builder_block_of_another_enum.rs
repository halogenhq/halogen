mod support;

use halogen::form::{Builder, Form};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HeadingBlock {
    pub content: String,
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ContentBlock {
    Heading(HeadingBlock),
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SidebarBlock {
    Heading(HeadingBlock),
}

support::model!(Page { id: i64, content: Json<Vec<ContentBlock>> });

fn main() {
    let _ = Form::<Page>::new().components((Builder::new(Page::content).block(SidebarBlock::heading, |block| block),));
}
