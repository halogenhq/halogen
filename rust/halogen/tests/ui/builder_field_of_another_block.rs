mod support;

use halogen::form::{Builder, Form, TextInput};
use serde::{Deserialize, Serialize};
use laravel::db::Json;

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HeadingBlock {
    pub content: String,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct QuoteBlock {
    pub author: String,
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ContentBlock {
    Heading(HeadingBlock),
    Quote(QuoteBlock),
}

support::model!(Page { id: i64, content: Json<Vec<ContentBlock>> });

fn main() {
    let _ = Form::<Page>::new().components((Builder::new(Page::content)
        .block(ContentBlock::heading, |block| block.components((TextInput::new(QuoteBlock::author),))),));
}
