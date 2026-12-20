//! The Forge has no search engine. Here only the engine searches the body, while the table shows the title.

#![cfg(feature = "search")]

use halogen::action::DeleteBulkAction;
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, Status, any_user};
use laravel::db::Builder;
use laravel::model::{create, model};
use laravel::search::Searchable;
use laravel::testing::prelude::*;

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User, WRITER};

laravel::db::migrations!(fn migrations = "tests/search_engine");

#[model(searchable)]
pub struct Article {
    pub id: i64,
    pub author_id: i64,
    pub title: String,
    #[search]
    pub body: String,
}

impl Searchable for Article {}

// Only the query restricts access, so a second policy check cannot conceal a missing scope.
pub struct ArticlePolicy;

impl ArticlePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn create(_user: &User) -> bool {
        false
    }
    pub fn update(_user: &User, _article: &Article) -> bool {
        true
    }
    pub fn delete(_user: &User, _article: &Article) -> bool {
        true
    }
}

#[halogen::resource(model = Article, policy = ArticlePolicy, user = User, without_create_page)]
impl halogen::ResourceHooks for ArticleResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form.components((TextInput::new(Article::title).required(),))
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table
            .columns((TextColumn::new(Article::title).searchable(),))
            .search_engine(Article::search)
    }

    fn query(query: Builder<Article>, user: Option<&User>, _: &()) -> Builder<Article> {
        match user {
            Some(user) => query.filter(Article::author_id.eq(user.id)),
            None => halogen::reaches_nothing(query),
        }
    }

    fn export(action: ExportAction<Article>) -> ExportAction<Article> {
        action
    }
}

fn desk() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ArticleResource>(),
    )
    .with_env("SEARCH_ENGINE", "database")
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

#[laravel::test(app = desk)]
async fn engine_keys_narrow_the_authors_list_export_and_selection(app: Application) -> laravel::Result<()> {
    let own = create!(Article {
        author_id: WRITER.id,
        title: "Ownership",
        body: "borrowing"
    })
    .await?;
    let other = create!(Article {
        author_id: EDITOR.id,
        title: "References",
        body: "borrowing"
    })
    .await?;
    let missed = create!(Article {
        author_id: WRITER.id,
        title: "Threads",
        body: "channels"
    })
    .await?;
    let mut hits = Article::search("borrowing").keys().await?;
    hits.sort_unstable();
    assert_eq!(hits, [own.id, other.id]);

    let list = app.halogen().search("borrowing");
    list.index::<ArticleResource>()
        .acting_as(&WRITER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("resource.table.searchMode", "engine")
        .assert_count_table_records(1)
        .assert_can_see_table_records([own.id])
        .assert_can_not_see_table_records([other.id, missed.id]);

    let rows = list.export_rows::<ArticleResource>(&WRITER).await?;
    assert_eq!(rows, [["Title"], ["Ownership"]]);

    list.call_bulk_action_on_matching::<ArticleResource, DeleteBulkAction>(())
        .acting_as(&WRITER)
        .from("/admin/articles")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 1.");
    app.assert_model_missing(&own).await;
    app.assert_model_exists(&other).await;
    app.assert_model_exists(&missed).await;
    Ok(())
}
