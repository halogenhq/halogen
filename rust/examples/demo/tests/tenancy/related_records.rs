//! The related records of a list that the titles share, in resources of these tests: The Forge's one such list, the
//! staff's, relates totals alone.

use app::models::{Post, Publication, Role, Stage, User, UserPolicy};
use halogen::ai::{AiAccess, Tool};
use halogen::api::ApiAccess;
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Count, Group, QueryBuilder, RelationshipConstraint, Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::db::Builder;
use laravel::foundation::Providers;
use laravel::model::{BelongsTo, create, model};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{anvil, forge, staff};

#[model(table = "comments")]
pub struct Letter {
    pub id: i64,
    pub author_name: String,
    pub post_id: i64,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}

pub struct LetterPolicy;

impl LetterPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _letter: &Letter) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _letter: &Letter) -> bool {
        false
    }

    pub fn delete(_user: &User, _letter: &Letter) -> bool {
        false
    }
}

#[halogen::resource(
    model = Letter,
    policy = LetterPolicy,
    without_tenant_scope,
    user = User,
    slug = "letters",
    record_title_attribute = Letter::author_name,
    globally_searchable_attributes = [Letter::author_name, (Letter::post, Post::title)],
    rank_global_search_results
)]
impl halogen::ResourceHooks for LetterResource {
    fn query(query: Builder<Letter>, _user: Option<&User>, _: &()) -> Builder<Letter> {
        query.filter(Letter::author_name.is_in(["Anh", "Binh", "Chi", "Khanh"]))
    }

    fn form(form: Form<Letter>) -> Form<Letter> {
        form.components((TextInput::new(Letter::author_name).required(),))
    }

    fn table(table: Table<Letter>) -> Table<Letter> {
        table
            .columns((
                TextColumn::new(Letter::author_name).sortable().summarize(Count::new()),
                TextColumn::relationship(Letter::post, Post::title)
                    .searchable()
                    .sortable(),
                TextColumn::relationship(Letter::post, Post::stage),
            ))
            .groups([Group::relationship(Letter::post, Post::title)])
            .filters((QueryBuilder::new().constraints((RelationshipConstraint::new(Letter::post),)),))
    }

    fn export(action: ExportAction<Letter>) -> ExportAction<Letter> {
        action
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    without_tenant_scope,
    user = User,
    slug = "columnists",
    record_title_attribute = User::name
)]
impl halogen::ResourceHooks for ColumnistResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                TextColumn::new(User::name),
                TextColumn::relationship(User::posts, Post::title).searchable(),
            ))
            .filters((QueryBuilder::new().constraints((RelationshipConstraint::new(User::posts),)),))
    }
}

fn with_letters() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<LetterResource>()
                    .resource::<ColumnistResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

async fn post(publication: &Publication, writer: &User, title: &str) -> laravel::Result<Post> {
    create!(Post::factory() { user: writer, title: title, stage: Stage::Draft })
        .recycle(publication)
        .await
}

/// Anh and Khanh write to a post of The Forge, Binh and Chi to two of The Anvil.
async fn write_letters(writer: &User) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let steel = post(&forge, writer, "Quenching steel").await?;
    let copper = post(&anvil, writer, "Nhom annealing").await?;
    let zinc = post(&anvil, writer, "Zinc at home").await?;
    for (name, to) in [("Anh", &steel), ("Binh", &copper), ("Chi", &zinc), ("Khanh", &steel)] {
        create!(app::models::Comment::factory() { post: to, author_name: name }).await?;
    }
    Ok(())
}

async fn letters(app: &Application, editor: &User, query: &[(&str, &str)]) -> laravel::Result<Vec<String>> {
    let response = app
        .halogen()
        .tenant(&forge().await?)
        .query(query.iter().copied())
        .index::<LetterResource>()
        .acting_as_past_challenge(editor)
        .await;
    let page = response.assert_halogen();
    let rows = page.prop("records.data").and_then(Value::as_array).expect("the rows");
    let mut names = Vec::new();
    for row in rows {
        let name = row["author_name"].as_str().unwrap().to_owned();
        let is_ours = name == "Anh" || name == "Khanh";
        assert_eq!(
            row["post__title"],
            if is_ours { json!("Quenching steel") } else { Value::Null },
            "{name}"
        );
        assert_eq!(
            row["post__stage"],
            if is_ours { json!("draft") } else { Value::Null },
            "{name}"
        );
        names.push(name);
    }
    Ok(names)
}

#[laravel::test(app = with_letters)]
async fn a_list_that_titles_share_shows_the_related_records_of_the_open_one(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    write_letters(&staff(Role::Author).await?).await?;
    let by_name = ("sort", "author_name");
    let builder = |operator| {
        [
            ("filter[builder][0][constraint]", "post"),
            ("filter[builder][0][operator]", operator),
            by_name,
        ]
    };

    assert_eq!(
        letters(&app, &editor, &[("search", "Quenching"), by_name]).await?,
        ["Anh", "Khanh"]
    );
    assert!(letters(&app, &editor, &[("search", "Annealing")]).await?.is_empty());
    assert_eq!(letters(&app, &editor, &builder("is_filled")).await?, ["Anh", "Khanh"]);
    assert_eq!(
        letters(&app, &editor, &builder("is_filled.inverse")).await?,
        ["Binh", "Chi"]
    );
    assert_eq!(
        letters(&app, &editor, &[("sort", "post__title,-author_name")]).await?,
        ["Khanh", "Anh", "Chi", "Binh"]
    );
    let grouped = [("group", "post__title"), by_name];
    assert_eq!(letters(&app, &editor, &grouped).await?, ["Anh", "Khanh", "Binh", "Chi"]);

    let response = app
        .halogen()
        .tenant(&forge)
        .query(grouped)
        .index::<LetterResource>()
        .acting_as_past_challenge(&editor)
        .await;
    let page = response.assert_halogen();
    let groups = page.prop("groups").and_then(Value::as_array).expect("the groups");
    assert_eq!(groups.len(), 2, "{groups:?}");
    assert_eq!(groups[0]["title"], "Quenching steel");
    assert_eq!((&groups[1]["key"], &groups[1]["title"]), (&Value::Null, &Value::Null));
    for group in groups {
        assert_eq!(
            (&group["count"], &group["summaries"]["author_name"]["count"]),
            (&json!(2), &json!(2))
        );
    }

    let exported = app
        .halogen()
        .tenant(&forge)
        .query([by_name])
        .export_rows::<LetterResource>(&editor)
        .await?;
    let titles: Vec<(&str, &str)> = exported[1..].iter().map(|row| (&*row[0], &*row[1])).collect();
    assert_eq!(
        titles,
        [
            ("Anh", "Quenching steel"),
            ("Binh", ""),
            ("Chi", ""),
            ("Khanh", "Quenching steel")
        ]
    );
    Ok(())
}

#[laravel::test(app = with_letters)]
async fn the_palette_finds_and_ranks_by_the_related_records_of_the_open_title(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    write_letters(&staff(Role::Author).await?).await?;

    // Binh's own post begins with the first search.
    for (search, titles) in [
        ("nh", vec!["Khanh", "Binh", "Anh"]),
        ("Annealing", vec![]),
        ("Quenching", vec!["Khanh", "Anh"]),
    ] {
        let found = app
            .halogen::<User>()
            .tenant(&forge)
            .global_search(search)
            .acting_as_past_challenge(&editor)
            .await
            .assert_global_search();
        let letters = found
            .groups()
            .iter()
            .find(|group| group.resource.as_deref() == Some("letters"));
        let found: Vec<&str> = letters
            .iter()
            .flat_map(|group| &group.results)
            .map(|result| &*result.title)
            .collect();
        assert_eq!(found, titles, "{search}");
    }
    Ok(())
}

#[laravel::test(app = with_letters)]
async fn a_list_that_titles_share_looks_in_the_related_records_of_the_open_one(
    app: Application,
) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let (writer, elsewhere) = (staff(Role::Author).await?, staff(Role::Author).await?);
    write_letters(&writer).await?;
    post(&anvil, &elsewhere, "Bronze casting").await?;
    let list = |query: Vec<(&'static str, &'static str)>| {
        app.halogen()
            .tenant(&forge)
            .query(query)
            .index::<ColumnistResource>()
            .acting_as_past_challenge(&editor)
    };

    let shown = list(vec![("search", "Quenching")]).await;
    shown
        .assert_halogen()
        .assert_count_table_records(1)
        .equals("records.data.0.posts__title", json!(["Quenching steel"]));
    list(vec![("search", "Annealing")])
        .await
        .assert_halogen()
        .assert_count_table_records(0);
    let builder = |operator| {
        vec![
            ("filter[builder][0][constraint]", "posts"),
            ("filter[builder][0][operator]", operator),
        ]
    };
    list(builder("is_filled"))
        .await
        .assert_halogen()
        .assert_can_see_table_records([writer.id])
        .assert_can_not_see_table_records([elsewhere.id]);
    list(builder("is_filled.inverse"))
        .await
        .assert_halogen()
        .assert_can_see_table_records([elsewhere.id])
        .assert_can_not_see_table_records([writer.id]);
    Ok(())
}

#[laravel::test(app = with_letters)]
async fn a_program_reads_the_related_records_of_its_title_in_a_shared_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    write_letters(&staff(Role::Author).await?).await?;

    let listed = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .index::<LetterResource>()
        .await;
    listed.assert_ok();
    let mcp = app.halogen().tenant(&forge).mcp(&editor);
    let read = mcp.tool(Tool::ListRecords, json!({ "resource": "letters" })).await;
    read.assert_ok();
    for page in [listed.text(), read.text()] {
        assert!(page.contains("Quenching steel"), "{page}");
        assert!(
            !page.contains("Nhom annealing") && !page.contains("Zinc at home"),
            "{page}"
        );
    }
    let searched = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "letters", "search": "Annealing" }),
        )
        .await;
    assert!(!searched.text().contains("Binh"), "{}", searched.text());
    Ok(())
}
