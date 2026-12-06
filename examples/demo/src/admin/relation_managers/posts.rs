use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::{HasColor, HasOptions, Icon};

use crate::admin::actions::Publish;
use crate::models::{Category, Post, Stage, Tag, User};

/// A writer's work, under their staff record, whose modal files and tags a post, and whose rows
/// publish a draft as the posts list does. A post created here is theirs. Pages go by previous and
/// next only: the staff list already counts the posts.
#[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title, icon = Icon::Newspaper)]
impl PostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Select::new(Post::stage).enum_options().default(Stage::Pitch),
            Select::relationship(Post::category_id, Category::name).label("Category"),
            Select::belongs_to_many(Post::tags, Tag::name),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).sortable().searchable(),
                TextColumn::new(Post::stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors()),
                IconColumn::new(Post::published).boolean(),
            ))
            .simple_paginate()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<Publish>().add::<DeleteAction>()
    }
}
