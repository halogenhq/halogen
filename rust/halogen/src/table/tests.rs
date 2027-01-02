use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::*;
use crate::action::ActionName;
use crate::entries::tests::record;
use crate::form::OPTIONS_LIMIT;
use crate::model_column::fixtures::{Post, User};
use crate::ready::ready;
use crate::resource::{PageHeaders, TableQuery};
use crate::schema::{Color, ColumnLayout, Icon};

fn table() -> Table<Post> {
    Table::new()
        .columns((
            TextColumn::new(Post::ID).label("ID").sortable(),
            TextColumn::new(Post::TITLE).sortable().searchable(),
            TextColumn::new(Post::BODY).badge().searchable().toggleable(),
            IconColumn::new(Post::PUBLISHED).boolean(),
            TextColumn::new(Post::CREATED_AT).date_time().sortable().toggleable(),
        ))
        .filters((
            TernaryFilter::new(Post::PUBLISHED_AT).name("scheduled"),
            TernaryFilter::new(Post::PUBLISHED),
            SelectFilter::new(Post::TITLE)
                .label("Exact title")
                .options([("Hello", "Hello")]),
        ))
}

fn on<const N: usize>(values: [(&'static str, &'static str); N]) -> BTreeMap<&'static str, FilterValue> {
    values.into_iter().map(|(name, value)| (name, value.into())).collect()
}

#[test]
fn relation_model_labels_are_independent_of_the_tab_title() {
    let table = Table::<Post>::new().model_label("story").plural_model_label("stories");
    let labels = table
        .clone()
        .spec
        .relation_labels(crate::resource::Labels::new("Post"))
        .navigation_label("By this author");
    assert_eq!(labels.model_label.text(), "story");
    assert_eq!(labels.plural_model_label.text(), "stories");
    assert_eq!(labels.navigation_label.text(), "By this author");
    assert_eq!(labels.slug, "posts");
}

fn queried(constraint: &Constraint) -> Vec<String> {
    let Constraint::Query(callback) = constraint else {
        panic!("{constraint:?} isn't a closure's");
    };
    callback.queried(&"ann".to_owned())
}

#[test]
fn query_filters_are_shown_and_constrain_through_their_closure() {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::RATING).hidden(),))
        .filters((
            QueryFilter::new("rating")
                .toggle()
                .query_with(|mut query: Vec<String>, user: &String| {
                    query.push(format!("rated by {user}"));
                    query
                }),
            SelectFilter::new(Post::TITLE).options([("a", "A"), ("b", "B")]),
        ));
    assert_eq!(table.spec.query_filters(), ["rating"]);
    assert!(table.spec.has_query_callbacks());
    assert_eq!(names(&table.to_schema().filters), [json!("rating"), json!("title")]);
    let values = BTreeMap::from([("rating", FilterValue::from("1")), ("title", ["a", "b"].into())]);
    let constraints = table.spec.constraints(None, &values);
    assert_eq!(queried(&constraints[0]), ["rated by ann"]);
    assert_eq!(constraints[1], Constraint::In("title", vec![json!("a"), json!("b")]));
}

#[test]
fn a_table_searches_through_its_closure() {
    let table = table().search_with(|mut query, user: &String, search: &str| {
        query.push(format!("{user} searches {search}"));
        query
    });
    assert!(table.spec.has_search_callback() && table.spec.searchable_columns().is_empty());
    assert!(table.to_schema().searchable);
    let callback = table
        .spec
        .search_callback("rust")
        .expect("the table searches through its closure");
    assert_eq!(callback.owner(), "search");
    assert_eq!(callback.queried(&"ann".to_owned()), ["ann searches rust"]);
    assert!(Table::<Post>::new().spec.search_callback("rust").is_none());
}

#[test]
fn a_filter_or_a_named_sort_without_its_closure_is_a_boot_problem() {
    let table = Table::<Post>::new()
        .filters((
            QueryFilter::new("mine"),
            TernaryFilter::query("has_comments"),
            DateFilter::query("last_read"),
            TernaryFilter::new(Post::PUBLISHED),
        ))
        .default_sort_by([Sort::named("next", SortDirection::Asc)]);
    assert_eq!(
        table.spec.list_problems("Posts"),
        [
            "Posts's `mine` filter keeps every record: give it its query with `query_with`",
            "Posts's `has_comments` filter keeps every record: give it its query with `query_with`",
            "Posts's `last_read` filter keeps every record: give it its query with `query_with`",
            "Posts's `next` sort orders nothing: give `Sort::named(\"next\", ..)` its order with `order_with`",
        ]
    );
    let given = Table::<Post>::new()
        .filters((QueryFilter::new("mine").scope(|query: Vec<String>| query),))
        .default_sort_by([Sort::named("next", SortDirection::Asc).order_with(|query: Vec<String>, _| query)]);
    assert!(given.spec.list_problems("Posts").is_empty());
}

#[test]
fn a_closure_of_another_user_type_is_a_boot_problem() {
    let table = Table::<Post>::new()
        .filters((QueryFilter::new("mine").query_with(|query: Vec<String>, _: &String| query),))
        .tabs([Tab::new("scheduled").query_with(|query: Vec<String>, _: &u32| query)])
        .search_with(|query, _: &String, _: &str| query);
    assert_eq!(
        table.spec.callback_problems::<u32>("Posts"),
        [
            "Posts's `mine` filter's `query_with` takes a `alloc::string::String`, but the panel's user is a `u32`: take \
             the panel's user",
            "Posts's `search_with` takes a `alloc::string::String`, but the panel's user is a `u32`: take the panel's user",
        ]
    );
    assert_eq!(
        table.spec.callback_problems::<String>("Posts"),
        [
            "Posts's `scheduled` tab's `query_with` takes a `u32`, but the panel's user is a `alloc::string::String`: take the \
          panel's user"
        ]
    );
}

#[test]
fn a_filters_popover_is_as_wide_as_the_columns_it_sets_need() {
    let width = |table: Table<Post>| table.to_schema().filters_form_width;
    assert_eq!(width(Table::new()), Some(Width::Small));
    assert_eq!(width(Table::new().filters_form_columns(2)), Some(Width::Large));
    assert_eq!(width(Table::new().filters_form_columns(4)), Some(Width::FiveExtraLarge));
    assert_eq!(
        width(
            Table::new()
                .filters_form_columns(2)
                .filters_layout(FiltersLayout::Modal)
        ),
        Some(Width::Large)
    );
    assert_eq!(
        width(Table::new().filters_form_columns(4).filters_form_width(Width::Medium)),
        Some(Width::Medium)
    );
}

#[test]
fn a_card_takes_the_record_title_unless_the_columns_take_their_places() {
    let cards = |table: schema::Table| -> Vec<_> { table.columns.iter().map(|column| column.card).collect() };
    assert_eq!(
        cards(table().spec.to_titled_schema(Some("title"))),
        [
            None,
            Some(CardRole::Title),
            Some(CardRole::Badge),
            Some(CardRole::Meta),
            Some(CardRole::Meta)
        ]
    );
    let placed = Table::<Post>::new().columns((
        TextColumn::new(Post::TITLE).card_title(),
        TextColumn::new(Post::BODY).card_description(),
        TextColumn::new(Post::RATING).badge().card_badge(),
        TextColumn::new(Post::CREATED_AT).date_time().card_meta(),
        TextColumn::new(Post::ID),
    ));
    assert_eq!(
        cards(placed.spec.to_titled_schema(Some("title"))),
        [
            Some(CardRole::Title),
            Some(CardRole::Description),
            Some(CardRole::Badge),
            Some(CardRole::Meta),
            None
        ]
    );
}

#[test]
fn columns_and_filters_serialize() {
    let schema = serde_json::to_value(table().to_schema()).unwrap();
    assert_eq!(
        schema["columns"][0],
        json!({
            "component": "TextColumn",
            "name": "id",
            "label": "ID",
            "sortable": true,
            "searchable": false,
            "toggleable": false,
            "card": "title",
        })
    );
    assert_eq!(schema["columns"][2]["component"], json!("TextColumn"));
    assert_eq!(schema["columns"][2]["badge"], json!(true));
    assert_eq!(schema["columns"][3]["component"], json!("IconColumn"));
    assert_eq!(schema["columns"][4]["format"], json!("dateTime"));
    assert_eq!(schema["columns"][4]["label"], json!("Created at"));
    assert_eq!(
        schema["filters"][0],
        json!({ "component": "TernaryFilter", "name": "scheduled", "label": "Scheduled" })
    );
    assert_eq!(schema["filters"][2]["label"], json!("Exact title"));
    assert_eq!(schema["recordActions"], json!([]));
}

#[test]
fn sorting_and_searching_are_whitelisted() {
    let table = table();
    assert_eq!(table.spec.sortable_columns(), ["id", "title", "created_at"]);
    assert_eq!(table.spec.searchable_columns(), ["title", "body"]);
    assert_eq!(
        table
            .spec
            .filters
            .iter()
            .filter_map(|filter| filter.filter().column())
            .collect::<Vec<_>>(),
        ["published_at", "published", "title"]
    );
}

#[test]
fn the_table_searches_its_searchable_columns_and_those_it_adds() {
    let table = table().searchable((Post::ID, Post::TITLE)).searchable([Post::VIEWS]);
    assert_eq!(table.spec.searchable_columns(), ["title", "body", "id", "views"]);
    assert!(table.to_schema().searchable);

    let unsearchable = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),));
    assert!(unsearchable.spec.searchable_columns().is_empty());
    let schema = serde_json::to_value(unsearchable.to_schema()).unwrap();
    assert!(schema.get("searchable").is_none(), "no search box: {schema}");
}

#[test]
fn the_search_names_its_labels_only_where_the_columns_cant() {
    assert_eq!(table().to_schema().search_labels, None);
    let added = table().searchable((Post::ID, Post::VIEWS));
    assert_eq!(
        added.to_schema().search_labels,
        Some(vec!["Title".into(), "Body".into(), "Views".into()])
    );
    assert_eq!(
        table()
            .search_with(|query, _: &String, _: &str| query)
            .to_schema()
            .search_labels,
        Some(Vec::new())
    );
}

#[test]
fn an_added_search_column_that_the_table_withholds_isnt_searched() {
    let table = rated().searchable((Post::RATING, Post::ID));
    assert_eq!(table.spec.searchable_columns(), ["title", "id"]);
    let admin = ready(table.spec.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    assert_eq!(admin.searchable_columns(), ["title", "rating", "id"]);
}

#[test]
fn a_search_splits_into_words_unless_told_not_to() {
    let table = table();
    assert_eq!(table.spec.search_terms("  rust   release\t"), ["rust", "release"]);
    assert_eq!(
        table.spec.search_terms(r#""rust release" notes"#),
        ["rust release", "notes"]
    );
    assert_eq!(table.spec.search_terms(r#""" "#), Vec::<String>::new());
    assert_eq!(table.spec.search_terms("   "), Vec::<String>::new());
    let many = vec!["w"; MAX_SEARCH_TERMS + 1].join(" ");
    assert_eq!(table.spec.search_terms(&many), std::slice::from_ref(&many));
    let long = "x".repeat(MAX_SEARCH_LENGTH + 10);
    assert_eq!(table.spec.search_terms(&long)[0].len(), MAX_SEARCH_LENGTH);

    let whole = table.without_split_search_terms();
    assert_eq!(whole.spec.search_terms(" rust  release "), ["rust  release"]);
    assert_eq!(whole.spec.search_terms(" "), Vec::<String>::new());
}

#[test]
fn filter_values_become_constraints() {
    let values = on([
        ("scheduled", "0"),
        ("published", "true"),
        ("title", "Hello"),
        ("unknown", "1"),
    ]);
    assert_eq!(
        table().spec.constraints(None, values),
        [
            Constraint::Equals("published", json!(true)),
            Constraint::IsNull("published_at"),
            Constraint::Equals("title", json!("Hello")),
        ]
    );
    assert_eq!(
        table().spec.constraints(None, on([("scheduled", "1")])),
        [Constraint::IsNotNull("published_at")]
    );
    assert!(table().spec.constraints(None, on([("scheduled", "maybe")])).is_empty());
}

#[test]
fn relationship_filters_get_their_options() {
    let table = Table::<Post>::new().filters((
        SelectFilter::relationship(Post::user, User::NAME).name("author"),
        SelectFilter::new(Post::ID).options([(1, "One")]),
        TernaryFilter::new(Post::PUBLISHED),
    ));
    assert!(table.spec.loads_relationship_options("user"));
    assert!(!table.spec.loads_relationship_options("category"));
    let mut schema = table.to_schema();
    table
        .spec
        .fill_relationship_options(&mut schema, "user", vec![option("7", "Ann")]);
    let schema = serde_json::to_value(schema).unwrap();
    assert_eq!(schema["filters"][0]["options"], json!({ "7": "Ann" }));
    assert!(schema["filters"][0].get("searchable").is_none());
    assert_eq!(schema["filters"][1]["options"], json!({ "1": "One" }));
    assert!(schema["filters"][2].get("options").is_none());
}

fn option(value: &str, label: &str) -> schema::SelectOption {
    schema::SelectOption::new(value, label)
}

#[test]
fn a_relationship_filter_of_more_records_than_it_loads_searches_them() {
    let table = Table::<Post>::new().filters((SelectFilter::relationship(Post::user, User::NAME),));
    let mut schema = table.to_schema();
    let options = (0..=OPTIONS_LIMIT).map(|key| option(&key.to_string(), "Ann")).collect();
    table.spec.fill_relationship_options(&mut schema, "user", options);
    let filter = &schema.filters[0].props;
    assert_eq!(
        filter["options"].as_object().map(Map::len),
        Some(OPTIONS_LIMIT as usize)
    );
    assert_eq!(filter["searchable"], json!(true));
}

#[test]
fn a_default_sort_sorts_a_query_that_asks_for_none() {
    let scheduled = table().default_sort(Post::PUBLISHED_AT, SortDirection::Desc);
    assert_eq!(
        scheduled.spec.sortable_columns(),
        ["id", "title", "created_at", "published_at"]
    );
    let schema = scheduled.to_schema();
    assert_eq!(
        serde_json::to_value(&schema).unwrap()["defaultSort"],
        json!({ "column": "published_at", "descending": true })
    );

    let query = TableQuery::parse("search=x").apply_defaults(&schema, "search=x");
    assert_eq!(sort_param(&query.sort), "-published_at");
    let query = TableQuery::parse("sort=title").apply_defaults(&schema, "sort=title");
    assert_eq!(sort_param(&query.sort), "title");

    let sorted = table().default_sort(Post::TITLE, SortDirection::Asc);
    assert_eq!(sorted.spec.sortable_columns(), ["id", "title", "created_at"]);
    let query = TableQuery::parse("").apply_defaults(&sorted.to_schema(), "");
    assert_eq!(sort_param(&query.sort), "title");
    assert!(
        TableQuery::parse("")
            .apply_defaults(&table().to_schema(), "")
            .sort
            .is_empty()
    );
}

#[test]
fn rows_link_to_their_page_unless_the_table_says_otherwise() {
    assert_eq!(table().spec.record_url_of(&record(&Post)), RecordUrl::Page);
    assert_eq!(
        table().without_record_url().spec.record_url_of(&record(&Post)),
        RecordUrl::Disabled
    );
    assert_eq!(
        table()
            .record_url_with(|_| "/blog/hello".to_owned())
            .spec
            .record_url_of(&record(&Post)),
        RecordUrl::Url("/blog/hello".into())
    );
    assert_eq!(
        table().record_url_with(|_| None).spec.record_url_of(&record(&Post)),
        RecordUrl::Disabled
    );
}

#[test]
fn a_record_url_links_only_when_it_is_safe() {
    for url in ["/blog/1", "https://example.com", "mailto:a@b.c"] {
        let table = table().record_url_with(move |_| url.to_owned());
        assert_eq!(
            table.spec.record_url_of(&record(&Post)),
            RecordUrl::Url(url.to_owned()),
            "{url}"
        );
    }
    for url in ["javascript:alert(1)", " JavaScript:alert(1)", "data:text/html,x"] {
        let table = table().record_url_with(move |_| url.to_owned());
        assert_eq!(table.spec.record_url_of(&record(&Post)), RecordUrl::Disabled, "{url}");
    }
}

#[test]
fn create_another_is_on_unless_turned_off() {
    assert!(table().to_schema().create_another);
    assert!(!table().without_create_another().to_schema().create_another);
}

#[test]
fn a_nullable_bool_is_filtered_on_its_value() {
    let table = Table::<Post>::new().filters([TernaryFilter::new(Post::FEATURED)]);
    assert_eq!(
        table.spec.constraints(None, on([("featured", "1")])),
        [Constraint::Equals("featured", json!(true))]
    );
    assert_eq!(
        table.spec.constraints(None, on([("featured", "0")])),
        [Constraint::Equals("featured", json!(false))]
    );
}

#[derive(Clone, serde::Serialize)]
struct Viewer {
    is_admin: bool,
}

impl laravel::auth::Authenticatable for Viewer {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        1
    }

    fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

fn view_rating(viewer: &Viewer) -> bool {
    viewer.is_admin
}

fn names(schema: &[impl serde::Serialize]) -> Vec<Value> {
    schema
        .iter()
        .map(|item| serde_json::to_value(item).unwrap()["name"].clone())
        .collect()
}

fn rated() -> Table<Post> {
    Table::new()
        .columns((
            TextColumn::new(Post::TITLE).sortable().searchable(),
            TextColumn::new(Post::RATING)
                .money("EUR")
                .sortable()
                .visible_for(view_rating),
            TextColumn::new(Post::BODY).searchable().sortable().hidden(),
        ))
        .filters((
            TernaryFilter::new(Post::RATING).name("rated"),
            TernaryFilter::new(Post::BODY).name("has_body"),
            TernaryFilter::new(Post::FEATURED),
        ))
        .default_sort(Post::RATING, SortDirection::Desc)
}

fn view_title(_viewer: Option<&Viewer>) -> bool {
    true
}

#[test]
fn a_select_columns_disabled_options_are_the_users() {
    let table = Table::<Post>::new().columns((SelectColumn::new(Post::TITLE)
        .options([("draft", "Draft"), ("sent", "Sent")])
        .disabled_options_with(|value, offer| {
            assert_eq!(offer.field(), "title");
            value == "sent" && !offer.user::<Viewer>().is_some_and(|viewer| viewer.is_admin)
        }),));
    let disabled = |user: Option<Viewer>| {
        let seen = ready(table.spec.for_user(user.as_ref())).unwrap();
        let again = ready(seen.for_user(user.as_ref())).unwrap();
        assert_eq!(seen.to_schema(), again.to_schema());
        seen.to_schema().columns[0].props.get("disabledOptions").cloned()
    };
    assert_eq!(disabled(Some(Viewer { is_admin: false })), Some(json!(["sent"])));
    assert_eq!(disabled(None), Some(json!(["sent"])));
    assert_eq!(disabled(Some(Viewer { is_admin: true })), None);
    let access = ready(table.spec.access(Some(&Viewer { is_admin: false }))).unwrap();
    assert_eq!(
        serde_json::to_value(access).unwrap()["disabled_options"],
        json!({ "title": ["sent"] }),
        "the schema's key tells the users apart"
    );
}

#[test]
fn a_guest_sees_the_columns_whose_ability_takes_one_and_writes_nothing() {
    let table = rated().columns((TextColumn::new(Post::BODY).visible_for(view_title),));
    let guest = ready(table.spec.for_user(None::<&Viewer>)).unwrap();
    assert!(
        guest.is_withheld("rating"),
        "an ability that takes `&Viewer` denies a guest"
    );
    assert!(
        !guest.is_withheld("body"),
        "one that takes `Option<&Viewer>` runs for a guest"
    );
    assert!(guest.is_read_only() && guest.to_schema().read_only);
    let admin = ready(table.spec.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    assert!(!admin.is_read_only());
}

#[test]
fn a_full_text_search_reads_its_index_only_for_a_user_who_may_search_each_of_its_columns() {
    let mut table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::TITLE).searchable(),
            TextColumn::new(Post::BODY).searchable().visible_for(view_rating),
        ))
        .searchable((Post::ID,))
        .search_mode(SearchMode::FullText);
    table.spec.index_full_text(|name| name != "id");

    let admin = ready(table.spec.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    assert_eq!(admin.full_text_columns(), Some(&["title", "body"][..]));
    assert!(admin.orders_by_relevance(Some("rust")));
    assert_eq!(admin.to_schema().search_mode, SearchMode::FullText);

    // MySQL has no index over the title alone, and a match in the body would tell what it holds.
    let writer = ready(table.spec.for_user(Some(&Viewer { is_admin: false }))).unwrap();
    assert_eq!(writer.searchable_columns(), ["title", "id"]);
    assert_eq!(writer.full_text_columns(), None);
    assert!(!writer.orders_by_relevance(Some("rust")));
    assert_eq!(writer.to_schema().search_mode, SearchMode::Contains);
    assert_eq!(writer.matching_search_mode(), SearchMode::Contains);
}

#[test]
fn an_engine_searches_only_for_a_user_from_whom_the_table_withholds_no_field_of_its_index() {
    let title = || TextColumn::new(Post::TITLE).searchable();
    let body = || TextColumn::new(Post::BODY);
    let computed = TextColumn::computed("summary", |_: &Post| "Hello")
        .searchable_by([Post::TITLE])
        .searchable_by([Post::BODY]);
    let (engine, contains) = (SearchMode::Engine, SearchMode::Contains);
    for (table, admin, writer) in [
        // The index's own business: the table never declares the body.
        (Table::<Post>::new().columns((title(),)), engine, engine),
        (
            Table::new().columns((title(), TextColumn::new(Post::RATING).visible_for(view_rating))),
            engine,
            engine,
        ),
        (
            Table::new().columns((title(), body().visible_for(view_rating))),
            engine,
            contains,
        ),
        (
            Table::new().columns((title(), computed.visible_for(view_rating))),
            engine,
            contains,
        ),
        (Table::new().columns((title(), body().hidden())), contains, contains),
    ] {
        let mut spec = TableSpec::from(table.fake_search_engine(vec!["title", "body"], Vec::new));
        spec.index_full_text(|name| name != "id");
        for (is_admin, mode) in [(true, admin), (false, writer)] {
            let seen = ready(spec.for_user(Some(&Viewer { is_admin }))).unwrap();
            assert_eq!(seen.matching_search_mode(), mode, "admin: {is_admin}");
            assert_eq!(seen.to_schema().search_mode, mode, "admin: {is_admin}");
        }
    }
}

#[test]
fn a_column_shows_only_to_the_users_its_ability_allows() {
    let values = on([("rated", "1"), ("has_body", "1"), ("featured", "1")]);
    for table in [
        TableSpec::from(rated()),
        ready(rated().spec.for_user(Some(&Viewer { is_admin: false }))).unwrap(),
    ] {
        let schema = table.to_schema();
        assert_eq!(names(&schema.columns), [json!("title")]);
        assert_eq!(names(&schema.filters), [json!("featured")]);
        assert_eq!(schema.default_sort, None);
        assert_eq!(table.sortable_columns(), ["title"]);
        assert_eq!(table.searchable_columns(), ["title"]);
        assert_eq!(table.sort_columns("rating"), None);
        assert_eq!(
            table.constraints(None, &values),
            [Constraint::Equals("featured", json!(true))]
        );
        assert!(table.is_withheld("rating") && table.is_withheld("body") && !table.is_withheld("title"));
    }

    let table = ready(rated().spec.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    let schema = table.to_schema();
    assert_eq!(names(&schema.columns), [json!("title"), json!("rating")]);
    assert_eq!(schema.columns[1].props["numeric"], json!({ "currency": "EUR" }));
    assert_eq!(names(&schema.filters), [json!("rated"), json!("featured")]);
    assert_eq!(schema.default_sort.unwrap().column, "rating");
    assert_eq!(table.sortable_columns(), ["title", "rating"]);
    assert_eq!(table.searchable_columns(), ["title"]);
    assert_eq!(table.sort_columns("rating"), Some(vec!["rating"]));
    assert_eq!(table.constraints(None, &values).len(), 2);
    assert!(!table.is_withheld("rating") && table.is_withheld("body"));
}

async fn unread(table: &TableSpec, query: &str) -> Vec<String> {
    table.unread(&TableQuery::parse(query), &None::<&Viewer>).await.unwrap()
}

#[tokio::test]
async fn a_run_on_every_match_names_what_the_table_doesnt_read() {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::TITLE).searchable_individually(),
            TextColumn::new(Post::RATING),
        ))
        .filters((
            TernaryFilter::new(Post::PUBLISHED),
            SelectFilter::new(Post::RATING)
                .options([("1", "Poor"), ("5", "Great")])
                .multiple(),
            DateFilter::new(Post::PUBLISHED_AT),
            QueryFilter::new("mine").scope(|query: Vec<String>| query),
        ))
        .tabs([Tab::new("all"), Tab::new("published").filter(Post::PUBLISHED, true)])
        .spec;
    for read in [
        "",
        "filter[]=",
        "sort=-unknown&group=unknown&page=9",
        "tab=published&search_columns[title]=ann&filter[published]=0&filter[mine]=1",
        "filter[rating][]=1&filter[rating][]=5&filter[published_at]=2026-01-01..",
    ] {
        assert!(unread(&table, read).await.is_empty(), "{read}");
    }
    for (query, name) in [
        ("tab=archive", "tab"),
        ("search_columns[rating]=5", "search_columns.rating"),
        ("search_columns[unknown]=5", "search_columns.unknown"),
        ("layout=board", "layout"),
        ("layout=calendar", "layout"),
        ("filter[unknown]=1", "filters.unknown"),
        ("filter[published]=maybe", "filters.published"),
        ("filter[rating][]=1&filter[rating][]=9", "filters.rating"),
        ("filter[published_at]=last_9_days", "filters.published_at"),
        ("filter[published_at]=..", "filters.published_at"),
        ("filter[mine]=x", "filters.mine"),
    ] {
        assert_eq!(unread(&table, query).await, [name], "{query}");
    }
    let unsearchable = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),)).spec;
    assert_eq!(unread(&unsearchable, "search=ann&tab=all").await, ["search", "tab"]);
}

#[tokio::test]
async fn a_withheld_filter_reads_as_an_unknown_one() {
    let table = |is_admin| ready(rated().spec.for_user(Some(&Viewer { is_admin }))).unwrap();
    assert!(unread(&table(true), "filter[rated]=1").await.is_empty());
    assert_eq!(unread(&table(false), "filter[rated]=1").await, ["filters.rated"]);
    assert_eq!(unread(&table(false), "filter[rated]=maybe").await, ["filters.rated"]);
}

#[test]
fn a_lens_withholds_what_its_resources_table_withholds_unless_it_has_the_column() {
    let mut lens = TableSpec::from(
        Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .filters((TernaryFilter::new(Post::RATING).name("rated"),)),
    );
    lens.withhold_as(&TableSpec::from(rated()));
    assert!(lens.is_withheld("rating"), "before the user is known");
    for is_admin in [true, false] {
        let seen = ready(lens.for_user(Some(&Viewer { is_admin }))).unwrap();
        assert_eq!(seen.is_withheld("rating"), !is_admin);
        assert_eq!(seen.to_schema().filters.len(), usize::from(is_admin));
        assert_eq!(names(&seen.to_schema().columns), [json!("title")]);
    }

    let mut lens = TableSpec::from(Table::<Post>::new().columns((TextColumn::new(Post::RATING),)));
    lens.withhold_as(&TableSpec::from(rated()));
    let writer = ready(lens.for_user(Some(&Viewer { is_admin: false }))).unwrap();
    assert!(
        !writer.is_withheld("rating"),
        "the lens shows the column by its own rule"
    );
}

#[test]
fn a_column_that_another_column_shows_isnt_withheld() {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::BODY).searchable().hidden(),
            TextColumn::new(Post::BODY).limit(20),
        ))
        .filters([TernaryFilter::new(Post::BODY)]);
    assert!(!table.spec.is_withheld("body"));
    assert_eq!(names(&table.to_schema().columns), [json!("body")]);
    assert!(table.spec.searchable_columns().is_empty());
    assert_eq!(
        table.spec.constraints(None, on([("body", "1")])),
        [Constraint::IsNotNull("body")]
    );
}

#[test]
fn a_column_kept_out_of_a_client_leaves_however_many_columns_show_it() {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::TITLE)
                .sortable()
                .searchable()
                .description(Post::BODY),
            TextColumn::new(Post::BODY).sortable().searchable(),
            TextColumn::new(Post::RATING).sortable(),
            // Its closure may read the body.
            TextColumn::computed("excerpt", |_: &Post| "kept out"),
        ))
        .default_sort(Post::BODY, SortDirection::Desc)
        .filters([TernaryFilter::new(Post::BODY), TernaryFilter::new(Post::RATING)])
        .spec
        .withholding(&["body"]);
    assert!(table.is_withheld("body"));
    // The title stays without the body under it, which no row carries.
    assert_eq!(names(&table.to_schema().columns), [json!("title"), json!("rating")]);
    assert_eq!(names(&table.to_schema().filters), [json!("rating")]);
    assert_eq!(table.sort_names(), ["title", "rating"]);
    assert_eq!(table.searchable_columns(), ["title"]);
    assert_eq!(table.constraints(None, on([("body", "1")])), []);
}

// As `#[halogen::resource]` declares a table over a model whose `user_id` is the foreign key of `user`.
fn signed(column: impl TableColumn<Post>) -> TableSpec {
    let keys = [RelationKey::new(
        Post::user,
        RelationValue::Column("name"),
        "user__name",
    )];
    let table = Table::with_relation_keys(keys)
        .columns((TextColumn::new(Post::TITLE), column))
        .filters((
            SelectFilter::relationship(Post::user, User::NAME).name("author"),
            QueryBuilder::new().constraints((
                TextConstraint::new(Post::TITLE),
                RelationshipConstraint::new(Post::user),
            )),
        ))
        .groups([Group::new(Post::TITLE)])
        .default_group(Group::relationship(Post::user, User::NAME));
    let mut table = TableSpec::from(table);
    table.foreign_keys = vec![("user", "user_id")];
    table
}

#[test]
fn a_relation_whose_foreign_key_is_withheld_neither_groups_nor_filters() {
    let table = signed(TextColumn::new(Post::USER_ID).visible_for(view_rating));
    let grouped = TableQuery::parse("group=user__name");
    let values = on([("author", "7")]);

    let writer = ready(table.for_user(Some(&Viewer { is_admin: false }))).unwrap();
    for seen in [&writer, &table.clone().withholding(&["user_id"])] {
        let schema = seen.to_schema();
        assert_eq!(names(&schema.groups), [json!("title")]);
        assert_eq!(schema.default_group, None);
        assert_eq!(seen.group_order(&grouped), None);
        assert_eq!(names(&schema.filters), [json!("builder")]);
        assert_eq!(
            names(schema.filters[0].props["constraints"].as_array().unwrap()),
            [json!("title")]
        );
        assert!(seen.constraints(None, &values).is_empty());
    }

    let admin = ready(table.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    let schema = admin.to_schema();
    assert_eq!(names(&schema.groups), [json!("user__name"), json!("title")]);
    assert_eq!(schema.default_group.unwrap().column, "user__name");
    assert!(admin.group_order(&grouped).is_some());
    assert_eq!(names(&schema.filters), [json!("author"), json!("builder")]);
    assert_eq!(
        names(schema.filters[1].props["constraints"].as_array().unwrap()),
        [json!("title"), json!("user")]
    );
    assert_eq!(admin.constraints(None, &values).len(), 1);

    // The boot checks read every group, and the options' endpoint a filter that it found in the user's table.
    assert_eq!(table.group_columns(), [("user__name", false), ("title", false)]);
    assert!(table.relationship_options("user", 1).is_some());
}

#[test]
fn what_shows_a_relation_leaves_with_its_kept_out_foreign_key() {
    let keys = [
        RelationKey::new(Post::user, RelationValue::Column("name"), "user__name"),
        RelationKey::new(Post::user, RelationValue::Column("email"), "user__email"),
        RelationKey::new(Post::comments, RelationValue::Count, "comments_count"),
    ];
    let mut table = Table::with_relation_keys(keys)
        .columns((
            TextColumn::new(Post::TITLE).searchable(),
            TextColumn::relationship(Post::user, User::NAME)
                .sortable()
                .searchable()
                .searchable_individually(),
            TextColumn::count(Post::comments).sortable(),
        ))
        .searchable([(Post::user, User::EMAIL)])
        .spec;
    table.foreign_keys = vec![("user", "user_id")];
    let query = TableQuery::parse("search_columns%5Buser__name%5D=ann&sort=user__name");

    assert_eq!(table.searchable_columns(), ["title", "user__name", "user__email"]);
    assert_eq!(table.individual_searches(&query).len(), 1);

    let table = table.withholding(&["user_id"]);
    assert_eq!(
        names(&table.to_schema().columns),
        [json!("title"), json!("comments_count")]
    );
    assert_eq!(table.searchable_columns(), ["title"]);
    assert_eq!(table.search_labels(), None);
    assert!(table.individual_searches(&query).is_empty());
    assert_eq!(table.sort_names(), ["comments_count"]);
    assert_eq!(table.sort_columns("user__name"), None);
}

#[test]
fn a_relation_whose_title_is_withheld_neither_groups_nor_filters_by_it() {
    let table = signed(TextColumn::relationship(Post::user, User::NAME).visible_for(view_rating));
    let schema = ready(table.for_user(Some(&Viewer { is_admin: false })))
        .unwrap()
        .to_schema();
    assert_eq!(names(&schema.groups), [json!("title")]);
    assert_eq!(names(&schema.filters), [json!("builder")]);
    assert_eq!(
        names(schema.filters[0].props["constraints"].as_array().unwrap()),
        [json!("title"), json!("user")],
        "whether a post has an author tells no name"
    );
    let schema = ready(table.for_user(Some(&Viewer { is_admin: true })))
        .unwrap()
        .to_schema();
    assert_eq!(names(&schema.groups), [json!("user__name"), json!("title")]);
    assert_eq!(names(&schema.filters), [json!("author"), json!("builder")]);
}

#[test]
fn computed_columns_compute_their_states_and_sort_by_their_columns() {
    let table = Table::<Post>::new().columns((
        TextColumn::new(Post::TITLE),
        TextColumn::computed("headline", |_: &Post| "Hello")
            .sortable_by([Post::TITLE])
            .sortable_by([Post::BODY]),
        TextColumn::computed("score", |_: &Post| 3).visible_for(view_rating),
    ));
    assert_eq!(
        table.spec.computed_states(&record(&Post), LazyStates::Inline),
        Map::from_iter([("headline".to_owned(), json!("Hello"))])
    );
    assert_eq!(table.spec.sortable_columns(), ["headline"]);
    assert_eq!(table.spec.sort_columns("headline"), Some(vec!["title", "body"]));
    assert_eq!(table.spec.sort_columns("title"), None);
    let admin = ready(table.spec.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    assert_eq!(
        admin.computed_states(&record(&Post), LazyStates::Inline)["score"],
        json!(3)
    );
}

#[test]
fn a_list_leaves_a_lazy_columns_value_out_of_its_rows_until_its_page_asks_for_it() {
    let table = Table::<Post>::new().columns((
        TextColumn::computed("headline", |_: &Post| "Hello"),
        TextColumn::computed("views", |_: &Post| 1280).lazy(),
    ));
    let headline = Map::from_iter([("headline".to_owned(), json!("Hello"))]);
    let views = Map::from_iter([("views".to_owned(), json!(1280))]);
    assert!(table.spec.has_lazy_columns());
    assert_eq!(
        table.spec.computed_states(&record(&Post), LazyStates::Deferred),
        headline
    );
    assert_eq!(table.spec.computed_states(&record(&Post), LazyStates::Loaded), headline);
    assert_eq!(table.spec.lazy_states(&record(&Post)), views);
    let mut inline = headline;
    inline.extend(views);
    assert_eq!(table.spec.computed_states(&record(&Post), LazyStates::Inline), inline);
    let schema = table.to_schema();
    assert_eq!(schema.columns[1].props["lazy"], json!(true));
    assert!(schema.columns[0].props.get("lazy").is_none());
}

#[test]
fn a_loaded_column_shows_nothing_where_no_page_asks_for_it() {
    let load = async |ids: Vec<i64>| Ok(ids.into_iter().map(|id| (id, 1280)).collect());
    let table = Table::<Post>::new().columns((TextColumn::loaded("views", |_: &Post| 7_i64, load),));
    assert_eq!(
        table.spec.computed_states(&record(&Post), LazyStates::Inline),
        Map::from_iter([("views".to_owned(), Value::Null)])
    );
    assert!(
        table
            .spec
            .computed_states(&record(&Post), LazyStates::Deferred)
            .is_empty()
    );
}

#[test]
fn a_lazy_columns_value_comes_rendered_as_its_rows_would() {
    let table = Table::<Post>::new().columns((
        TextColumn::computed("summary", |_: &Post| "**Bold** <script>alert(1)</script>".to_owned())
            .markdown()
            .lazy(),
        TextColumn::computed("note", |_: &Post| {
            "<p onclick=\"steal()\">Hi</p><script>alert(1)</script>".to_owned()
        })
        .html()
        .lazy(),
    ));
    let states = table.spec.lazy_states(&record(&Post));
    assert_eq!(states["summary"], json!("<strong>Bold</strong> "));
    assert_eq!(states["note"], json!("<p>Hi</p>"));
}

#[test]
fn rows_carry_their_cells_states_and_rendered_values() {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::TITLE).tooltip_with(|_: &Post| Some("Pinned".to_owned())),
            TextColumn::new(Post::BODY).markdown(),
            IconColumn::new(Post::PUBLISHED).boolean().color_with(|_: &Post| None),
        ))
        .record_actions_position(RecordActionsPosition::BeforeCells);
    assert_eq!(
        table.spec.computed_states(&record(&Post), LazyStates::Inline),
        Map::from_iter([(
            schema::CELL_STATES.to_owned(),
            json!({ "title": { "tooltip": "Pinned" } })
        )])
    );
    assert_eq!(
        serde_json::to_value(table.to_schema()).unwrap()["recordActionsPosition"],
        json!("beforeCells")
    );

    let mut records = json!({ "data": [{ "title": "*Hi*", "body": "*Hi*" }], "total": 1 });
    table.spec.render_values(&mut records);
    assert_eq!(records["data"][0], json!({ "title": "*Hi*", "body": "<em>Hi</em>" }));
}

#[test]
#[should_panic(expected = "checks another user")]
fn visibility_is_checked_for_the_panels_user_type() {
    let _ = ready(rated().spec.for_user(Some(&"guest")));
}

fn tabbed() -> Table<Post> {
    table().tabs([
        Tab::new("all"),
        Tab::new("published").filter(Post::PUBLISHED, true).badge_count(),
    ])
}

#[test]
fn the_open_tab_constrains_the_list_and_the_first_is_open_without_one() {
    let table = tabbed();
    let published = || Constraint::Equals("published", json!(true));
    assert_eq!(table.spec.constraints(Some("published"), on([])), [published()]);
    assert!(table.spec.constraints(Some("all"), on([])).is_empty());
    assert!(table.spec.constraints(Some("unknown"), on([])).is_empty());
    assert_eq!(
        table.spec.constraints(Some("published"), on([("title", "Hello")])),
        [Constraint::Equals("title", json!("Hello")), published()]
    );
    let first = Table::<Post>::new().tabs([
        Tab::new("published").filter(Post::PUBLISHED, true),
        Tab::new("drafts").filter(Post::PUBLISHED, false),
    ]);
    assert_eq!(first.spec.constraints(None, on([])), [published()]);
    assert_eq!(first.spec.constraints(Some("unknown"), on([])), [published()]);
}

#[test]
fn a_tab_queries_through_its_closure_after_the_filters() {
    let table = Table::<Post>::new()
        .filters([TernaryFilter::new(Post::FEATURED)])
        .tabs([Tab::new("mine").query_with(|mut query: Vec<String>, user: &String| {
            query.push(format!("posts of {user}"));
            query
        })]);
    let constraints = table.spec.constraints(None, on([("featured", "1")]));
    assert_eq!(constraints[0], Constraint::Equals("featured", json!(true)));
    assert_eq!(queried(&constraints[1]), ["posts of ann"]);
}

#[test]
fn tabs_parse_from_the_query_string_and_open_the_first_by_default() {
    let schema = tabbed().to_schema();
    assert_eq!(
        serde_json::to_value(&schema).unwrap()["tabs"],
        json!([{ "name": "all", "label": "All" }, { "name": "published", "label": "Published", "badgeCount": true }])
    );
    let query = TableQuery::parse("tab=published").apply_defaults(&schema, "tab=published");
    assert_eq!(query.tab.as_deref(), Some("published"));
    assert!(query.filters.is_empty());
    for raw in ["", "tab=other"] {
        let query = TableQuery::parse(raw).apply_defaults(&schema, raw);
        assert_eq!(query.tab.as_deref(), Some("all"), "{raw:?}");
    }
    let defaulted = tabbed().default_tab("published").to_schema();
    assert_eq!(
        TableQuery::parse("").apply_defaults(&defaulted, "").tab.as_deref(),
        Some("published")
    );
    assert_eq!(
        TableQuery::parse("tab=all")
            .apply_defaults(&table().to_schema(), "tab=all")
            .tab,
        None
    );
}

#[test]
fn a_filter_and_a_tab_show_only_to_the_users_whom_they_are_for() {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::TITLE),))
        .filters((
            TernaryFilter::new(Post::PUBLISHED)
                .default(true)
                .visible_for(view_rating),
            TernaryFilter::new(Post::FEATURED),
        ))
        .filters_form_schema((
            FiltersSection::new("Website").filters(["published"]),
            FiltersGrid::new(2).filters(["featured"]),
        ))
        .tabs([
            Tab::new("unpublished")
                .filter(Post::PUBLISHED, false)
                .visible_for(view_rating),
            Tab::new("all"),
        ])
        .default_tab("unpublished");
    let seen_by = |is_admin| ready(table.spec.for_user(Some(&Viewer { is_admin }))).unwrap();

    let admin = seen_by(true);
    assert_eq!(names(&admin.to_schema().filters), ["published", "featured"]);
    assert_eq!(names(&admin.to_schema().tabs), ["unpublished", "all"]);
    assert_eq!(admin.to_schema().filters_form_schema.len(), 2);
    let asked = on([("published", "1"), ("featured", "1")]);
    assert_eq!(admin.constraints(Some("all"), asked.clone()).len(), 2);

    let writer = seen_by(false);
    let schema = writer.to_schema();
    assert_eq!(names(&schema.filters), ["featured"]);
    assert_eq!(names(&schema.tabs), ["all"]);
    assert_eq!(schema.filters_form_schema.len(), 1);
    assert_eq!(
        serde_json::to_value(&schema.filters_form_schema[0]).unwrap()["filters"],
        json!(["featured"])
    );
    assert_eq!(schema.default_tab, None);
    assert_eq!(
        writer.constraints(Some("unpublished"), asked),
        [Constraint::Equals("featured", json!(true))]
    );
    let query = TableQuery::parse("tab=unpublished").apply_defaults(&schema, "tab=unpublished");
    assert_eq!(query.tab.as_deref(), Some("all"));
    assert!(query.filters.is_empty(), "the hidden filter's default doesn't apply");
    assert_eq!(
        writer.unread_filters(&TableQuery::parse("filter[published]=1")),
        ["published"]
    );

    let guest = ready(table.spec.for_user(None::<&Viewer>)).unwrap();
    assert_eq!(names(&guest.to_schema().tabs), ["all"]);
}

#[test]
fn a_filter_and_a_tab_for_another_user_type_fail_the_boot() {
    let table = Table::<Post>::new()
        .filters((TernaryFilter::new(Post::FEATURED).visible_for(view_rating),))
        .tabs([Tab::new("rated").visible_for(view_rating)]);
    let problems = table.spec.callback_problems::<String>("Posts");
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].starts_with("Posts's `featured` filter's `visible_for` takes a `"));
    assert!(problems[1].starts_with("Posts's `rated` tab's `visible_for` takes a `"));
    assert!(table.spec.callback_problems::<Viewer>("Posts").is_empty());
}

#[test]
fn two_tabs_of_one_name_fail_the_boot() {
    let twice = tabbed().tabs([Tab::new("published").filter(Post::PUBLISHED, false)]);
    assert_eq!(
        twice.spec.list_problems("Posts"),
        ["Posts's table has two tabs named `published`: keep one"]
    );
    assert!(tabbed().spec.list_problems("Posts").is_empty());
}

#[test]
fn a_filter_may_be_named_tab_and_reads_filter_tab() {
    let table = tabbed().filters([TernaryFilter::new(Post::FEATURED).name("tab")]);
    let query = TableQuery::parse("filter[tab]=1&tab=published");
    assert_eq!(query.filters["tab"], "1".into());
    assert_eq!(query.tab.as_deref(), Some("published"));
    assert_eq!(
        table.spec.constraints(query.tab.as_deref(), &query.filters),
        [
            Constraint::Equals("featured", json!(true)),
            Constraint::Equals("published", json!(true))
        ]
    );
}

#[test]
fn defaults_filter_a_list_whose_query_string_sets_no_filter() {
    let schema = Table::<Post>::new()
        .filters((
            SelectFilter::new(Post::ID).multiple().default([1, 2]),
            TernaryFilter::new(Post::PUBLISHED).default(true),
            QueryFilter::new("mine").default(),
            TernaryFilter::new(Post::FEATURED),
        ))
        .to_schema();
    let defaults = BTreeMap::from([
        ("id".to_owned(), FilterValue::from(["1", "2"])),
        ("mine".to_owned(), "1".into()),
        ("published".to_owned(), "1".into()),
    ]);
    for raw in ["", "search=x&page=2", "tab=all"] {
        let filters = TableQuery::parse(raw).apply_defaults(&schema, raw).filters;
        assert_eq!(filters, defaults, "{raw:?}");
    }
    let featured = TableQuery::parse("filter[featured]=1").apply_defaults(&schema, "filter[featured]=1");
    assert_eq!(featured.filters, BTreeMap::from([("featured".to_owned(), "1".into())]));
    for cleared in ["filter[]=", "filter%5B%5D="] {
        assert!(
            TableQuery::parse(cleared)
                .apply_defaults(&schema, cleared)
                .filters
                .is_empty()
        );
    }
}

#[test]
fn layout_empty_state_and_polling_are_in_the_schema() {
    let schema = table()
        .filters_layout(FiltersLayout::AboveContent)
        .empty_state_heading("No posts yet")
        .empty_state_description("Write the first one.")
        .empty_state_icon(Icon::Newspaper)
        .poll(Duration::from_secs(10))
        .to_schema();
    let schema = serde_json::to_value(schema).unwrap();
    assert_eq!(
        [
            &schema["filtersLayout"],
            &schema["emptyStateHeading"],
            &schema["emptyStateDescription"],
            &schema["emptyStateIcon"],
            &schema["pollingInterval"],
        ],
        [
            &json!("aboveContent"),
            &json!("No posts yet"),
            &json!("Write the first one."),
            &json!("newspaper"),
            &json!(10_000),
        ]
    );
    let plain = serde_json::to_value(table().to_schema()).unwrap();
    assert_eq!(
        [
            &plain["filtersLayout"],
            &plain["filtersFormColumns"],
            &plain["filtersFormWidth"]
        ],
        [
            &json!("dropdown"),
            &json!({ "default": 1, "md": 2, "2xl": 3, "4xl": 4 }),
            &json!("sm")
        ]
    );
    for key in ["tabs", "emptyStateHeading", "pollingInterval", "pollingToggle"] {
        assert!(plain.get(key).is_none(), "{key}");
    }
}

#[test]
fn a_polling_toggle_shows_on_a_table_that_polls() {
    let toggled = table().poll(Duration::from_secs(30)).polling_toggle();
    assert_eq!(
        serde_json::to_value(toggled.to_schema()).unwrap()["pollingToggle"],
        json!(true)
    );
    let still = serde_json::to_value(table().polling_toggle().to_schema()).unwrap();
    assert!(still.get("pollingToggle").is_none());
}

#[test]
fn selection_persistence_and_density_are_in_the_schema_and_survive_a_user_check() {
    let plain = serde_json::to_value(table().to_schema()).unwrap();
    for key in ["selectable", "withoutQueryPersistence", "density"] {
        assert!(plain.get(key).is_none(), "{key}");
    }
    let table = table()
        .selectable()
        .without_query_persistence()
        .density(TableDensity::Comfortable);
    let checked = ready(table.spec.for_user(Some(&Viewer { is_admin: false }))).unwrap();
    let schema = serde_json::to_value(checked.to_schema()).unwrap();
    assert_eq!(schema["selectable"], json!(true));
    assert_eq!(schema["withoutQueryPersistence"], json!(true));
    assert_eq!(schema["density"], json!("comfortable"));
}

#[test]
fn a_searchable_relationship_filter_loads_its_options_only_when_it_preloads_them() {
    let table = Table::<Post>::new().filters((
        SelectFilter::relationship(Post::user, User::NAME)
            .name("searched")
            .searchable(),
        SelectFilter::relationship(Post::user, User::NAME)
            .name("preloaded")
            .searchable()
            .preload(),
    ));
    assert!(!table.spec.loads_relationship_options("other"));
    let mut schema = table.to_schema();
    table
        .spec
        .fill_relationship_options(&mut schema, "user", vec![option("7", "Ann")]);
    assert!(!schema.filters[0].props.contains_key("options"));
    assert_eq!(schema.filters[1].props["options"], json!({ "7": "Ann" }));
}

#[test]
fn a_columns_layout_adds_its_columns_and_lays_the_cards_out() {
    let table = Table::<Post>::new()
        .columns_layout((
            Split::new((
                Stack::new((TextColumn::new(Post::TITLE), TextColumn::new(Post::BODY))).alignment(Alignment::End),
                TextColumn::new(Post::VIEWS).grow(),
            ))
            .from(ContainerSize::Md),
            CollapsiblePanel::new((TextColumn::new(Post::CREATED_AT).date_time(),)).collapsed(),
        ))
        .content_grid(Responsive::default().from(ContainerSize::Md, 2));
    let schema = serde_json::to_value(table.to_schema()).unwrap();
    assert_eq!(
        names(&table.to_schema().columns),
        [json!("title"), json!("body"), json!("views"), json!("created_at")]
    );
    assert_eq!(schema["columns"][2]["grow"], json!(true));
    assert_eq!(
        schema["columnsLayout"],
        json!([
            {
                "type": "split",
                "from": "md",
                "components": [
                    {
                        "type": "stack",
                        "alignment": "end",
                        "components": [{ "type": "column", "name": "title" }, { "type": "column", "name": "body" }],
                    },
                    { "type": "column", "name": "views" },
                ],
            },
            {
                "type": "panel",
                "collapsible": true,
                "collapsed": true,
                "components": [{ "type": "column", "name": "created_at" }],
            },
        ])
    );
    assert_eq!(schema["contentGrid"], json!({ "md": 2 }));
}

#[test]
fn a_layout_and_a_group_keep_only_the_columns_that_the_user_sees() {
    let table = Table::<Post>::new()
        .columns_layout((
            Stack::new((TextColumn::new(Post::TITLE),)),
            CollapsiblePanel::new((TextColumn::new(Post::RATING).visible_for(view_rating),)),
        ))
        .column_group(
            ColumnGroup::new("Scores", (TextColumn::new(Post::VIEWS).visible_for(view_rating),))
                .alignment(Alignment::Start)
                .wrap_header(),
        );
    let editor = ready(table.spec.for_user(Some(&Viewer { is_admin: true })))
        .unwrap()
        .to_schema();
    assert_eq!(editor.columns_layout.len(), 2);
    assert_eq!(
        serde_json::to_value(&editor.column_groups).unwrap(),
        json!([{ "label": "Scores", "columns": ["views"], "alignment": "start", "wrapHeader": true }])
    );
    let reader = ready(table.spec.for_user(Some(&Viewer { is_admin: false })))
        .unwrap()
        .to_schema();
    assert_eq!(
        reader.columns_layout,
        [ColumnLayout::Stack {
            components: vec![ColumnLayout::Column { name: "title".into() }],
            alignment: None,
        }]
    );
    assert!(reader.column_groups.is_empty());
}

#[laravel::test(app = crate::i18n::tests::localized)]
fn a_table_reads_its_groups_and_its_filters_sections_in_each_requests_locale(_app: laravel::Application) {
    let table = Table::<Post>::new()
        .column_group(ColumnGroup::new("Calendar", (TextColumn::new(Post::VIEWS),)))
        .filters([TernaryFilter::new(Post::PUBLISHED)])
        .filters_form_schema([FiltersSection::new("Calendar")
            .description("Starts at")
            .filters(["published"])]);
    let words = || {
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        json!([
            schema["columnGroups"][0]["label"],
            schema["filtersFormSchema"][0]["heading"],
            schema["filtersFormSchema"][0]["description"],
        ])
    };
    assert_eq!(words(), json!(["Calendar", "Calendar", "Starts at"]));
    crate::i18n::set_locale("vi");
    assert_eq!(words(), json!(["Lịch", "Lịch", "Bắt đầu"]));
}

#[test]
fn a_table_is_read_only_for_the_users_its_ability_allows() {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::TITLE),))
        .read_only_for(|viewer: &Viewer| !viewer.is_admin);
    assert!(table.spec.is_read_only(), "unchecked, a table that may be read-only is");
    let reader = ready(table.spec.for_user(Some(&Viewer { is_admin: false }))).unwrap();
    assert!(reader.is_read_only());
    assert!(reader.to_schema().read_only);
    let admin = ready(table.spec.for_user(Some(&Viewer { is_admin: true }))).unwrap();
    assert!(!admin.is_read_only());
    assert!(!Table::<Post>::new().spec.is_read_only());
}

#[test]
fn rows_say_what_a_click_does_and_carry_their_color() {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::TITLE),))
        .record_click(RecordClick::Select)
        .record_color_with(|_: &Post| Some(Color::Danger))
        .striped()
        .column_borders()
        .heading("Posts")
        .description("Every post")
        .without_stacked_on_mobile();
    assert_eq!(
        table.spec.computed_states(&record(&Post), LazyStates::Inline)[schema::RECORD_COLOR],
        json!("danger")
    );
    let schema = serde_json::to_value(table.to_schema()).unwrap();
    for (key, value) in [
        ("recordClick", json!("select")),
        ("striped", json!(true)),
        ("columnBorders", json!(true)),
        ("heading", json!("Posts")),
        ("description", json!("Every post")),
        ("withoutStackedOnMobile", json!(true)),
    ] {
        assert_eq!(schema[key], value, "{key}");
    }
}

#[test]
fn a_column_action_and_an_empty_state_action_must_be_the_resources_own() {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::TITLE).action::<Publish>(),))
        .empty_state_action::<Publish>()
        .to_schema();
    assert_eq!(table.columns[0].props["action"], json!("publish"));
    let problems = action_problems("PostResource", &table, &PageHeaders::default());
    assert_eq!(
        problems,
        [
            "PostResource's `title` column runs `publish` on a click, which isn't among its `record_actions`: add \
             it there too",
            "PostResource's table offers `publish` in its empty state, which isn't among its \
             `index_header_actions`: add it there too",
        ]
    );
}

struct Publish;

impl ActionName for Publish {
    const NAME: &'static str = "publish";
}

#[test]
fn the_filters_schema_describes_each_filter_a_client_may_send() {
    use crate::form::json_schema::testing::assert_takes;
    use crate::options::fixtures::Status;

    let table = Table::<Post>::new().filters((
        TernaryFilter::new(Post::PUBLISHED)
            .true_label("Live")
            .false_label("Draft"),
        SelectFilter::new(Post::VIEWS)
            .options([(1, "Few"), (100, "Many")])
            .multiple(),
        SelectFilter::new(Post::BODY)
            .options([(Status::Draft, "Draft")])
            .empty_option(),
        SelectFilter::relationship(Post::user, User::NAME),
        DateFilter::new(Post::CREATED_AT).time(),
        TrashedFilter::new(),
        QueryFilter::new("mine"),
        QueryBuilder::new(),
    ));
    let schema = table.spec.filters_json_schema();
    let properties = schema.get("properties").and_then(Value::as_object).unwrap();
    assert_eq!(
        properties.keys().collect::<Vec<_>>(),
        ["published", "views", "body", "user", "created_at", "trashed", "mine"]
    );
    assert_eq!(properties["published"]["title"], json!("Published"));
    assert_eq!(
        properties["published"]["oneOf"][0],
        json!({ "const": true, "title": "Live" })
    );
    assert_takes(
        &schema,
        &[
            json!({}),
            json!({
                "published": false,
                "views": [1, 100],
                "body": "__empty",
                "user": 3,
                "created_at": "2026-01-01T09:00..",
                "trashed": true,
                "mine": true,
            }),
            json!({ "body": "draft", "created_at": "..2026-01-31" }),
        ],
        &[
            json!({ "views": [2] }),
            json!({ "views": 1 }),
            json!({ "body": "published" }),
            json!({ "created_at": "2026-01-01" }),
            json!({ "created_at": "yesterday..today" }),
            json!({ "mine": false }),
            json!({ "query_builder": [] }),
        ],
    );
    for value in [json!([1, 100]), json!("2026-01-01T09:00..")] {
        assert!(FilterValue::from_json(&value).is_some());
    }
    assert_eq!(
        table
            .spec
            .filters
            .iter()
            .find(|filter| filter.filter().name() == "views")
            .unwrap()
            .constraint(&FilterValue::from_json(&json!([1, 100])).unwrap()),
        Some(Constraint::In("views", vec![json!(1), json!(100)]))
    );
}

#[test]
fn a_json_column_searches_its_text_only_once_it_is_translatable() {
    let untranslated = Table::<Post>::new().columns((TextColumn::new(Post::HEADLINE).searchable(),));
    assert_eq!(
        untranslated.spec.list_problems("Posts"),
        [
            "Posts's `headline` column searches a JSON column, whose text only a translatable column reads: add \
             `translatable()` to it"
        ]
    );
    let translated =
        Table::<Post>::new().columns((TextColumn::new(Post::HEADLINE).translatable().searchable().sortable(),));
    assert!(translated.spec.list_problems("Posts").is_empty());
    assert!(translated.spec.is_translatable("headline") && !translated.spec.is_translatable("title"));
    assert_eq!(
        translated.to_schema().locales,
        None,
        "outside a panel's request, the table names no content locale"
    );
}
