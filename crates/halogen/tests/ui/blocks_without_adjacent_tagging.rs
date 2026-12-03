use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HeadingBlock {
    pub content: String,
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ContentBlock {
    Heading(HeadingBlock),
}

fn main() {}
