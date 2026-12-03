use halogen::form::{Form, TextInput};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::{HasOptions, Icon};

use crate::models::{Post, Stage, User};

/// A writer's posts, under their staff record. A post created here is theirs.
#[halogen::relation_manager(relationship = User::posts, record_title_attribute = "title", icon = Icon::Newspaper)]
impl PostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::title).sortable().searchable(),
            TextColumn::new(Post::stage).badge().labels(Stage::options()),
            IconColumn::new(Post::published).boolean(),
        ))
    }
}
