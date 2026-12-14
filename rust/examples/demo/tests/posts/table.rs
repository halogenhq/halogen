//! The posts table: its columns and their formats, its search, its sorts, its pages and its filters.

use std::sync::{Arc, Mutex};

use app::admin::resources::PostResource;
use app::models::{Category, Comment, Post, Role, Stage, User};
use halogen::form::OPTIONS_LIMIT;
use halogen::table::EMPTY_OPTION;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

use crate::support::pending_comment;
use crate::support::{ActingAsStaff, forge};

/// The posts table's column named `name`, with its props.
fn column<'a>(page: &'a AssertableHalogenPage, name: &str) -> Option<&'a Value> {
    page.prop("resource.table.columns")
        .and_then(Value::as_array)
        .expect("the table's columns")
        .iter()
        .find(|column| column["name"] == name)
}

/// The posts table's filter named `name`, with its props and its related records, which the list
/// reads on each visit.
fn filter<'a>(page: &'a AssertableHalogenPage, name: &str) -> &'a Value {
    page.prop("filters")
        .and_then(Value::as_array)
        .expect("the table's filters")
        .iter()
        .find(|filter| filter["name"] == name)
        .unwrap_or_else(|| panic!("the posts table has no `{name}` filter"))
}

/// The titles of the listed posts, in order.
fn titles(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("records.data")
        .and_then(Value::as_array)
        .expect("the listed records")
        .iter()
        .map(|record| record["title"].as_str().expect("a title").to_owned())
        .collect()
}

async fn index(app: &Application, user: &User) -> AssertableHalogenPage {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(user)
        .await
        .assert_halogen()
}

#[laravel::test]
async fn a_phone_shows_a_post_as_its_headline_stage_author_and_publication(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let index = index(&app, &editor).await;
    let places: Vec<(&str, &str)> = index
        .prop("resource.table.columns")
        .and_then(Value::as_array)
        .expect("the table's columns")
        .iter()
        .filter_map(|column| Some((column["name"].as_str()?, column["card"].as_str()?)))
        .collect();
    assert_eq!(
        places,
        [
            ("title", "title"),
            ("stage", "badge"),
            ("user__name", "meta"),
            ("published_at", "meta")
        ]
    );
    Ok(())
}

#[laravel::test]
async fn columns_carry_their_formats(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    create!(Post::factory() { user: &editor, stage: Stage::InReview, excerpt: "The teaser" })
        .recycle(&forge)
        .await?;

    let index = index(&app, &editor).await;
    index
        .resource::<PostResource>()
        .assert_table_column_exists(Post::stage)
        .equals("records.data.0.stage", "in_review")
        .equals("records.data.0.excerpt", "The teaser");
    let title = column(&index, "title").expect("the title column");
    assert_eq!(title["description"], "excerpt");
    let stage = column(&index, "stage").expect("the stage column");
    assert_eq!(stage["badge"], true);
    assert_eq!(
        stage["labels"],
        json!([
            { "value": "pitch", "label": "Pitch" },
            { "value": "draft", "label": "Draft" },
            { "value": "in_review", "label": "In review" },
            { "value": "ready", "label": "Ready" },
        ])
    );
    assert_eq!(
        stage["colors"],
        json!([
            { "value": "pitch", "color": "gray" },
            { "value": "draft", "color": "gray" },
            { "value": "in_review", "color": "warning" },
            { "value": "ready", "color": "success" },
        ])
    );
    // A writer corrects the reading time in its row, as a number of minutes.
    let reading_time = column(&index, "reading_time").expect("the reading time column");
    assert_eq!(
        (
            &reading_time["component"],
            &reading_time["type"],
            &reading_time["suffix"]
        ),
        (&json!("TextInputColumn"), &json!("number"), &json!("min"))
    );
    assert_eq!(
        (&reading_time["nullable"], &reading_time["visibleFrom"]),
        (&json!(true), &json!("3xl"))
    );
    assert_eq!(
        (&reading_time["toggleable"], &reading_time["toggledHiddenByDefault"]),
        (&json!(true), &json!(true))
    );
    let published = column(&index, "published").expect("the published column");
    assert_eq!(
        (&published["boolean"], &published["alignment"]),
        (&json!(true), &json!("center"))
    );
    assert_eq!(column(&index, "published_at").expect("a column")["format"], "dateTime");
    assert_eq!(column(&index, "expires_on").expect("a column")["format"], "date");
    let cover = column(&index, "cover").expect("the cover column");
    assert_eq!((&cover["alt"], &cover["size"]), (&json!("Cover"), &json!(32)));
    Ok(())
}

#[laravel::test]
async fn each_post_shows_its_authors_name_its_category_and_its_comment_count(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = create!(User::factory().has(User::publications, &forge) { name: "Ann Editor" }).await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    let filed = create!(Post::factory() { user: &editor, title: "Filed", category_id: news.id })
        .recycle(&forge)
        .await?;
    pending_comment(&filed).await?;
    pending_comment(&filed).await?;
    create!(Post::factory() { user: &editor, title: "Unfiled" })
        .recycle(&forge)
        .await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .sort(Post::title, SortDirection::Asc)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    index
        .equals("records.data.0.user__name", "Ann Editor")
        .equals("records.data.0.category_id", news.id)
        .equals("records.data.0.$cells.category_id.label", "News")
        .equals("records.data.0.comments_count", 2)
        .equals("records.data.1.comments_count", 0)
        .equals("records.data.1.category_id", json!(null))
        .missing("records.data.1.$cells.category_id")
        .missing("records.data.0.user")
        .missing("records.data.0.user_id");
    let author = column(&index, "user__name").expect("the author column");
    assert_eq!(
        (&author["label"], &author["sortable"], &author["searchable"]),
        (&json!("Author"), &json!(true), &json!(true))
    );
    let category = column(&index, "category_id").expect("the category column");
    assert_eq!(
        (
            &category["component"],
            &category["placeholder"],
            &category["relationship"]
        ),
        (
            &json!("SelectColumn"),
            &json!("Uncategorized"),
            &json!({ "titleAttribute": "name" })
        )
    );
    let comments = column(&index, "comments_count").expect("the comment count column");
    assert_eq!(
        (&comments["label"], &comments["sortable"], &comments["alignment"]),
        (&json!("Comments"), &json!(false), &json!("end"))
    );
    Ok(())
}

#[laravel::test]
async fn a_vietnamese_admin_reads_the_fees_in_vietnamese(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).admin() { locale: "vi" }).await?;
    create!(Post::factory() { fee: 2_500_000 }).recycle(&forge).await?;

    // The column carries no locale of its own, so the renderer writes the fee in the page's
    // formatting locale, the staff member's, as "2.500.000 ₫".
    let index = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&minh)
        .await
        .assert_halogen();
    index.equals("panel.formattingLocale", "vi");
    let fee = column(&index, "fee").expect("the fee column");
    assert_eq!(fee["numeric"], json!({ "currency": "VND" }));
    index.equals("records.data.0.fee", 2_500_000);
    Ok(())
}

#[laravel::test]
async fn only_admins_see_the_fees_which_staff_writers_posts_carry_none_of(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = User::factory().has(User::publications, &forge).admin().create().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let paid = create!(Post::factory() { user: &editor, title: "Paid", fee: 1_500_000 })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &editor, title: "Unpaid" })
        .recycle(&forge)
        .await?;

    let editors = index(&app, &editor).await;
    assert!(column(&editors, "fee").is_none(), "the schema has no fee column");
    editors.has("records.data.0.title").missing("records.data.0.fee");

    let admins = app
        .halogen()
        .tenant(&forge)
        .sort(Post::title, SortDirection::Asc)
        .index::<PostResource>()
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    let fee = column(&admins, "fee").expect("the fee column");
    assert_eq!(
        (&fee["numeric"], &fee["default"]),
        (&json!({ "currency": "VND" }), &json!(0))
    );
    admins.equals("panel.formattingLocale", "en");
    admins
        .assert_can_see_table_records([paid.id])
        .equals("records.data.0.fee", 1_500_000)
        .equals("records.data.1.fee", json!(null));
    Ok(())
}

#[laravel::test]
async fn admins_total_the_fees_of_the_posts_that_a_filter_keeps_and_writers_see_no_total(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = User::factory().has(User::publications, &forge).admin().create().await?;
    let writer = User::factory()
        .has(User::publications, &forge)
        .role(Role::Author)
        .create()
        .await?;
    create!(Post::factory() { user: &writer, title: "Paid draft", fee: 1_500_000 })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &writer, title: "Unpaid draft" })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &writer, title: "Paid and ready", stage: Stage::Ready, fee: 2_000_000 })
        .recycle(&forge)
        .await?;

    // One page holds every draft, so the footer totals all of them alone.
    app.halogen()
        .tenant(&forge)
        .filter(Post::stage, [Stage::Draft])
        .index::<PostResource>()
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .equals("summaries", json!({ "all": { "fee": { "sum": 1_500_000 } } }));
    index(&app, &admin).await.equals("summaries.all.fee.sum", 3_500_000);
    // The fee column isn't the writer's, and neither is its total.
    index(&app, &writer).await.equals("summaries", json!(null));
    Ok(())
}

#[laravel::test]
async fn a_page_of_the_weekly_plan_totals_its_fees_apart_from_all_the_posts_and_each_stages(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = User::factory().has(User::publications, &forge).admin().create().await?;
    // Eleven posts, the last of which goes on to the list's second page of ten.
    for (title, stage, fee) in [
        ("A pitch", Stage::Pitch, 100),
        ("B pitch", Stage::Pitch, 200),
        ("C draft", Stage::Draft, 400),
        ("D draft", Stage::Draft, 800),
        ("E draft", Stage::Draft, 100),
        ("F draft", Stage::Draft, 100),
        ("G draft", Stage::Draft, 100),
        ("H draft", Stage::Draft, 100),
        ("I draft", Stage::Draft, 100),
        ("J ready", Stage::Ready, 1_600),
        ("K ready", Stage::Ready, 3_200),
    ] {
        create!(Post::factory() { user: &admin, title: title, stage: stage, fee: fee })
            .recycle(&forge)
            .await?;
    }

    let page = app
        .halogen()
        .tenant(&forge)
        .query([("group", "stage"), ("sort", "title"), ("per_page", "10")])
        .index::<PostResource>()
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    page.equals(
        "summaries",
        json!({ "page": { "fee": { "sum": 3_600 } }, "all": { "fee": { "sum": 6_800 } } }),
    );
    // The ready stage goes on to the next page, and its total counts each of its posts.
    page.equals(
        "groups",
        json!([
            { "key": "pitch", "title": "Pitch", "start": 0, "count": 2, "summaries": { "fee": { "sum": 300 } } },
            { "key": "draft", "title": "Draft", "start": 2, "count": 7, "summaries": { "fee": { "sum": 1_700 } } },
            { "key": "ready", "title": "Ready", "start": 9, "count": 1, "summaries": { "fee": { "sum": 4_800 } } },
        ]),
    );
    Ok(())
}

#[laravel::test]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn a_search_finds_the_posts_whose_text_holds_each_of_its_words(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Eve Editor", email: "eve@example.test" })
            .await?;
    let rusty =
        create!(User::factory().has(User::publications, &forge) { name: "Rusty Quill", email: "rusty@example.test" })
            .await?;
    let notes = create!(Post::factory() { user: &editor, title: "Release notes for Rust" })
        .recycle(&forge)
        .await?;
    let by_rusty = create!(Post::factory() { user: &rusty, title: "Release party" })
        .recycle(&forge)
        .await?;
    let tips = create!(Post::factory() { user: &editor, title: "Rust tips" })
        .recycle(&forge)
        .await?;
    let party = create!(Post::factory() { user: &editor, title: "Launch party" })
        .recycle(&forge)
        .await?;
    let teaser = create!(Post::factory() {
        user: &editor,
        title: "Cargo workspaces",
        excerpt: "How a release of the Rust package manager splits a project",
    })
    .recycle(&forge)
    .await?;

    let found = |search: &'static str| {
        app.halogen()
            .tenant(&forge)
            .search(search)
            .index::<PostResource>()
            .acting_as_staff(&editor)
    };
    // The text is the title, the slug, the excerpt and the content.
    found("rust   release")
        .await
        .assert_halogen()
        .equals("resource.table.searchable", true)
        .equals("resource.table.searchMode", "fullText")
        .assert_count_table_records(2)
        .assert_can_see_table_records([notes.id, teaser.id])
        .assert_can_not_see_table_records([by_rusty.id, tips.id, party.id]);
    found(r#""party" launch"#)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([party.id]);
    // The author's name holds no word of the text: "Rusty" finds Rusty Quill's posts, and no other.
    found("rusty")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([by_rusty.id]);

    // A quoted phrase is searched as a whole.
    let train = create!(Post::factory() { user: &editor, title: "The rust release train" })
        .recycle(&forge)
        .await?;
    found(r#""rust release""#)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([train.id])
        .assert_can_not_see_table_records([notes.id]);
    Ok(())
}

#[laravel::test]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn the_posts_that_a_search_finds_come_most_relevant_first_until_a_sort_is_chosen(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    create!(Post::factory() {
        user: &editor,
        title: "Ownership in practice",
        excerpt: "A borrow checker story",
        content: "<p>Lifetimes, then traits.</p>",
    })
    .recycle(&forge)
    .await?;
    create!(Post::factory() {
        user: &editor,
        title: "Borrow checker errors, explained",
        excerpt: "Every borrow checker error that the borrow checker shows",
        content: "<p>The borrow checker, borrow by borrow.</p>",
    })
    .recycle(&forge)
    .await?;

    let search = || app.halogen().tenant(&forge).search("borrow checker");
    let page = search()
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(
        titles(&page),
        ["Borrow checker errors, explained", "Ownership in practice"]
    );
    let page = search()
        .sort(Post::title, SortDirection::Desc)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(
        titles(&page),
        ["Ownership in practice", "Borrow checker errors, explained"]
    );
    Ok(())
}

#[laravel::test]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn the_posts_that_a_search_finds_by_their_authors_name_come_after_those_it_finds_by_their_words(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = create!(User::factory().has(User::publications, &forge) { name: "Odalys Brennecke" }).await?;
    create!(Post::factory() { user: &author, title: "Notes from the build farm" })
        .recycle(&forge)
        .await?;
    create!(Post::factory() {
        user: &editor,
        title: "Brennecke's pipeline, step by step",
        excerpt: "How Brennecke cut the deploy to a minute",
    })
    .recycle(&forge)
    .await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .search("brennecke")
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(
        titles(&page),
        ["Brennecke's pipeline, step by step", "Notes from the build farm"]
    );
    Ok(())
}

#[laravel::test]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn a_search_finds_a_post_by_its_id_or_its_address(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let first = create!(Post::factory() { user: &editor, title: "First post" })
        .recycle(&forge)
        .await?;
    let second = create!(Post::factory() { user: &editor, title: "Second post" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .search(&second.id.to_string())
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([second.id]);
    app.halogen()
        .tenant(&forge)
        .search("first-post")
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([first.id]);
    Ok(())
}

#[laravel::test]
async fn the_search_and_the_sort_follow_the_authors_name(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Eve Editor", email: "eve@example.test" })
            .await?;
    for (name, title) in [
        ("Carol Quillfeather", "By Carol"),
        ("Alice", "By Alice"),
        ("Bob", "By Bob"),
    ] {
        let author = create!(User::factory().has(User::publications, &forge) { name: name }).await?;
        create!(Post::factory() { user: &author, title: title })
            .recycle(&forge)
            .await?;
    }

    let page = |direction| {
        app.halogen()
            .tenant(&forge)
            .sort_relationship(Post::user, User::name, direction)
            .index::<PostResource>()
            .acting_as_staff(&editor)
    };
    assert_eq!(
        titles(&page(SortDirection::Asc).await.assert_halogen()),
        ["By Alice", "By Bob", "By Carol"]
    );
    assert_eq!(
        titles(&page(SortDirection::Desc).await.assert_halogen()),
        ["By Carol", "By Bob", "By Alice"]
    );
    let found = app
        .halogen()
        .tenant(&forge)
        .search("quillfeather")
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(titles(&found), ["By Carol"]);
    Ok(())
}

#[laravel::test]
async fn the_filters_open_in_a_wide_modal_that_keeps_the_list_above_the_fold(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let index = index(&app, &editor).await;
    index
        .equals("resource.table.filtersLayout", "modal")
        .equals("resource.table.filtersFormWidth", "4xl")
        .equals(
            "resource.table.filtersFormSchema.0",
            json!({
                "kind": "grid",
                "columns": { "default": 1, "sm": 2, "3xl": 3, "6xl": 6 },
                "filters": ["published", "cover", "stage", "user", "category", "mine"],
            }),
        )
        .equals(
            "resource.table.filtersFormSchema.1.filters",
            json!(["has_comments", "reading_time"]),
        )
        .assert_table_filter_exists("published")
        .assert_table_filter_exists("mine");
    assert_eq!(
        filter(&index, "cover"),
        &json!({
            "component": "TernaryFilter",
            "name": "cover",
            "label": "Cover",
            "placeholder": "With or without a cover",
            "trueLabel": "With a cover",
            "falseLabel": "Without a cover",
        })
    );
    let stage = filter(&index, "stage");
    assert_eq!(
        (&stage["multiple"], &stage["placeholder"]),
        (&json!(true), &json!("Any stage"))
    );
    assert_eq!(
        filter(&index, "mine"),
        &json!({ "component": "QueryFilter", "name": "mine", "label": "My posts", "toggle": true })
    );
    Ok(())
}

/// The reading time's form takes the shortest and the longest read, which its method receives
/// validated, and each bound shows as a chip that clears it alone.
#[laravel::test]
async fn the_reading_time_filter_keeps_the_posts_read_in_its_minutes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let quick = create!(Post::factory() { user: &editor, reading_time: Some(3) })
        .recycle(&forge)
        .await?;
    let usual = create!(Post::factory() { user: &editor, reading_time: Some(8) })
        .recycle(&forge)
        .await?;
    let long = create!(Post::factory() { user: &editor, reading_time: Some(25) })
        .recycle(&forge)
        .await?;
    let list = |value: Value| {
        app.halogen()
            .tenant(&forge)
            .filter_named("reading_time", value)
            .index::<PostResource>()
            .acting_as_staff(&editor)
    };

    let index = index(&app, &editor).await;
    let form = &filter(&index, "reading_time")["form"];
    assert_eq!(
        (
            &form["columns"],
            &form["components"][0]["columnSpan"],
            &form["components"][1]["columnSpan"],
            &form["components"][0]["name"],
            &form["components"][1]["minValue"]
        ),
        (
            &json!({ "default": 2 }),
            &json!({ "default": 1 }),
            &json!({ "default": 1 }),
            &json!("min"),
            &json!(1)
        )
    );

    list(json!({ "min": 5, "max": 10 }))
        .await
        .assert_halogen()
        .assert_can_see_table_records([usual.id])
        .assert_can_not_see_table_records([quick.id, long.id])
        .equals(
            "filterIndicators.reading_time",
            json!([
                { "label": "Reads in 5 min or more", "removable": true, "field": "min" },
                { "label": "Reads in 10 min or less", "removable": true, "field": "max" },
            ]),
        );
    list(json!({ "max": 5 }))
        .await
        .assert_halogen()
        .assert_can_see_table_records([quick.id])
        .assert_can_not_see_table_records([usual.id, long.id]);
    // A value that the form's rules refuse leaves the list unfiltered, without a chip.
    list(json!({ "min": 0 }))
        .await
        .assert_halogen()
        .assert_can_see_table_records([quick.id, usual.id, long.id])
        .missing("filterIndicators.reading_time");
    Ok(())
}

#[laravel::test]
async fn the_cover_filter_keeps_the_posts_with_or_without_one(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let covered = create!(Post::factory() { user: &editor, cover: "covers/a.jpg", cover_licensed: true })
        .recycle(&forge)
        .await?;
    let bare = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    for (value, shown, hidden) in [(true, covered.id, bare.id), (false, bare.id, covered.id)] {
        app.halogen()
            .tenant(&forge)
            .filter(Post::cover, value)
            .index::<PostResource>()
            .acting_as_staff(&editor)
            .await
            .assert_halogen()
            .assert_can_see_table_records([shown])
            .assert_can_not_see_table_records([hidden]);
    }
    Ok(())
}

#[laravel::test]
async fn the_mine_toggle_keeps_the_users_own_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let bob = User::factory().has(User::publications, &forge).create().await?;
    let anns = create!(Post::factory() { user: &ann }).recycle(&forge).await?;
    let bobs = create!(Post::factory() { user: &bob }).recycle(&forge).await?;

    index(&app, &ann).await.assert_can_see_table_records([anns.id, bobs.id]);
    app.halogen()
        .tenant(&forge)
        .filter_named("mine", true)
        .index::<PostResource>()
        .acting_as_staff(&ann)
        .await
        .assert_halogen()
        .equals("query.filters.mine", "true")
        .assert_can_see_table_records([anns.id])
        .assert_can_not_see_table_records([bobs.id]);
    // Off, the toggle doesn't filter.
    app.halogen()
        .tenant(&forge)
        .filter_named("mine", false)
        .index::<PostResource>()
        .acting_as_staff(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id, bobs.id]);
    Ok(())
}

#[laravel::test]
async fn a_repeated_filter_key_keeps_the_posts_of_each_stage(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let pitch = create!(Post::factory() { user: &editor, stage: Stage::Pitch })
        .recycle(&forge)
        .await?;
    let ready = create!(Post::factory() { user: &editor, stage: Stage::Ready })
        .recycle(&forge)
        .await?;
    let review = create!(Post::factory() { user: &editor, stage: Stage::InReview })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .query([
            ("filter[stage][]", "pitch"),
            ("filter[stage][]", "ready"),
            ("filter[stage][]", "unknown"),
        ])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("query.filters.stage", json!(["pitch", "ready"]))
        .assert_can_see_table_records([pitch.id, ready.id])
        .assert_can_not_see_table_records([review.id]);
    app.halogen()
        .tenant(&forge)
        .filter(Post::stage, Stage::InReview)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([review.id])
        .assert_can_not_see_table_records([pitch.id, ready.id]);
    Ok(())
}

#[laravel::test]
async fn the_author_filter_constrains_through_the_relation(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let ann = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let bob = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let cat = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let anns = create!(Post::factory() { user: &ann }).recycle(&forge).await?;
    let bobs = create!(Post::factory() { user: &bob }).recycle(&forge).await?;
    let cats = create!(Post::factory() { user: &cat }).recycle(&forge).await?;

    // The filter is named after `Post::user`, and keeps the posts whose author is one of the keys.
    let page = app
        .halogen()
        .tenant(&forge)
        .query([
            ("filter[user][]", ann.id.to_string()),
            ("filter[user][]", bob.id.to_string()),
        ])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.assert_can_see_table_records([anns.id, bobs.id])
        .assert_can_not_see_table_records([cats.id]);
    let author = filter(&page, "user");
    assert_eq!(author["component"], "SelectFilter");
    assert_eq!(author["label"], "Author");
    assert_eq!(
        author["relationship"],
        json!({ "name": "user", "titleAttribute": "name" })
    );

    // A key that isn't one of the related model's is ignored, and the foreign key is no filter.
    app.halogen()
        .tenant(&forge)
        .query([
            ("filter[user][]", "x".to_owned()),
            ("filter[user][]", cat.id.to_string()),
        ])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([cats.id])
        .assert_can_not_see_table_records([anns.id, bobs.id]);
    app.halogen()
        .tenant(&forge)
        .filter(Post::user_id, ann.id)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id, bobs.id, cats.id]);
    Ok(())
}

#[laravel::test]
async fn the_author_filter_offers_the_writers_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Minh Editor", email: "minh@example.test" })
            .await?;
    let ann = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Writer" }).await?;
    let bao = create!(User::factory().has(User::publications, &forge).contributor() { name: "Bao Le" }).await?;
    let edited = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let anns = create!(Post::factory() { user: &ann }).recycle(&forge).await?;

    // Only writers sign posts, and the freelancers among them are marked.
    let author = filter(&index(&app, &editor).await, "user").clone();
    assert_eq!(
        author["options"],
        json!({ ann.id.to_string(): "Ann Writer", bao.id.to_string(): "Bao Le (freelance)" })
    );
    let found = app
        .halogen()
        .tenant(&forge)
        .search("e")
        .filter_options::<PostResource>("user")
        .acting_as_staff(&editor)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        found,
        json!([
            { "value": ann.id.to_string(), "label": "Ann Writer" },
            { "value": bao.id.to_string(), "label": "Bao Le (freelance)" },
        ])
    );

    // An editor's key is none of the filter's, and keeps no post.
    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::user, editor.id)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_not_see_table_records([edited.id, anns.id])
        .assert_count_table_records(0);
    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::user, ann.id)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id])
        .assert_can_not_see_table_records([edited.id]);
    Ok(())
}

#[laravel::test]
async fn the_category_filter_offers_the_sections_and_the_uncategorized(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    let opinion = Category::create()
        .publication_id(forge.id)
        .name("Opinion")
        .slug("opinion")
        .await?;
    let filed = create!(Post::factory() { user: &editor, category_id: news.id })
        .recycle(&forge)
        .await?;
    let argued = create!(Post::factory() { user: &editor, category_id: opinion.id })
        .recycle(&forge)
        .await?;
    let loose = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    let index = index(&app, &editor).await;
    let category = filter(&index, "category");
    assert_eq!(
        (
            &category["preload"],
            &category["emptyOption"],
            &category["emptyOptionLabel"]
        ),
        (&json!(true), &json!(true), &json!("Uncategorized"))
    );
    assert_eq!(
        category["options"],
        json!({ news.id.to_string(): "News", opinion.id.to_string(): "Opinion" })
    );
    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::category, news.id)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([filed.id])
        .assert_can_not_see_table_records([argued.id, loose.id]);
    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::category, EMPTY_OPTION)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([loose.id])
        .assert_can_not_see_table_records([filed.id, argued.id]);
    Ok(())
}

#[laravel::test]
async fn the_author_filter_of_a_large_masthead_searches_the_writers(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let author = filter(&index(&app, &editor).await, "user").clone();
    assert!(author.get("searchable").is_none(), "a small masthead is listed whole");
    assert_eq!(author["options"].as_object().map(|options| options.len()), Some(1));

    // Past the options a page carries, the filter shows the first ones and searches the rest.
    for _ in 0..OPTIONS_LIMIT {
        User::factory()
            .has(User::publications, &forge)
            .author()
            .create()
            .await?;
    }
    let author = filter(&index(&app, &editor).await, "user").clone();
    assert_eq!(author["searchable"], json!(true));
    assert_eq!(
        author["options"].as_object().map(|options| options.len()),
        Some(OPTIONS_LIMIT as usize)
    );
    Ok(())
}

#[laravel::test]
async fn a_moderators_author_filter_offers_no_one(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = User::factory()
        .has(User::publications, &forge)
        .moderator()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    Comment::create()
        .post_id(post.id)
        .author_name("Reader")
        .author_email("reader@example.com")
        .body("Hi")
        .await?;

    let index = index(&app, &moderator).await;
    index.assert_can_see_table_records([post.id]);
    assert!(
        filter(&index, "user")
            .get("options")
            .is_none_or(|options| options == &json!({})),
        "moderators have no staff list"
    );
    Ok(())
}

#[laravel::test]
#[cfg_attr(
    feature = "sqlite",
    ignore = "FTS5 keeps Đ a letter of its own, and SQLite's `like` folds the case of ASCII letters only, until U23"
)]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn the_search_ignores_case_and_accents_in_vietnamese_titles_and_names(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Eve Editor", email: "eve@example.test" })
            .await?;
    let huong = create!(User::factory().has(User::publications, &forge) { name: "Trần Thị Hương", email: "huong@example.test" }).await?;
    let pho = create!(Post::factory() { user: &editor, title: "Phở Hà Nội, from the stall to the stack" })
        .recycle(&forge)
        .await?;
    let shouted = create!(Post::factory() { user: &editor, title: "PHỞ BÒ AT SCALE" })
        .recycle(&forge)
        .await?;
    let da_nang = create!(Post::factory() { user: &huong, title: "Rust meetups in Đà Nẵng" })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &editor, title: "Bún chả for the build team" })
        .recycle(&forge)
        .await?;

    let found = |search: &'static str| {
        app.halogen()
            .tenant(&forge)
            .search(search)
            .index::<PostResource>()
            .acting_as_staff(&editor)
    };
    for search in ["phở", "PHỞ", "pho ", "Pho"] {
        found(search)
            .await
            .assert_halogen()
            .assert_count_table_records(2)
            .assert_can_see_table_records([pho.id, shouted.id]);
    }
    found("ha noi")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([pho.id]);
    found("da nang")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([da_nang.id]);
    // The author's name, through the relation.
    found("huong")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([da_nang.id]);
    Ok(())
}

#[laravel::test]
async fn drafts_without_a_publication_date_come_last_either_way(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let now = Timestamp::now();
    create!(Post::factory().published() { user: &editor, title: "Older", published_at: now - 48.hours() })
        .recycle(&forge)
        .await?;
    create!(Post::factory().published() { user: &editor, title: "Newer", published_at: now - 1.hours() })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &editor, title: "Draft" })
        .recycle(&forge)
        .await?;

    let sorted = async |direction| -> Vec<String> {
        titles(
            &app.halogen()
                .tenant(&forge)
                .sort(Post::published_at, direction)
                .index::<PostResource>()
                .acting_as_staff(&editor)
                .await
                .assert_halogen(),
        )
    };
    assert_eq!(sorted(SortDirection::Asc).await, ["Older", "Newer", "Draft"]);
    assert_eq!(sorted(SortDirection::Desc).await, ["Newer", "Older", "Draft"]);
    Ok(())
}

#[laravel::test]
async fn titles_sort_alphabetically_whatever_their_case(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    for title in ["banana bread", "Apple pie", "Cherry tart", "apricot jam"] {
        create!(Post::factory() { user: &editor, title: title })
            .recycle(&forge)
            .await?;
    }

    let sorted = async |direction| -> Vec<String> {
        titles(
            &app.halogen()
                .tenant(&forge)
                .sort(Post::title, direction)
                .index::<PostResource>()
                .acting_as_staff(&editor)
                .await
                .assert_halogen(),
        )
    };
    assert_eq!(
        sorted(SortDirection::Asc).await,
        ["Apple pie", "apricot jam", "banana bread", "Cherry tart"]
    );
    assert_eq!(
        sorted(SortDirection::Desc).await,
        ["Cherry tart", "banana bread", "apricot jam", "Apple pie"]
    );
    Ok(())
}

#[laravel::test]
async fn the_query_says_what_the_list_applied_rather_than_what_was_asked(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    for _ in 0..12 {
        create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    }
    app.halogen()
        .tenant(&forge)
        .query([
            ("sort", "-password"),
            ("per_page", "100000"),
            ("page", "999"),
            ("filter[password]", "secret"),
            ("filter[stage][]", "unknown"),
        ])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals(
            "query.sort",
            json!([{ "name": "stage", "descending": false }, { "name": "published_at", "descending": true }]),
        )
        .equals("query.perPage", 10)
        .equals("query.page", 2)
        .equals("records.current_page", 2)
        .equals("query.filters", json!({ "tab": "all" }));
    // What the list does apply comes back as it was asked.
    app.halogen()
        .tenant(&forge)
        .query([("sort", "-title"), ("per_page", "25"), ("search", "the")])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("query.sort", json!([{ "name": "title", "descending": true }]))
        .equals("query.perPage", 25)
        .equals("query.search", "the");
    Ok(())
}

#[laravel::test]
async fn the_last_pages_come_in_the_lists_order_and_a_visit_that_carries_the_total_counts_nothing(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    for number in 1..=23 {
        create!(Post::factory() { user: &editor, title: format!("Post {number:02}") })
            .recycle(&forge)
            .await?;
    }
    let queries = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&queries);
    laravel::db::listen(move |query| seen.lock().unwrap().push(query.sql.to_lowercase()));
    let counts = || {
        std::mem::take(&mut *queries.lock().unwrap())
            .iter()
            .filter(|sql| sql.contains("count(") && sql.contains("posts"))
            .count()
    };
    let page = async |pairs: &[(&str, &str)]| {
        app.halogen()
            .tenant(&forge)
            .query([("sort", "title"), ("per_page", "10")])
            .query(pairs.iter().copied())
            .index::<PostResource>()
            .acting_as_staff(&editor)
            .await
            .assert_halogen()
    };

    // The last page lies in the second half of the order, which it reads from the end.
    let last = page(&[("page", "3")]).await;
    assert_eq!(titles(&last), ["Post 21", "Post 22", "Post 23"]);
    last.equals("records.total", 23).equals("records.last_page", 3);
    let second = page(&[("page", "2")]).await;
    assert_eq!(titles(&second)[0], "Post 11");
    counts();

    // A visit to another page carries the total, which the list doesn't count again, but for a
    // page that it reads from the end, which a changed total would shift.
    let carried = page(&[("page", "2"), ("total", "23")]).await;
    assert_eq!(titles(&carried)[0], "Post 11");
    assert_eq!(counts(), 0);
    let carried = page(&[("page", "3"), ("total", "40")]).await;
    assert_eq!(titles(&carried), ["Post 21", "Post 22", "Post 23"]);
    carried.equals("records.total", 23);
    assert_eq!(counts(), 1);
    // A total that the posts no longer match is counted again when the page comes back short.
    let stale = page(&[("page", "1"), ("total", "3")]).await;
    assert_eq!(titles(&stale).len(), 10);
    stale.equals("records.total", 23);
    assert_eq!(counts(), 1);
    Ok(())
}

#[laravel::test]
async fn the_weekly_plan_groups_the_posts_by_stage_in_the_workflows_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;
    for (title, stage) in [
        ("Ready one", Stage::Ready),
        ("Pitch one", Stage::Pitch),
        ("Draft one", Stage::Draft),
        ("Review one", Stage::InReview),
        ("Pitch two", Stage::Pitch),
    ] {
        create!(Post::factory() { user: &editor, title: title, stage: stage })
            .recycle(&forge)
            .await?;
    }
    let grouped = |page: &'static str| {
        app.halogen()
            .tenant(&forge)
            .query([("group", "stage"), ("sort", "title"), ("per_page", "5"), ("page", page)])
            .index::<PostResource>()
            .acting_as_staff(&editor)
    };

    let page = grouped("1").await.assert_halogen();
    page.equals(
        "resource.table.groups",
        json!([
            { "name": "stage", "label": "Stage", "collapsible": true },
            { "name": "category__name", "label": "Section", "collapsible": true },
        ]),
    )
    .equals("query.group", json!({ "name": "stage", "descending": false }))
    .equals(
        "groups",
        json!([
            { "key": "pitch", "title": "Pitch", "start": 0, "count": 2 },
            { "key": "draft", "title": "Draft", "start": 2, "count": 1 },
            { "key": "in_review", "title": "In review", "start": 3, "count": 1 },
            { "key": "ready", "title": "Ready", "start": 4, "count": 1 },
        ]),
    );
    // The group orders first, then the sort within each group.
    assert_eq!(
        titles(&page),
        ["Pitch one", "Pitch two", "Draft one", "Review one", "Ready one"]
    );

    // A group's rows stay together across pages, from the highest stage down too.
    for n in 0..6 {
        create!(Post::factory() { user: &editor, title: format!("Pitch {n}"), stage: Stage::Pitch })
            .recycle(&forge)
            .await?;
    }
    let order = ["pitch", "draft", "in_review", "ready"];
    let mut stages = Vec::new();
    for page in ["1", "2"] {
        let page = app
            .halogen()
            .tenant(&forge)
            .query([("group", "-stage"), ("page", page)])
            .index::<PostResource>()
            .acting_as_staff(&editor)
            .await
            .assert_halogen();
        for row in page
            .prop("records.data")
            .and_then(Value::as_array)
            .expect("the list's rows")
        {
            stages.push(order.iter().position(|stage| row["stage"] == *stage).expect("a stage"));
        }
    }
    assert_eq!(stages.len(), 11);
    assert!(
        stages.is_sorted_by(|a, b| a >= b),
        "each stage's posts together: {stages:?}"
    );
    Ok(())
}

#[laravel::test]
async fn the_desk_groups_the_posts_by_section_with_the_unfiled_ones_last(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;
    let opinion = Category::create()
        .publication_id(forge.id)
        .name("Opinion")
        .slug("opinion")
        .await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    for (title, category) in [
        ("Argued", Some(opinion.id)),
        ("Unfiled", None),
        ("Filed", Some(news.id)),
        ("Breaking", Some(news.id)),
    ] {
        create!(Post::factory() { user: &editor, title: title, category_id: category })
            .recycle(&forge)
            .await?;
    }

    let page = app
        .halogen()
        .tenant(&forge)
        .query([("group", "category__name"), ("sort", "title")])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    // The sections in the order of their names, each keyed by its record, and the unfiled posts last.
    page.equals("query.group", json!({ "name": "category__name", "descending": false }))
        .equals(
            "groups",
            json!([
                { "key": news.id.to_string(), "title": "News", "start": 0, "count": 2 },
                { "key": opinion.id.to_string(), "title": "Opinion", "start": 2, "count": 1 },
                { "key": null, "title": null, "start": 3, "count": 1 },
            ]),
        );
    assert_eq!(titles(&page), ["Breaking", "Filed", "Argued", "Unfiled"]);
    Ok(())
}

#[laravel::test]
async fn the_list_sorts_by_stage_then_date_and_by_each_level_it_is_asked_for(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;
    let now = Timestamp::now();
    for (title, stage, published_at) in [
        ("Older ready", Stage::Ready, Some(now - 48.hours())),
        ("Newer ready", Stage::Ready, Some(now - 24.hours())),
        ("A draft", Stage::Draft, None),
    ] {
        create!(Post::factory() { user: &editor, title: title, stage: stage, published_at: published_at })
            .recycle(&forge)
            .await?;
    }

    let page = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.equals(
        "resource.table.defaultSortThen",
        json!([{ "column": "published_at", "descending": true }]),
    );
    assert_eq!(titles(&page), ["A draft", "Newer ready", "Older ready"]);

    // Every level of a multi-sort is whitelisted: an unknown one is dropped, the others kept.
    let page = app
        .halogen()
        .tenant(&forge)
        .query([("sort", "-password,-stage,title")])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.equals(
        "query.sort",
        json!([{ "name": "stage", "descending": true }, { "name": "title", "descending": false }]),
    );
    assert_eq!(titles(&page), ["Newer ready", "Older ready", "A draft"]);
    Ok(())
}

#[laravel::test]
async fn the_editors_tabs_keep_the_posts_to_review_and_the_scheduled_ones(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;
    let unclaimed = create!(Post::factory() { user: &editor, title: "Unclaimed", stage: Stage::InReview })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &editor, title: "Claimed", stage: Stage::InReview, reviewer_id: Some(editor.id) })
        .recycle(&forge)
        .await?;
    let scheduled = create!(Post::factory() {
        user: &editor,
        title: "Tomorrow",
        stage: Stage::Ready,
        published_at: Some(Timestamp::now() + 24.hours()),
    })
    .recycle(&forge)
    .await?;
    create!(Post::factory() { user: &editor, title: "Yesterday", stage: Stage::Ready, published_at: Some(Timestamp::now() - 24.hours()) })
.recycle(&forge).await?;

    let tab = |name: &'static str| {
        app.halogen()
            .tenant(&forge)
            .query([("tab", name)])
            .index::<PostResource>()
            .acting_as_staff(&editor)
    };
    tab("needs_review")
        .await
        .assert_halogen()
        .equals("resource.table.tabs.1.badgeColor", "warning")
        .assert_can_see_table_records([unclaimed.id])
        .assert_count_table_records(1);
    tab("scheduled")
        .await
        .assert_halogen()
        .assert_can_see_table_records([scheduled.id])
        .assert_count_table_records(1);
    tab("all")
        .await
        .assert_halogen()
        .deferred("default", &["tabCounts"])
        .load_deferred_props()
        .await
        .equals("tabCounts", json!({ "needs_review": 1, "scheduled": 1 }));
    Ok(())
}

#[laravel::test]
async fn has_comments_keeps_the_posts_that_readers_answered_or_the_others(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;
    let answered = create!(Post::factory() { user: &editor, title: "Answered" })
        .recycle(&forge)
        .await?;
    pending_comment(&answered).await?;
    let quiet = create!(Post::factory() { user: &editor, title: "Quiet" })
        .recycle(&forge)
        .await?;

    for (value, kept) in [("1", answered.id), ("0", quiet.id)] {
        app.halogen()
            .tenant(&forge)
            .query([("filter[has_comments]", value)])
            .index::<PostResource>()
            .acting_as_staff(&editor)
            .await
            .assert_halogen()
            .assert_can_see_table_records([kept])
            .assert_count_table_records(1);
    }
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(2);
    Ok(())
}
