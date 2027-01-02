use serde_json::json;

use super::form::{FormState, field_paths, find_field, number_value};
use super::*;
use crate::action::InputField;
use crate::form::OUTER;
use crate::schema::{Color, Status};
use crate::testing::{EntryName, FieldPath};

struct Post;

impl Post {
    const CANONICAL_URL: InputField<Self, String> = InputField::new("canonical_url");
    const CREATED_AT: InputField<Self, String> = InputField::new("created_at");
    const FEATURED: InputField<Self, bool> = InputField::new("featured");
    const FEE: InputField<Self, i64> = InputField::new("fee");
    const LEDE: InputField<Self, String> = InputField::new("lede");
    const NAME: InputField<Self, String> = InputField::new("name");
    const PUBLISHED: InputField<Self, bool> = InputField::new("published");
    const PUBLISHED_AT: InputField<Self, String> = InputField::new("published_at");
    const RANK: InputField<Self, i64> = InputField::new("rank");
    const REVIEWER_ID: InputField<Self, i64> = InputField::new("reviewer_id");
    const SLUG: InputField<Self, String> = InputField::new("slug");
    const TEAM: InputField<Self, String> = InputField::new("team");
    const TITLE: InputField<Self, String> = InputField::new("title");
    const TOPIC: InputField<Self, String> = InputField::new("topic");
    const USER_ID: InputField<Self, i64> = InputField::new("user_id");
    const VIEWS: InputField<Self, i64> = InputField::new("views");

    fn user(&self) -> Author {
        Author
    }
}

impl<R> crate::HasRelation<R> for Post {
    type Related = Author;
}

struct Author;

impl Author {
    const NAME: InputField<Self, String> = InputField::new("name");
}

struct Posts;

impl ModelResource for Posts {
    type Model = Post;
    type User = ();

    async fn check(_: &(), _: &Post, _: RecordAbility) -> laravel::Result<laravel::auth::Access> {
        unimplemented!()
    }

    async fn check_create(_: &()) -> laravel::Result<laravel::auth::Access> {
        unimplemented!()
    }

    fn page_url(_: crate::ResourcePage<'_, Post>) -> laravel::Result<String> {
        unimplemented!()
    }

    async fn delete(_: &(), _: &Post) -> laravel::Result<()> {
        unimplemented!()
    }
}

fn posts(page: AssertableHalogenPage) -> AssertableHalogenPage<Posts> {
    AssertableHalogenPage {
        page: page.page,
        status: page.status,
        is_partial: page.is_partial,
        resource: PhantomData,
    }
}

fn page(props: Value) -> AssertableHalogenPage {
    page_of("Halogen/Resources/Index", props)
}

fn resource(key: &str) -> Value {
    json!({
        "slug": "categories",
        "recordRouteKeyName": key,
        "form": { "components": [
            { "component": "TextInput", "name": "name" },
            { "component": "Section", "children": [{ "component": "TextInput", "name": "slug" }] },
        ] },
        "table": {
            "columns": [{ "component": "TextColumn", "name": "name" }],
            "filters": [{ "component": "TernaryFilter", "name": "verified" }],
        },
    })
}

#[test]
fn a_nested_resources_page_is_its_own_under_any_parent_record() {
    assert!(is_slug_of("meetups/12/agenda-items", "agenda-items", true));
    assert!(is_slug_of("meetups/a%2Fb/agenda-items", "agenda-items", true));
    assert!(!is_slug_of("agenda-items", "agenda-items", true));
    assert!(!is_slug_of("meetups/12/speakers", "agenda-items", true));
    assert!(is_slug_of("categories", "categories", false));
    assert!(!is_slug_of("meetups/12/categories", "categories", false));
}

#[test]
fn table_records_are_found_by_their_route_key() {
    page(json!({ "resource": resource("slug"), "records": { "data": [{ "id": 1, "slug": "news" }, { "id": 2, "slug": "tips" }] } }))
        .component("Halogen/Resources/Index")
        .assert_can_see_table_records(["news", "tips"])
        .assert_can_not_see_table_records([1, 2]);
}

#[test]
fn table_records_are_counted_by_the_total_or_else_on_the_page() {
    page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "total": 3 } }))
        .assert_count_table_records(3);
    page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "next_cursor": null } }))
        .assert_count_table_records(1);
}

#[test]
fn the_fields_of_a_related_records_layout_are_that_records() {
    let components = json!([
        { "component": "TextInput", "name": "title" },
        {
            "component": "Group",
            "relationship": { "name": "user", "key": "id", "label": "Author" },
            "children": [{ "component": "TextInput", "name": "name", "readOnly": true }],
        },
    ]);
    let mut paths = Vec::new();
    field_paths(&components, "", &mut paths);
    assert_eq!(paths, ["title", "user", "user.name"]);
    assert!(find_field(&components, "name").is_none());
    assert_eq!(find_field(&components, "user.name").unwrap()["readOnly"], true);
    let submitted = |record: Value| {
        let state = FormState::new(&components, Operation::Edit, record.as_object());
        Value::Object(state.submitted)
    };
    assert_eq!(
        submitted(json!({ "title": "Rust", "user": { "id": 4, "name": "Ann" } })),
        json!({ "title": "Rust", "user": { "id": 4, "name": "Ann" } })
    );
    assert_eq!(
        submitted(json!({ "title": "Rust", "user": null })),
        json!({ "title": "Rust", "user": { "name": "" } })
    );
}

#[test]
fn filters_and_fields_are_found_by_name() {
    let page = posts(page(json!({ "resource": resource("id") })));
    page.assert_form_field_exists(Post::NAME)
        .assert_form_field_exists(Post::SLUG)
        .assert_table_filter_exists("verified");
    assert_eq!(page.form_field(Post::SLUG)["component"], "TextInput");
}

#[test]
#[should_panic(expected = "expected the form to have the field `title`, but it has [\"name\", \"slug\"]")]
fn a_missing_field_names_the_fields_there_are() {
    posts(page(json!({ "resource": resource("id") }))).assert_form_field_exists(Post::TITLE);
}

#[test]
#[should_panic(expected = "expected the table to have the filter `published`, but it has [\"verified\"]")]
fn a_missing_filter_names_the_filters_there_are() {
    page(json!({ "resource": resource("id") })).assert_table_filter_exists("published");
}

#[test]
#[should_panic(expected = "expected the table to show the record `2`, but it shows [\"1\"]")]
fn a_missing_record_names_the_records_there_are() {
    page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }] } }))
        .assert_can_see_table_records([1, 2]);
}

fn cells() -> AssertableHalogenPage<Posts> {
    posts(page(json!({
        "resource": resource("id"),
        "records": { "data": [{ "id": 1, "$cells": { "name": { "label": "Ann" } } }, { "id": 2, "$cells": { "name": { "disabled": true } } }] },
    })))
}

#[test]
fn a_cell_is_read_by_its_record_and_column() {
    cells()
        .assert_cell_enabled(1, Post::NAME)
        .assert_cell_disabled(2, Post::NAME)
        .assert_cell_label(1, Post::NAME, "Ann");
}

#[test]
#[should_panic(expected = "expected the `name` cell of the record `2` to be editable, but it is read-only")]
fn a_disabled_cell_is_not_editable() {
    cells().assert_cell_enabled(2, Post::NAME);
}

#[test]
#[should_panic(expected = "expected the table to have the column `title`, but it has [\"name\"]")]
fn a_cell_of_no_column_is_not_editable() {
    cells().assert_cell_enabled(1, Post::TITLE);
}

#[test]
#[should_panic(expected = "expected the table to have 2 records, but it has 3")]
fn a_wrong_count_names_the_total() {
    page(json!({ "resource": resource("id"), "records": { "data": [], "total": 3 } })).assert_count_table_records(2);
}

#[test]
#[should_panic(expected = "expected the Halogen page `Halogen/Resources/Edit`")]
fn the_component_is_compared_without_a_page_file() {
    page(json!({})).component("Halogen/Resources/Edit");
}

fn page_of(component: &str, props: Value) -> AssertableHalogenPage {
    let body = json!({ "component": component, "props": props, "url": "/admin/posts", "version": "1" });
    AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::OK)
}

fn form(components: Value) -> Value {
    json!({ "slug": "posts", "recordRouteKeyName": "id", "form": { "components": components } })
}

fn post_form() -> Value {
    form(json!([
        { "component": "TextInput", "name": "title" },
        { "component": "Select", "name": "user_id", "hiddenOn": ["edit"] },
        { "component": "Section", "hiddenOn": ["create"], "children": [
            { "component": "TextInput", "name": "canonical_url", "disabled": true },
            { "component": "TextEntry", "name": "created_at" },
        ] },
        { "component": "Toggle", "name": "published", "default": false, "disabledOn": ["edit"] },
        { "component": "DateTimePicker", "name": "published_at", "visibleWhen": { "op": "isTrue", "field": "published" } },
        { "component": "Radio", "name": "audience", "default": "everyone" },
        { "component": "TextInput", "name": "team", "disabledWhen": { "op": "eq", "field": "audience", "value": "everyone" } },
        { "component": "Select", "name": "reviewer_id", "readOnly": true },
    ]))
}

#[test]
fn fields_are_hidden_by_operation_and_by_expressions_over_the_defaults() {
    let create = posts(page_of("Halogen/Resources/Create", json!({ "resource": post_form() })));
    create
        .assert_form_field_hidden(Post::CANONICAL_URL)
        .assert_form_field_hidden(Post::CREATED_AT)
        .assert_form_field_hidden(Post::PUBLISHED_AT)
        .assert_form_field_disabled(Post::TEAM)
        .assert_form_field_disabled(Post::CANONICAL_URL)
        .assert_form_field_read_only(Post::REVIEWER_ID)
        .assert_form_field_does_not_exist(Post::FEATURED)
        .assert_form_field_visible(Post::TITLE)
        .assert_form_field_visible(Post::USER_ID)
        .assert_form_field_visible(Post::TEAM)
        .assert_form_field_enabled(Post::PUBLISHED)
        .assert_form_field_enabled(Post::REVIEWER_ID);
}

#[test]
fn an_edit_page_starts_from_the_record() {
    let record = json!({ "id": 1, "published": true, "audience": "team", "canonical_url": "https://a.test" });
    let edit = posts(page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": post_form(), "record": record }),
    ));
    edit.assert_form_field_hidden(Post::USER_ID)
        .assert_form_field_disabled(Post::PUBLISHED)
        .assert_form_field_disabled(Post::CANONICAL_URL)
        .assert_form_field_visible(Post::CREATED_AT)
        .assert_form_field_visible(Post::CANONICAL_URL)
        .assert_form_field_enabled(Post::TEAM)
        // A disabled switch submits nothing, so the picker it shows is hidden.
        .assert_form_field_hidden(Post::PUBLISHED_AT);
}

#[test]
fn a_related_record_is_disabled_by_its_layout() {
    let form = form(json!([
        { "component": "Toggle", "name": "published", "default": false },
        {
            "component": "Group",
            "relationship": { "name": "user", "key": "id", "label": "Author", "disabledWhen": { "op": "isTrue", "field": "published" } },
            "children": [{ "component": "TextInput", "name": "name" }],
        },
    ]));
    let author = || FieldPath::related(Post::user, Author::NAME);
    posts(page_of("Halogen/Resources/Create", json!({ "resource": form }))).assert_form_field_enabled(author());
    let record = json!({ "id": 1, "published": true, "user": { "id": 4, "name": "Ann" } });
    posts(page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": form, "record": record }),
    ))
    .assert_form_field_disabled(author());
}

#[test]
fn values_start_as_the_browsers_form_store_gives_them() {
    let form = form(json!([
        { "component": "TextInput", "name": "title" },
        { "component": "TextInput", "name": "subtitle", "nullable": true },
        { "component": "TextInput", "name": "views", "type": "number" },
        { "component": "TagsInput", "name": "tags" },
        { "component": "TextInput", "name": "slug", "hiddenWhen": { "op": "eq", "field": "title", "value": "" } },
        { "component": "TextInput", "name": "lede", "hiddenWhen": { "op": "eq", "field": "subtitle", "value": "" } },
        { "component": "TextInput", "name": "rank", "visibleWhen": { "op": "eq", "field": "views", "value": 3 } },
        { "component": "TextInput", "name": "topic", "hiddenWhen": { "op": "filled", "field": "tags" } },
    ]));
    posts(page_of("Halogen/Resources/Create", json!({ "resource": form })))
        .assert_form_field_hidden(Post::SLUG)
        .assert_form_field_visible(Post::LEDE)
        .assert_form_field_hidden(Post::RANK)
        .assert_form_field_visible(Post::TOPIC);
    let record = json!({ "id": 1, "title": "Hi", "subtitle": "", "views": "3", "tags": null });
    posts(page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": form, "record": record }),
    ))
    .assert_form_field_visible(Post::SLUG)
    .assert_form_field_visible(Post::LEDE)
    .assert_form_field_visible(Post::RANK);
}

fn meetup_form() -> Value {
    json!([
        { "component": "TextInput", "name": "title" },
        { "component": "Section", "children": [{
            "component": "Repeater",
            "name": "speakers",
            "minItems": 1,
            "children": [
                { "component": "TextInput", "name": "name" },
                { "component": "Grid", "children": [
                    { "component": "Toggle", "name": "remote", "default": true },
                    { "component": "TextInput", "name": "fee", "type": "number" },
                ] },
                { "component": "TextInput", "name": "link", "visibleWhen": { "op": "isTrue", "field": "remote" } },
                { "component": "TextInput", "name": "room", "disabledWhen": { "op": "isTrue", "field": "remote" } },
            ],
        }] },
        { "component": "Builder", "name": "sections", "blocks": [
            { "name": "sponsor", "children": [
                { "component": "TextInput", "name": "title", "maxLength": 80 },
                { "component": "FileUpload", "name": "logo" },
            ] },
            { "name": "story", "children": [{ "component": "Select", "name": "post_id", "hiddenOn": ["create"] }] },
        ] },
    ])
}

#[test]
fn a_field_of_a_lists_items_is_found_by_its_path_alone() {
    let components = meetup_form();
    assert_eq!(find_field(&components, "speakers.fee").unwrap()["type"], "number");
    assert_eq!(
        find_field(&components, "sections.sponsor.title").unwrap()["maxLength"],
        80
    );
    assert!(find_field(&components, "title").unwrap().get("maxLength").is_none());
    for missing in [
        "fee",
        "logo",
        "speakers.logo",
        "sections.title",
        "sections.story.title",
        "title.name",
    ] {
        assert!(find_field(&components, missing).is_none(), "{missing}");
    }
    let mut paths = Vec::new();
    field_paths(&components, "", &mut paths);
    assert_eq!(
        paths,
        [
            "title",
            "speakers",
            "speakers.name",
            "speakers.remote",
            "speakers.fee",
            "speakers.link",
            "speakers.room",
            "sections",
            "sections.sponsor.title",
            "sections.sponsor.logo",
            "sections.story.post_id",
        ]
    );
}

#[test]
fn a_lists_items_start_and_submit_as_their_own_fields_do() {
    let components = meetup_form();
    let create = FormState::new(&components, Operation::Create, None);
    assert_eq!(
        Value::Object(create.submitted),
        json!({
            "title": "",
            "speakers": [{ "name": "", "remote": true, "fee": null, "link": "", "room": "" }],
            "sections": [],
        })
    );
    let record = json!({
        "title": "Rust night",
        "speakers": [{ "id": 4, "name": "Ann", "remote": false, "fee": "50" }, "broken"],
        "sections": [{ "type": "sponsor", "data": { "title": null } }, { "type": "gone", "data": { "title": null } }],
    });
    let edit = FormState::new(&components, Operation::Edit, record.as_object());
    assert_eq!(
        Value::Object(edit.submitted),
        json!({
            "title": "Rust night",
            "speakers": [{ "id": 4, "name": "Ann", "remote": false, "fee": 50, "link": "", "room": "" }, "broken"],
            "sections": [
                { "type": "sponsor", "data": { "title": "", "logo": null } },
                { "type": "gone", "data": { "title": null } },
            ],
        })
    );
}

#[test]
fn a_field_of_a_lists_items_is_hidden_and_disabled_over_its_items_values() {
    let components = meetup_form();
    let create = FormState::new(&components, Operation::Create, None);
    assert!(!create.is_hidden("speakers.link"));
    assert!(create.is_disabled("speakers.room"));
    assert!(create.is_hidden("sections.story.post_id"));
    let edit = |remote: &[bool]| -> (bool, bool) {
        let speakers: Vec<Value> = remote.iter().map(|remote| json!({ "remote": remote })).collect();
        let record = json!({ "speakers": speakers });
        let form = FormState::new(&components, Operation::Edit, record.as_object());
        (form.is_hidden("speakers.link"), form.is_disabled("speakers.room"))
    };
    assert_eq!(edit(&[false]), (true, false));
    assert_eq!(edit(&[true]), (false, true));
    assert_eq!(edit(&[false, true]), (false, false));
    assert_eq!(edit(&[]), (false, true));
    let sections = FormState::new(&components, Operation::Edit, None);
    assert!(!sections.is_hidden("sections.story.post_id"));
}

#[test]
fn a_field_of_a_lists_items_reads_the_forms_around_it() {
    let components = json!([
        { "component": "Toggle", "name": "online" },
        { "component": "Repeater", "name": "rooms", "children": [
            { "component": "TextInput", "name": "floor", "hiddenWhen": { "op": "isTrue", "field": "../online" } },
            { "component": "Repeater", "name": "seats", "children": [
                { "component": "TextInput", "name": "row", "disabledWhen": { "op": "isTrue", "field": "../../online" } },
            ] },
        ] },
    ]);
    for online in [true, false] {
        let record = json!({ "online": online, "rooms": [{ "seats": [{}] }] });
        let form = FormState::new(&components, Operation::Edit, record.as_object());
        assert_eq!(form.is_hidden("rooms.floor"), online);
        assert_eq!(form.is_disabled("rooms.seats.row"), online);
    }
}

#[test]
fn a_list_that_the_page_hides_or_disables_does_so_to_its_items_fields() {
    let item = json!([{ "component": "TextInput", "name": "name" }]);
    let components = json!([
        { "component": "Repeater", "name": "speakers", "hiddenOn": ["create"], "children": item },
        { "component": "Repeater", "name": "hosts", "disabled": true, "children": item },
    ]);
    let create = FormState::new(&components, Operation::Create, None);
    assert!(create.is_hidden("speakers.name"));
    assert!(!create.is_hidden("hosts.name"));
    assert!(create.is_disabled("hosts.name"));
    assert!(create.submitted.is_empty());
}

#[test]
fn an_editor_and_a_slider_start_as_the_browsers_form_store_gives_them() {
    let components = json!([
        { "component": "MarkdownEditor", "name": "body" },
        { "component": "RichEditor", "name": "story", "json": true },
        { "component": "CodeEditor", "name": "snippet", "nullable": true },
        { "component": "Slider", "name": "discount", "minValue": 5, "maxValue": 30 },
        { "component": "Slider", "name": "ages", "minValue": 0, "maxValue": 99, "range": true },
        { "component": "TreeSelect", "name": "category_id", "default": "" },
    ]);
    let create = FormState::new(&components, Operation::Create, None);
    assert_eq!(
        Value::Object(create.submitted),
        json!({ "body": "", "story": null, "snippet": null, "discount": 5, "ages": [0, 99], "category_id": null })
    );
    let record = json!({ "discount": "12.5", "ages": ["18", 65] });
    let edit = FormState::new(&components, Operation::Edit, record.as_object());
    assert_eq!(edit.submitted["discount"], 12.5);
    assert_eq!(edit.submitted["ages"], json!([18, 65]));
}

#[test]
fn a_translatable_field_starts_with_its_map_of_locales() {
    let components = json!([{ "component": "TextInput", "name": "summary", "translatable": true, "nullable": true }]);
    let create = FormState::new(&components, Operation::Create, None);
    assert_eq!(create.submitted["summary"], json!({}));
    let record = json!({ "summary": { "en": "Soft linen" } });
    let edit = FormState::new(&components, Operation::Edit, record.as_object());
    assert_eq!(edit.submitted["summary"], json!({ "en": "Soft linen" }));
}

#[test]
fn a_number_inputs_text_reads_as_the_browser_reads_it() {
    assert_eq!(number_value(" 42 "), json!(42));
    assert_eq!(number_value("1.5"), json!(1.5));
    assert_eq!(number_value(""), Value::Null);
    assert_eq!(number_value("abc"), json!("abc"));
    assert_eq!(number_value("9007199254740993"), json!("9007199254740993"));
}

#[test]
#[should_panic(expected = "expected the form to hide the field `title` on the create page, but it shows it")]
fn a_shown_field_is_not_hidden() {
    posts(page_of("Halogen/Resources/Create", json!({ "resource": post_form() })))
        .assert_form_field_hidden(Post::TITLE);
}

#[test]
#[should_panic(expected = "expected the form to have the field `featured`")]
fn a_hidden_field_must_be_in_the_form() {
    posts(page_of("Halogen/Resources/Create", json!({ "resource": post_form() })))
        .assert_form_field_hidden(Post::FEATURED);
}

#[test]
fn expressions_settle_as_the_shared_cases_do() {
    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        fields: Vec<Value>,
        values: Map<String, Value>,
        excluded: Option<Vec<String>>,
        unsettled: Option<Vec<String>>,
    }
    #[derive(serde::Deserialize)]
    struct Fixture {
        cases: Vec<Case>,
    }
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../../../conformance/vectors/field-state-cases.json"
    ))
    .unwrap();
    for case in fixture.cases {
        let components = Value::Array(case.fields);
        let around = case.values.iter().filter(|(name, _)| name.starts_with(OUTER));
        let around = around.map(|(name, value)| (name.clone(), value.clone())).collect();
        let form = FormState::of_item(&components, Operation::Create, Some(&case.values), around);
        let names = |filter: &dyn Fn(&str) -> bool| -> Vec<String> {
            form.fields
                .iter()
                .filter_map(|field| field["name"].as_str())
                .filter(|name| filter(name))
                .map(str::to_owned)
                .collect()
        };
        match case.unsettled {
            Some(unsettled) => assert_eq!(names(&|name| form.unsettled.contains(name)), unsettled, "{}", case.name),
            None => {
                assert!(form.unsettled.is_empty(), "{}", case.name);
                let excluded = names(&|name| form.is_hidden(name) || form.is_disabled(name));
                assert_eq!(Some(excluded), case.excluded, "{}", case.name);
            }
        }
    }
}

#[test]
fn no_form_errors_are_read_from_the_errors_prop() {
    page(json!({ "errors": {} })).assert_has_no_form_errors();
}

#[test]
#[should_panic(expected = "expected the form to have no errors, but it has errors on [\"title\"]")]
fn an_error_fails_the_assertion_of_none() {
    page(json!({ "errors": { "title": "Required." } })).assert_has_no_form_errors();
}

#[test]
fn record_abilities_come_from_the_list() {
    page(json!({ "can": { "1": ["view", "update"], "2": [] } }))
        .assert_record_allowed(RecordAbility::Update, 1)
        .assert_record_forbidden(RecordAbility::Delete, 1)
        .assert_record_forbidden(RecordAbility::View, 2);
}

#[test]
#[should_panic(
    expected = "expected the user to be forbidden to update the record `1`, but they may [\"view\", \"update\"]"
)]
fn an_allowed_ability_is_not_forbidden() {
    page(json!({ "can": { "1": ["view", "update"] } })).assert_record_forbidden(RecordAbility::Update, 1);
}

struct Publish;

impl ActionName for Publish {
    const NAME: &'static str = "publish";
}

struct Archive;

impl ActionName for Archive {
    const NAME: &'static str = "archive";
}

#[test]
fn record_actions_are_found_on_the_list_and_on_the_record_page() {
    page(json!({ "recordActions": { "1": { "publish": { "disabled": true } }, "2": {} } }))
        .assert_record_action_visible::<Publish>(1)
        .assert_record_action_hidden::<Archive>(1)
        .assert_record_action_hidden::<Publish>(2);
    page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": form(json!([])), "record": { "id": 1 }, "actionStates": { "archive": {} } }),
    )
    .assert_record_action_visible::<Archive>(1)
    .assert_record_action_hidden::<Publish>(1);
}

#[test]
#[should_panic(expected = "expected the page of the record `2`, but it's of `1`")]
fn a_record_page_shows_the_actions_of_its_record_only() {
    page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": form(json!([])), "record": { "id": 1 }, "actionStates": {} }),
    )
    .assert_record_action_hidden::<Publish>(2);
}

#[test]
#[should_panic(expected = "expected the record `1` to show the action `archive`, but it shows [\"publish\"]")]
fn a_hidden_action_names_the_shown_ones() {
    page(json!({ "recordActions": { "1": { "publish": {} } } })).assert_record_action_visible::<Archive>(1);
}

#[test]
fn a_failure_tells_the_status_message_component_and_url_first_without_the_shared_props() {
    let body = json!({
        "component": "Halogen/Error",
        "props": {
            "error": { "status": 403, "message": "Only editors change the settings." },
            "panel": { "path": "/admin" },
            "head": ["<title>Forbidden</title>"],
            "auth": { "user": null },
        },
        "url": "/admin/settings",
        "version": "1",
    });
    let page = AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::FORBIDDEN);
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        page.component("Halogen/Pages/Show");
    }))
    .expect_err("the component differs");
    let message = failure.downcast_ref::<String>().expect("a formatted message");
    let mut lines = message.lines();
    assert_eq!(lines.next(), Some("403 Forbidden: Only editors change the settings."));
    assert_eq!(lines.next(), Some("`Halogen/Error` at /admin/settings"));
    assert_eq!(
        lines.nth(1),
        Some("expected the Halogen page `Halogen/Pages/Show`, but it's `Halogen/Error`")
    );
    assert!(message.contains("\"auth\""), "{message}");
    for shared in ["/admin\"", "<title>"] {
        assert!(!message.contains(shared), "{message}");
    }
}

fn read(component: &str, props: Value) -> AssertableHalogenPage {
    let body = json!({ "component": component, "props": props, "url": "/admin", "version": "1" });
    let page = AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::OK);
    page.assert_props();
    page
}

#[test]
fn a_page_reads_as_its_props_type_beside_the_frameworks_props() {
    read(
        "Halogen/Auth/Login",
        json!({ "url": "/admin/login", "auth": { "user": null }, "errors": {}, "head": ["<title>Log in</title>"] }),
    );
    read(
        "Halogen/Resources/Index",
        json!({ "widget:posts-overview": { "total": 3 } }),
    );
    read("Reports/Show", json!({ "anything": true }));
}

#[test]
#[should_panic(
    expected = "expected the page's props as `AuthLoginProps` names them, but unknown field `requestPasswordResetUri`"
)]
fn a_renamed_prop_fails_the_page() {
    read(
        "Halogen/Auth/Login",
        json!({ "requestPasswordResetUri": "/admin/forgot-password" }),
    );
}

#[test]
#[should_panic(
    expected = "expected the page's props as `ResourcesIndexProps` names them, but unknown field `relationManager:posts`"
)]
fn a_prop_that_the_page_has_not_fails_it() {
    read("Halogen/Resources/Index", json!({ "relationManager:posts": {} }));
}

#[test]
#[should_panic(expected = "expected the page's props as `ResourcesEditProps` names them, but invalid type")]
fn a_prop_of_another_type_fails_the_page() {
    read("Halogen/Resources/Edit", json!({ "canView": "yes" }));
}

#[test]
fn a_toast_is_asserted_by_its_status_and_title_among_the_others_or_its_absence() {
    let body = |flash: Value| json!({ "component": "Halogen/Resources/Index", "props": {}, "url": "/admin/posts", "version": "1", "flash": flash });
    let page =
        |flash| AssertableHalogenPage::unchecked(AssertablePage::from_body(&body(flash).to_string()), StatusCode::OK);
    page(json!({ "toasts": [{ "title": "Sent.", "status": "info" }, { "title": "Saved", "status": "success" }] }))
        .assert_notified(Status::Info, "Sent.")
        .assert_notified(Status::Success, "Saved");
    page(json!({ "toasts": [{ "title": "Gone.", "status": "danger" }] })).assert_action_halted();
    page(json!({})).assert_not_notified();
}

#[test]
#[should_panic(expected = "expected the action to halt with a danger toast, but the page shows")]
fn a_success_is_not_a_halt() {
    let body = json!({
        "component": "Halogen/Resources/Index", "props": {}, "url": "/admin/posts", "version": "1",
        "flash": { "toasts": [{ "title": "Saved", "status": "success" }] },
    });
    AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::OK)
        .assert_action_halted();
}

#[test]
fn a_record_action_is_disabled_with_its_tooltip() {
    page(json!({ "recordActions": { "1": { "publish": { "disabled": true, "tooltip": "Not yours." }, "archive": {} } } }))
        .assert_record_action_disabled::<Publish>(1, Some("Not yours."))
        .assert_record_action_enabled::<Archive>(1);
}

#[test]
#[should_panic(
    expected = "expected the action `publish` of the record `1` to have the tooltip None, but it has Some(\"Not yours.\")"
)]
fn a_disabled_actions_tooltip_is_compared() {
    page(json!({ "recordActions": { "1": { "publish": { "disabled": true, "tooltip": "Not yours." } } } }))
        .assert_record_action_disabled::<Publish>(1, None);
}

#[test]
fn actions_are_found_in_groups_with_their_label_and_color() {
    let toolbar = json!([{ "group": [{ "name": "publish", "label": "Publish", "color": "success" }] }]);
    page(json!({
        "resource": { "table": { "toolbarActions": toolbar } },
        "bulkActions": { "1": ["publish"], "2": [] },
    }))
    .assert_bulk_action_visible::<Publish>()
    .assert_bulk_action_hidden::<Archive>()
    .assert_action_has_label::<Publish>("Publish")
    .assert_action_has_color::<Publish>(Color::Success);
    page(json!({ "resource": { "table": { "toolbarActions": toolbar } }, "bulkActions": {} }))
        .assert_bulk_action_hidden::<Publish>();
}

#[test]
fn header_and_page_actions_are_those_that_the_page_sends() {
    page_of(
        "Halogen/Resources/Edit",
        json!({ "headerActions": [{ "name": "publish" }], "actionStates": { "publish": {} } }),
    )
    .assert_header_action_visible::<Publish>()
    .assert_header_action_hidden::<Archive>();
    page_of(
        "Halogen/Pages/Show",
        json!({ "page": { "headerActions": [{ "name": "archive" }] } }),
    )
    .assert_page_action_visible::<Archive>()
    .assert_page_action_hidden::<Publish>();
}

#[test]
fn entries_are_found_in_the_view_pages_infolist_with_their_states() {
    let infolist = json!({ "components": [
        { "component": "TextEntry", "name": "title" },
        { "component": "TextEntry", "name": "created_at", "hiddenOn": ["view"] },
        { "component": "Section", "lazy": "activity", "children": [{ "component": "TextEntry", "name": "word_count" }] },
    ] });
    let view = posts(page_of(
        "Halogen/Resources/View",
        json!({
            "resource": { "infolist": infolist, "form": { "components": [] } },
            "record": { "title": "Hello" },
        }),
    ));
    view.assert_infolist_entry_exists(EntryName::computed("word_count"))
        .assert_infolist_entry_hidden(Post::CREATED_AT)
        .assert_infolist_entry_hidden(Post::FEE)
        .assert_infolist_entry_state(Post::TITLE, "Hello");
}

#[test]
#[should_panic(
    expected = "expected the page to hide the entry `title`, but it shows it among [\"title\", \"word_count\"]"
)]
fn a_shown_entry_names_the_entries_that_show() {
    let infolist = json!({ "components": [
        { "component": "TextEntry", "name": "title" },
        { "component": "TextEntry", "name": "created_at", "hiddenOn": ["view"] },
        { "component": "Section", "heading": "Words", "children": [{ "component": "TextEntry", "name": "word_count" }] },
    ] });
    posts(page_of(
        "Halogen/Resources/View",
        json!({ "resource": { "infolist": infolist }, "record": { "title": "Hello" } }),
    ))
    .assert_infolist_entry_hidden(Post::TITLE);
}

#[test]
#[should_panic(
    expected = "whose lazy section loads once it shows: assert on `lazyEntries.activity.values.word_count` of `reload_only(&[\"lazyEntries.activity\"])`"
)]
fn a_lazy_entrys_state_waits_for_its_section() {
    let infolist = json!({ "components": [
        { "component": "Section", "lazy": "activity", "children": [{ "component": "TextEntry", "name": "word_count" }] },
    ] });
    posts(page_of(
        "Halogen/Resources/View",
        json!({ "resource": { "infolist": infolist }, "record": {} }),
    ))
    .assert_infolist_entry_state(EntryName::computed("word_count"), 3);
}

#[test]
#[should_panic(expected = "expected the page to have the entry `views`, but it has [\"title\"]")]
fn a_missing_entry_names_the_entries_there_are() {
    let form = json!({ "components": [
        { "component": "TextInput", "name": "slug" },
        { "component": "TextEntry", "name": "title" },
    ] });
    posts(page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": { "form": form } }),
    ))
    .assert_infolist_entry_exists(Post::VIEWS);
}

#[test]
fn a_relationships_entry_is_named_after_its_relation_and_its_column() {
    let infolist = json!({ "components": [{ "component": "TextEntry", "name": "user__name" }] });
    posts(page_of(
        "Halogen/Resources/View",
        json!({ "resource": { "infolist": infolist }, "record": { "user__name": "Ann" } }),
    ))
    .assert_infolist_entry_exists(EntryName::relationship(Post::user, Author::NAME))
    .assert_infolist_entry_state(EntryName::relationship(Post::user, Author::NAME), "Ann");
}

#[test]
fn the_submitted_values_are_what_the_edit_form_sends_with_the_records_version() {
    let record = json!({
        "id": 1,
        "title": "Hi",
        "published": true,
        "audience": "team",
        "canonical_url": "https://a.test",
        "version": "1.2",
        "$version": "\"WzEsN10\"",
    });
    let edit = posts(page_of(
        "Halogen/Resources/Edit",
        json!({ "resource": post_form(), "record": record }),
    ));
    // The disabled switch, the picker that it hides, the read-only reviewer and the entry send nothing.
    let mut submitted = edit.submitted();
    assert_eq!(submitted.take_version().as_deref(), Some("\"WzEsN10\""));
    assert_eq!(
        Value::Object(submitted.into_values()),
        json!({ "title": "Hi", "audience": "team", "team": "" })
    );
}

fn visit(component: &str, props: Value, is_partial: bool) -> AssertableHalogenPage {
    let body = json!({ "component": component, "props": props, "url": "/admin", "version": "1" });
    AssertableHalogenPage::new(AssertablePage::from_body(&body.to_string()), StatusCode::OK, is_partial)
}

#[test]
#[should_panic(
    expected = "the props of the page `Halogen/Dashboard` (a full visit: read a partial reload's response with"
)]
fn a_full_visit_without_the_shared_props_fails_the_contract() {
    visit("Halogen/Dashboard", json!({}), false);
}

#[test]
fn a_partial_reload_carries_the_props_it_asked_for() {
    visit("Halogen/Dashboard", json!({ "filterErrors": {} }), true);
}

fn visit_sharing(shared: &[&str], props: Value) -> AssertableHalogenPage {
    let body = json!({
        "component": "Halogen/Dashboard", "props": props, "url": "/admin", "version": "1", "sharedProps": shared,
    });
    AssertableHalogenPage::new(AssertablePage::from_body(&body.to_string()), StatusCode::OK, true)
}

#[test]
fn a_prop_that_the_host_shares_passes_and_is_named() {
    let page = visit_sharing(
        &["errors", "auth", "organization"],
        json!({ "auth": { "user": null }, "organization": { "name": "Acme" }, "filterErrors": {} }),
    );
    page.has("organization.name");
    assert_eq!(page.host_props(), ["organization"]);
}

#[test]
#[should_panic(expected = "'filterErors' was unexpected")]
fn a_misspelled_prop_of_the_page_fails_beside_a_shared_one() {
    visit_sharing(&["organization"], json!({ "organization": {}, "filterErors": {} }));
}

#[test]
#[should_panic(expected = "at `/auth`")]
fn a_shared_prop_with_a_name_of_the_contracts_is_checked_as_halogens() {
    visit_sharing(&["auth"], json!({ "auth": { "user": null, "can": {} } }));
}
