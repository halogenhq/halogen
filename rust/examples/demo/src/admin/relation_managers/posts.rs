use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::export::ExportAction;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{IconColumn, SelectFilter, Table, TextColumn};
use halogen::{Badge, Icon, ability};

use crate::admin::actions::Publish;
use crate::admin::resources::{reading_time_filter, unique_slug};
use crate::models::{Category, Post, PostPolicy, Stage, Tag, User};

/// A writer's work, under their staff record, whose modal files and tags a post, and whose rows
/// publish a draft as the posts list does. A post created here is theirs. The tab counts the posts
/// once the page shows, and the table pages by previous and next only, without counting them again.
/// An editor finds what the writer has for a section, or for a newsletter's slot by its length.
/// A moderator or a viewer writes nothing, so their record has no Posts tab. An admin exports one
/// writer's posts, with the fee of each, for their fee review.
#[halogen::relation_manager(
    relationship = User::posts,
    record_title_attribute = Post::title,
    title = "Posts",
    icon = Icon::Newspaper
)]
impl halogen::RelationManagerHooks for PostsRelationManager {
    async fn badge(owner: &User) -> laravel::Result<Option<Badge>> {
        let posts = owner.posts().count().await?;
        Ok((posts > 0).then(|| Badge::new(posts)))
    }

    fn is_visible(owner: &User, _user: &User) -> bool {
        owner.role.can_edit() || owner.role.is_writer()
    }

    async fn after_create(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        unique_slug(post).await
    }

    async fn after_save(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        unique_slug(post).await
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Select::new(Post::stage).enum_options().default(Stage::Pitch),
            Select::relationship(Post::category_id, Category::name).label("Category"),
            // An editor who files a writer's pitch tags it with a topic the magazine hasn't covered yet.
            Select::belongs_to_many(Post::tags, Tag::name).create_option_form(),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).sortable().searchable(),
                TextColumn::new(Post::stage).badge().enum_labels().enum_colors(),
                IconColumn::new(Post::published).boolean(),
                TextColumn::new(Post::published_at).date().sortable(),
                TextColumn::new(Post::fee)
                    .money("VND")
                    .default(0)
                    .visible_for(ability!(PostPolicy::view_fee)),
            ))
            .filters((
                SelectFilter::relationship(Post::category, Category::name).label("Category"),
                reading_time_filter(),
            ))
            .simple_paginate()
    }

    /// The writer's posts as the table lists them, the fee among their columns for those who see it.
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<Publish>().add::<DeleteAction>()
    }
}
