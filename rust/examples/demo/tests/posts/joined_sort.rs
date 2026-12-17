//! Lists of posts sorted by their author's name, a column of another table, in each way that a table pages: the page's
//! keys are sorted alone, and its posts read by them.

use app::admin::resources::PostResource;
use app::models::{Post, PostPolicy, Role, User};
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{Queries, forge, names, staff};

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    without_tenant_scope,
    user = User,
    slug = "browsed-posts",
    record_title_attribute = Post::title
)]
impl halogen::ResourceHooks for BrowsedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title),
                TextColumn::relationship(Post::user, User::name).sortable(),
            ))
            .simple_paginate()
    }
}

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    without_tenant_scope,
    user = User,
    slug = "scrolled-posts",
    record_title_attribute = Post::title
)]
impl halogen::ResourceHooks for ScrolledPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title),
                TextColumn::relationship(Post::user, User::name).sortable(),
            ))
            .cursor_paginate()
    }
}

fn with_browsed_and_scrolled_posts() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<BrowsedPostResource>()
                    .resource::<ScrolledPostResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

/// Twenty-four posts by three writers in turn, two of whom share a name, in the order of their writers' names and then
/// of their IDs, going up or down.
async fn posts_by_namesakes(direction: SortDirection) -> laravel::Result<Vec<(String, String)>> {
    let forge = forge().await?;
    let mut writers = Vec::new();
    for name in ["Vy Writer", "Ann Writer", "Vy Writer"] {
        writers.push(create!(User::factory().has(User::publications, &forge).author() { name: name }).await?);
    }
    let mut posts = Vec::new();
    for index in 0..24 {
        let writer = &writers[index % 3];
        let post = create!(Post::factory() { user: writer, title: format!("Part {index}") })
            .recycle(&forge)
            .await?;
        posts.push((post.id, writer.name.clone()));
    }
    posts.sort_by_key(|(id, name)| (name.clone(), *id));
    if direction == SortDirection::Desc {
        posts.reverse();
    }
    Ok(posts.into_iter().map(|(id, name)| (id.to_string(), name)).collect())
}

fn shown(page: &AssertableHalogenPage) -> Vec<(String, String)> {
    let Value::Array(records) = &page.page().props["records"]["data"] else {
        panic!("the page has no records");
    };
    records
        .iter()
        .map(|record| {
            (
                record["id"].to_string(),
                record["user__name"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// Counts the queries that sort the posts by their authors' names and read more of a post than its key.
fn wide_sorts() -> Queries {
    Queries::matching(|sql| names(sql, "halogen_related_key") && names(sql, "content"))
}

#[laravel::test]
async fn the_posts_by_author_keep_their_order_over_every_page(app: Application) -> laravel::Result<()> {
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    for direction in [SortDirection::Asc, SortDirection::Desc] {
        Post::query().delete().await?;
        let posts = posts_by_namesakes(direction).await?;
        let (wide, sorts) = (wide_sorts(), Queries::matching(|sql| names(sql, "halogen_related_key")));
        // The last page is read from the list's end, and a page past it shows it.
        for (asked, held) in [(1, 0..10), (2, 10..20), (3, 20..24), (9, 20..24)] {
            let page = app
                .halogen()
                .tenant(&forge)
                .sort_relationship(Post::user, User::name, direction)
                .query([("page", asked)])
                .index::<PostResource>()
                .acting_as_past_challenge(&editor)
                .await
                .assert_halogen();
            assert_eq!(shown(&page), posts[held], "page {asked}");
            page.equals("records.total", 24);
        }
        assert_eq!(
            (sorts.count(), wide.count()),
            (4, 0),
            "each page sorts its keys alone, once"
        );
    }
    Ok(())
}

#[laravel::test(app = with_browsed_and_scrolled_posts)]
async fn a_list_without_a_total_browses_the_posts_by_author(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let posts = posts_by_namesakes(SortDirection::Asc).await?;
    let (forge, wide) = (forge().await?, wide_sorts());
    for (asked, held, has_more) in [(1, 0..10, true), (3, 20..24, false), (9, 24..24, false)] {
        let page = app
            .halogen()
            .tenant(&forge)
            .sort_relationship(Post::user, User::name, SortDirection::Asc)
            .query([("page", asked)])
            .index::<BrowsedPostResource>()
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen();
        assert_eq!(shown(&page), posts[held], "page {asked}");
        let next = &page.page().props["records"]["next_page_url"];
        assert_eq!(!next.is_null(), has_more, "page {asked}: {next}");
    }
    assert_eq!(wide.count(), 0);
    Ok(())
}

#[laravel::test(app = with_browsed_and_scrolled_posts)]
async fn a_cursor_walks_the_posts_by_author_and_back(app: Application) -> laravel::Result<()> {
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    for direction in [SortDirection::Asc, SortDirection::Desc] {
        Post::query().delete().await?;
        let posts = posts_by_namesakes(direction).await?;
        let wide = wide_sorts();
        let visit = async |cursor: Option<String>, direction: SortDirection| {
            let list = app
                .halogen()
                .tenant(&forge)
                .sort_relationship(Post::user, User::name, direction);
            match cursor {
                Some(cursor) => list.query([("cursor", cursor)]),
                None => list,
            }
            .index::<ScrolledPostResource>()
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen()
        };
        let cursor =
            |page: &AssertableHalogenPage, name: &str| page.page().props["records"][name].as_str().map(str::to_owned);

        let first = visit(None, direction).await;
        assert_eq!(shown(&first), posts[..10]);
        assert_eq!(cursor(&first, "prev_cursor"), None);
        // The page starts within the posts of two writers of one name.
        let second = visit(cursor(&first, "next_cursor"), direction).await;
        assert_eq!(shown(&second), posts[10..20]);
        let third = visit(cursor(&second, "next_cursor"), direction).await;
        assert_eq!(shown(&third), posts[20..]);
        assert_eq!(cursor(&third, "next_cursor"), None);
        let back = visit(cursor(&second, "prev_cursor"), direction).await;
        assert_eq!(shown(&back), posts[..10]);
        assert_eq!(wide.count(), 0);
    }
    Ok(())
}
