//! A relationship column over comments and its export, which leave out the comments in the trash, in resources of these
//! tests: no list of The Forge shows the records of a soft-deleting resource's relationship.

use app::models::{Comment, Post, PostPolicy, Role, User};
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::json;

use super::trash::trash;
use crate::support::{draft, forge, pending_comment, staff};

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    without_tenant_scope,
    user = User,
    slug = "discussions",
    record_title_attribute = Post::title
)]
impl halogen::ResourceHooks for DiscussionResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::relationship(Post::comments, Comment::author_name),))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
    }
}

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    without_tenant_scope,
    user = User,
    slug = "digests",
    record_title_attribute = Post::title
)]
impl halogen::ResourceHooks for DigestResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.columns((ExportColumn::relationship(Post::comments, Comment::author_name),))
    }
}

fn with_discussions() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<DiscussionResource>()
                    .resource::<DigestResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_discussions)]
async fn a_relationship_column_and_its_export_leave_out_the_records_in_the_trash(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let kept = pending_comment(&post).await?;
    let gone = pending_comment(&post).await?;
    trash(&app, gone.id).await?;

    app.halogen()
        .tenant(&forge)
        .index::<DiscussionResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("records.data.0.comments__author_name", json!([kept.author_name]));
    let shown = app
        .halogen()
        .tenant(&forge)
        .export_rows::<DiscussionResource>(&editor)
        .await?;
    assert_eq!(shown[1..], [[kept.author_name.clone()]]);
    let exported = app
        .halogen()
        .tenant(&forge)
        .export_rows::<DigestResource>(&editor)
        .await?;
    assert_eq!(exported[1..], [[post.title, kept.author_name]]);
    Ok(())
}
