use crate::support;
use halogen::form::{Builder, Form, Select, TextInput, field};
use laravel::db::Json;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HeadingBlock {
    pub content: String,
    pub level: String,
    #[serde(default)]
    pub anchor: Option<String>,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SpacerBlock {
    pub height: i32,
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ContentBlock {
    Heading(HeadingBlock),
    #[label("Empty space")]
    Spacer(SpacerBlock),
}

support::model!(Page {
    id: i64,
    content: Json<Vec<ContentBlock>>,
    sidebar: Option<Json<Vec<ContentBlock>>>,
});

#[test]
fn a_builder_takes_the_fields_of_its_blocks() {
    let _ = Form::<Page>::new().components((
        Builder::new(Page::content)
            .block(ContentBlock::heading, |block| {
                block.columns(2).components((
                    TextInput::new(HeadingBlock::content).required().max_length(100),
                    Select::new(HeadingBlock::level).options([("h2", "Heading 2"), ("h3", "Heading 3")]),
                    TextInput::new(HeadingBlock::anchor).required_when(field(HeadingBlock::level).eq("h2")),
                ))
            })
            .block(ContentBlock::spacer, |block| {
                block.components((TextInput::new(SpacerBlock::height).min_value(1),))
            })
            .min_items(1)
            .max_items(10)
            .max_items_for_processing(100)
            .cloneable()
            .collapsed(),
        Builder::new(Page::sidebar)
            .block(ContentBlock::spacer, |block| block)
            .without_adding(),
    ));
}
