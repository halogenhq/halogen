//! A relationship column over comments, its export and its search, which leave out the comments in the trash, in
//! resources of these tests: no list of The Forge shows the records of a soft-deleting resource's relationship.

use app::models::{Comment, Post, PostPolicy, Role, User};
use halogen::action::DeleteBulkAction;
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::{BelongsTo, create, model};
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
        table.columns((TextColumn::relationship(Post::comments, Comment::author_name).searchable(),))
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

/// A comment that belongs to itself: no model of The Forge belongs to one that has a trash.
#[model(table = "comments")]
pub struct Report {
    pub id: i64,
    pub body: String,

    #[belongs_to(foreign_key = "id")]
    pub comment: BelongsTo<Comment>,
}

pub struct ReportPolicy;

impl ReportPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _report: &Report) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _report: &Report) -> bool {
        false
    }

    pub fn delete(_user: &User, _report: &Report) -> bool {
        false
    }
}

#[halogen::resource(
    model = Report,
    policy = ReportPolicy,
    without_tenant_scope,
    user = User,
    slug = "reports",
    record_title_attribute = Report::body
)]
impl halogen::ResourceHooks for ReportResource {
    fn form(form: Form<Report>) -> Form<Report> {
        form.components((TextInput::new(Report::body).required(),))
    }

    fn table(table: Table<Report>) -> Table<Report> {
        table.columns((TextColumn::relationship(Report::comment, Comment::author_name).searchable(),))
    }
}

fn with_discussions() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<DiscussionResource>()
                    .resource::<DigestResource>()
                    .resource::<ReportResource>(),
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

#[laravel::test(app = with_discussions)]
async fn a_search_through_a_relationship_leaves_out_the_records_in_the_trash(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let (named, deleted) = (draft(&author, "Rust 2027").await?, draft(&author, "Go 2027").await?);
    create!(Comment::factory() { post: &named, author_name: "Zyzzyva" }).await?;
    let gone = create!(Comment::factory() { post: &deleted, author_name: "Zyzzyva" }).await?;
    trash(&app, gone.id).await?;
    let searched = app.halogen().tenant(&forge).search("zyzzyva");

    searched
        .index::<DiscussionResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([named.id]);
    assert_eq!(
        searched.export_rows::<DiscussionResource>(&editor).await?[1..],
        [["Zyzzyva"]]
    );
    // A record still shows the deleted comment that it belongs to.
    searched
        .index::<ReportResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(2);
    searched
        .call_bulk_action_on_matching::<DiscussionResource, DeleteBulkAction>(())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert!(Post::find(named.id).await?.is_none());
    assert!(Post::find(deleted.id).await?.is_some());
    Ok(())
}
