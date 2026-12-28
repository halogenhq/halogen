mod support;

use halogen::ActionDefinition;
use halogen::form::{Builder, Form, Grid, Repeater, Section, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::db::Json;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Heading {
    pub content: String,
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum Block {
    Heading(Heading),
}

support::model!(Post { id: i64, title: String, published: bool, headings: Json<Vec<Heading>>, body: Json<Vec<Block>> });
support::model!(Comment { id: i64, body: String });

fn modal(definition: ActionDefinition<Post, Heading>) -> ActionDefinition<Post, Heading> {
    definition.schema((TextInput::new(Comment::body),))
}

// Each element of a tuple is checked on its own, so the error points at the one of another model.
fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::title),
        TextInput::new(Comment::body),
        Toggle::new(Post::published),
    ));
    let _ = Form::<Post>::new().components((
        Section::new("Details").schema((Toggle::new(Post::published), TextInput::new(Comment::body))),
        Repeater::new(Post::headings).schema(|item: Form<Heading>| item.components((TextInput::new(Post::title),))),
        Builder::new(Post::body).block(Block::heading, |block| block.components((TextInput::new(Post::title),))),
    ));
    let _ = Form::<Post>::new().components([Grid::new().columns(3).schema([TextInput::new(Comment::body)])]);
    let _ = Table::<Post>::new().columns((TextColumn::new(Post::title), TextColumn::new(Comment::body)));
}
