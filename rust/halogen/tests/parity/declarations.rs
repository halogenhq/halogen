//! Rust's half of builder parity: each declaration of `conformance/parity/cases.json`, built with the real builders
//! (D31). A declaration builds the cases of its corpus file, every built-in component, layout, column, filter and action
//! in each of its states, with the props of the page that renders it and what the page must show.

use crate::support;

use std::collections::BTreeMap;
use std::time::Duration;

use halogen::action::{
    ActionGroup, Actions, BulkActionGroup, BulkActions, ClientAction, DeleteAction, DeleteBulkAction, DetachAction,
    DissociateAction, EditAction, ForceDeleteAction, ForceDeleteBulkAction, FormAction, RestoreAction,
    RestoreBulkAction, SaveSectionAction, UrlAction, ViewAction,
};
use halogen::entries::{
    CodeEntry, ColorEntry, EntryRelation, IconEntry, ImageEntry, Infolist, InfolistActions, KeyValueEntry,
    RepeatableEntry, TableColumn, TextEntry,
};
use halogen::form::FormState;
use halogen::form::{
    AiAccess, Builder, Callout, Checkbox, CheckboxList, CodeEditor, ColorPicker, DatePicker, DateRangePicker,
    DateTimePicker, Derive, EmptyState, FileUpload, Flex, Form, FusedGroup, Grid, Group, Hidden, KeyValue, Language,
    MarkdownEditor, MarkdownEditorTool, OneTimeCodeInput, Operation, Radio, Repeater, RichEditor, RichEditorNode,
    RichEditorTool, Section, Select, Slider, Slot, Step, Tab, Tabs, TagsInput, Text, TextInput, Textarea, TimePicker,
    Toggle, ToggleButtons, ToolbarButtonGroup, ToolbarItem, Wizard, field, prime,
};
use halogen::form::{
    AspectRatio, Autocapitalize, ColorFormat, GridDirection, ImageDimensions, Money, PanelLayout, Pattern, SplitKey,
};
use halogen::import::{ImportAction, ImportColumn};
use halogen::macro_support::Labels;
use halogen::relation_manager::{AssociateAction, AttachAction, CreateAction, HeaderActions};
use halogen::rich_content::{CustomBlock, Mentions};
use halogen::schema::{
    self, ActionSize, Alignment, ContainerSize, DropdownPlacement, FiltersLayout, IconPosition, Responsive,
    SelectPosition,
};
use halogen::table::{
    Average, CheckboxColumn, ColorColumn, ColumnGroup, ColumnManagerLayout, DateFilter, DateStyle, FiltersGrid,
    FiltersSection, FontFamily, FontWeight, IconColumn, IconSize, ImageColumn, Panel, QueryBuilder, QueryFilter, Range,
    RecordActionsPosition, RecordClick, RelationKey, RelationValue, SelectColumn, SelectConstraint, SelectFilter,
    Split, Stack, Sum, Table, TableDensity, TernaryFilter, TextColumn, TextConstraint, TextInputColumn, TextSize,
    ToggleColumn, TrashedFilter,
};
use halogen::testing::dashboard_schema;
use halogen::widgets::{
    ChartWidget, Curve, Dataset, EmptyState as WidgetEmptyState, Interval, Stat, TrendValue, Widgets,
};
use halogen::{
    ActionDefinition, ActionResult, Badge, BulkAction, Color, Dashboard, HasLabel, HasOptions, HasRelation, Icon,
    ModelResource, PanelPage, RecordAbility, ResourcePage, RowPatch, SoftDeletes, Status, Width,
};
use laravel::auth::{Access, Authenticatable};
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::pagination::Paginator;
use laravel::time::{Timestamp, Weekday, civil};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Credit {
    pub name: String,
    pub role: String,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Quote {
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Figure {
    pub caption: String,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReadingTime {
    pub min: Option<i32>,
    pub max: Option<i32>,
}

#[derive(halogen::Blocks, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ContentBlock {
    Quote(Quote),
    #[label("Figure caption")]
    Figure(Figure),
}

support::model!(Post {
    id: i64,
    title: String,
    slug: String,
    excerpt: Option<String>,
    content: Option<String>,
    status: String,
    published: bool,
    featured: bool,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
    embargo_on: Option<civil::Date>,
    reading_time: Option<i32>,
    position: i32,
    fee: Option<f64>,
    accent_color: Option<String>,
    tags: Json<Vec<String>>,
    keywords: Option<String>,
    sources: Json<BTreeMap<String, String>>,
    cover: Option<String>,
    gallery: Json<Vec<String>>,
    author_id: i64,
    category: Option<String>,
    channels: Json<Vec<String>>,
    credits: Json<Vec<Credit>>,
    blocks: Json<Vec<ContentBlock>>,
    newsletter_at: Option<civil::Time>,
    sponsored: bool,
    launch_party_at: Option<civil::DateTime>,
    fee_range: Option<Json<[f64; 2]>>,
    schema_markup: Option<Value>,
});

support::model!(Staff {
    id: i64,
    name: String,
    email: String,
    phone: Option<String>,
    website: Option<String>,
    password: PasswordHash,
    avatar: Option<String>,
});

support::model!(Comment { id: i64, body: String });

/// A card of a meetup, which a post's content holds.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct MeetupCard {
    pub meetup_id: i64,
}

impl CustomBlock for MeetupCard {
    const ID: &'static str = "meetup-card";
    const LABEL: &'static str = "Meetup card";

    fn icon() -> Option<Icon> {
        Some(Icon::CalendarDays)
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        Ok(form)
    }

    async fn render(&self) -> laravel::Result<laravel::view::Html> {
        Ok(laravel::view::Html::default())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum SubscriberTag {
    FirstName,
}

support::model!(Meetup {
    id: i64,
    title: String,
    starts_at: Timestamp,
    ends_at: Timestamp
});

support::model!(Talk {
    id: i64,
    title: String,
    speaker: String,
    minutes: i32
});

impl<R> HasRelation<R> for Post {
    type Related = Staff;
}

impl<R> HasRelation<R> for Meetup {
    type Related = Talk;
}

// A repeatable entry serializes the records it repeats.
impl Serialize for Talk {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_unit()
    }
}

/// The panel's user, whom the built-in actions check.
#[derive(Clone, Serialize)]
struct Editor;

impl Authenticatable for Editor {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        1
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

fn author(_: &Post) {}

fn agenda(_: &Meetup) {}

/// The JSON of a post's author and a meetup's talks, which a View page of the corpus never loads.
fn no_author(_: &Post) -> Value {
    Value::Null
}

fn no_talks(_: &Meetup) -> &[Talk] {
    &[]
}

/// The posts' resource, which the actions are typed by.
struct Posts;

impl ModelResource for Posts {
    type Model = Post;
    type User = Editor;

    async fn check(_: &Editor, _: &Post, _: RecordAbility) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn check_create(_: &Editor) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn page_url(page: ResourcePage<'_, Post>) -> laravel::Result<String> {
        Ok(match page {
            ResourcePage::Index | ResourcePage::Create => "/admin/posts".into(),
            ResourcePage::Edit(_) | ResourcePage::View(_) => "/admin/posts/1".into(),
        })
    }

    async fn delete(_: &Editor, _: &Post) -> laravel::Result<()> {
        Ok(())
    }
}

/// The posts' resource that soft-deletes them, which the trash's actions are typed by.
struct TrashedPosts;

impl ModelResource for TrashedPosts {
    type Model = Post;
    type User = Editor;

    const SOFT_DELETES: bool = true;

    async fn check(_: &Editor, _: &Post, _: RecordAbility) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn check_create(_: &Editor) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn page_url(page: ResourcePage<'_, Post>) -> laravel::Result<String> {
        Ok(match page {
            ResourcePage::Index | ResourcePage::Create => "/admin/posts".into(),
            ResourcePage::Edit(_) | ResourcePage::View(_) => "/admin/posts/1".into(),
        })
    }

    async fn delete(_: &Editor, _: &Post) -> laravel::Result<()> {
        Ok(())
    }
}

impl SoftDeletes for TrashedPosts {
    async fn restore(_: &Editor, _: &Post) -> laravel::Result<()> {
        Ok(())
    }

    async fn force_delete(_: &Editor, _: &Post) -> laravel::Result<()> {
        Ok(())
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct PublishInput {
    pub published_at: Option<Timestamp>,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HandOverInput {
    pub reason: String,
}

macro_rules! action {
    ($name:ident, $input:ty, |$definition:ident| $build:expr) => {
        #[derive(halogen::Action)]
        struct $name;

        impl halogen::Action<Posts> for $name {
            type Input = $input;

            fn definition($definition: ActionDefinition<Post, $input>) -> ActionDefinition<Post, $input> {
                $build
            }

            async fn authorize(_: &Editor, _: &Post) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_: &mut Post, _: &Editor, _: $input) -> laravel::Result<ActionResult> {
                Ok(ActionResult::none())
            }
        }
    };
}

macro_rules! bulk_action {
    ($name:ident, |$definition:ident| $build:expr) => {
        #[derive(halogen::Action)]
        struct $name;

        impl BulkAction<Posts> for $name {
            type Input = ();

            fn definition($definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
                $build
            }

            async fn authorize(_: &Editor, _: &Post) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_: &mut Post, _: &Editor, _: &()) -> laravel::Result<()> {
                Ok(())
            }
        }
    };
}

action!(Feature, (), |definition| definition.label("Feature").icon(Icon::Star));
action!(Archive, (), |definition| definition
    .label("Archive")
    .icon(Icon::Archive)
    .color(Color::Warning)
    .icon_button()
    .tooltip("Move to the archive"));
action!(Pin, (), |definition| definition
    .label("Pin")
    .button()
    .color(Color::Primary));
action!(Publish, PublishInput, |definition| definition
    .label("Publish")
    .color(Color::Success)
    .requires_confirmation()
    .modal_heading("Publish the post")
    .modal_description("Readers see it at once.")
    .modal_submit_action_label("Publish now")
    .modal_icon(Icon::Send)
    .schema((
        DateTimePicker::new(PublishInput::published_at).label("Publish at"),
    )));
action!(HandOver, HandOverInput, |definition| definition
    .label("Hand over")
    .slide_over()
    .modal_width(Width::Large)
    .schema((TextInput::new(HandOverInput::reason).required(),)));
action!(Unpublish, (), |definition| definition
    .label("Unpublish")
    .color(Color::Danger)
    .requires_confirmation());
action!(Duplicate, (), |definition| definition
    .label("Duplicate")
    .icon(Icon::Copy));

bulk_action!(PublishSelected, |definition| definition
    .label("Publish selected")
    .color(Color::Success)
    .requires_confirmation()
    .deselect_records_after_completion());
bulk_action!(ArchiveSelected, |definition| definition
    .label("Archive selected")
    .icon(Icon::Archive));
bulk_action!(FeatureSelected, |definition| definition.label("Feature selected"));
bulk_action!(DraftSelected, |definition| definition
    .label("Return to draft")
    .optimistic(RowPatch::new().set(Post::status, "draft")));

/// What a case expects the page to show: an element of `role` named `name`, as Testing Library
/// queries it.
fn role(role: &str, name: &str) -> Value {
    json!({ "role": role, "name": name })
}

/// What a case expects the page to show: an element of `role` named in the panel's own words, by the key of the
/// message that names it, which hosts translate by that key.
fn role_named(role: &str, message: &str) -> Value {
    json!({ "role": role, "name": { "message": message } })
}

/// What a case expects the page to show: an element of `role`, whatever its name.
fn any(role: &str) -> Value {
    json!({ "role": role })
}

/// What a case expects the page to show: `text`, as the whole text of an element.
fn text(text: &str) -> Value {
    json!({ "text": text })
}

/// What a case expects the page to show: a control labelled `label`.
fn label(label: &str) -> Value {
    json!({ "label": label })
}

/// A form, on the page of `operation`, with the record it edits or views as the page receives it.
fn form<M: 'static>(name: &str, operation: Operation, form: Form<M>, record: Value, expect: Vec<Value>) -> Value {
    let record = form.format_states(record).unwrap();
    json!({ "name": name, "operation": operation, "form": form.to_schema(), "record": record, "expect": expect })
}

/// An infolist on the View page of `record`.
fn infolist<M: 'static>(name: &str, infolist: Infolist<M>, record: Value, expect: Vec<Value>) -> Value {
    json!({ "name": name, "infolist": infolist.to_schema(), "record": record, "expect": expect })
}

/// The list page of the posts, as `table` lays it out, over `records`.
fn list(name: &str, table: schema::Table, records: Value, expect: Vec<Value>) -> Value {
    let resource = schema::Resource {
        slug: "posts".into(),
        model_label: "post".into(),
        plural_model_label: "posts".into(),
        navigation_label: "Posts".into(),
        record_route_key_name: "id".into(),
        record_title_attribute: Some("title".into()),
        table,
        ..schema::Resource::default()
    };
    json!({ "name": name, "resource": resource, "records": records, "expect": expect })
}

/// `case` with the page's `props` beside its schema, such as the entries' URLs.
fn with_props(mut case: Value, props: Value) -> Value {
    case["props"] = props;
    case
}

/// `case` with the first trigger that `query` finds clicked before the expectations, such as an action that
/// opens its modal.
fn clicking(mut case: Value, query: Value) -> Value {
    case["click"] = query;
    case
}

/// `case`, whose page is clicked at each of `queries` in turn first, such as a row's menu and then its item.
fn clicking_through(mut case: Value, queries: Vec<Value>) -> Value {
    case["click"] = Value::Array(queries);
    case
}

fn posts() -> Value {
    json!([
        {
            "id": 1,
            "title": "Rust in production",
            "status": "published",
            "published": true,
            "featured": true,
            "published_at": "2026-11-02T09:30:00Z",
            "created_at": "2026-10-30T12:00:00Z",
            "embargo_on": "2026-11-01",
            "reading_time": 7,
            "fee": 1250.5,
            "tags": ["rust", "ops"],
            "excerpt": "What a year of Rust services taught us.",
            "cover": "/storage/covers/rust.jpg",
            "author_id": 3,
        },
        {
            "id": 2,
            "title": "Draft: async traits",
            "status": "draft",
            "published": false,
            "featured": false,
            "published_at": null,
            "created_at": "2026-11-20T08:00:00Z",
            "embargo_on": null,
            "reading_time": null,
            "fee": null,
            "tags": [],
            "excerpt": null,
            "cover": null,
            "author_id": 4,
        },
    ])
}

fn text_input() -> Vec<Value> {
    vec![
        form(
            "a required input with its helper text, hint and placeholder",
            Operation::Create,
            Form::<Post>::new().components((TextInput::new(Post::title)
                .required()
                .max_length(120)
                .placeholder("A headline")
                .helper_text("Shown in lists and feeds.")
                .hint("Keep it short")
                .hint_icon(Icon::Info)
                .autofocus(),)),
            json!({}),
            vec![
                role("textbox", "Title"),
                text("Shown in lists and feeds."),
                text("Keep it short"),
            ],
        ),
        form(
            "an email, a phone number and a URL",
            Operation::Create,
            Form::<Staff>::new().components((
                TextInput::new(Staff::email).email().unique(),
                TextInput::new(Staff::phone).tel(),
                TextInput::new(Staff::website).url(),
            )),
            json!({}),
            vec![
                role("textbox", "Email"),
                role("textbox", "Phone"),
                role("textbox", "Website"),
            ],
        ),
        form(
            "a password that can be revealed, and its confirmation",
            Operation::Create,
            Form::<Staff>::new().components((TextInput::new(Staff::password)
                .password()
                .revealable()
                .required_on(Operation::Create)
                .confirmed(),)),
            json!({}),
            vec![role_named("button", "forms.fields.password.show")],
        ),
        form(
            "a number with bounds, a step, a prefix and a suffix",
            Operation::Create,
            Form::<Post>::new().components((
                TextInput::new(Post::fee)
                    .numeric()
                    .min_value(0.0)
                    .max_value(10_000.0)
                    .step(0.5)
                    .prefix("$")
                    .suffix("USD"),
                TextInput::new(Post::reading_time).integer().min_value(1).suffix("min"),
            )),
            json!({}),
            vec![
                role("spinbutton", "Fee"),
                role("spinbutton", "Reading time"),
                text("$"),
                text("USD"),
            ],
        ),
        form(
            "icons before and after the input",
            Operation::Create,
            Form::<Post>::new().components((TextInput::new(Post::slug)
                .prefix_icon(Icon::Link)
                .suffix_icon(Icon::Globe),)),
            json!({}),
            vec![role("textbox", "Slug")],
        ),
        form(
            "read-only, disabled and with a hidden label, on the edit page",
            Operation::Edit,
            Form::<Post>::new().components((
                TextInput::new(Post::slug).read_only(),
                TextInput::new(Post::title).disabled_on(Operation::Edit),
                TextInput::new(Post::excerpt).hidden_label(),
                TextInput::new(Post::keywords).hidden_on(Operation::Edit),
            )),
            json!({ "slug": "rust-in-production", "title": "Rust in production", "excerpt": "A year of Rust." }),
            vec![
                role("textbox", "Slug"),
                role("textbox", "Title"),
                role("textbox", "Excerpt"),
            ],
        ),
        form(
            "conditions on the form's values",
            Operation::Edit,
            Form::<Post>::new().components((
                Toggle::new(Post::published),
                TextInput::new(Post::slug)
                    .visible_when(field(Post::published).is_true())
                    .required_when(field(Post::status).eq("published")),
                TextInput::new(Post::keywords).hidden_when(field(Post::status).is_in(["draft", "archived"])),
                TextInput::new(Post::excerpt).disabled_when(!field(Post::title).filled()),
            )),
            json!({ "published": true, "status": "published", "slug": "hello", "title": "" }),
            vec![
                role("switch", "Published"),
                role("textbox", "Slug"),
                role("textbox", "Keywords"),
                role("textbox", "Excerpt"),
            ],
        ),
        form(
            "column spans and starts in a responsive grid",
            Operation::Create,
            Form::<Post>::new()
                .columns(Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3))
                .components((
                    TextInput::new(Post::title).column_span_full(),
                    TextInput::new(Post::slug)
                        .column_span(2)
                        .column_start(Responsive::new(1).at(ContainerSize::Xl, 2))
                        .column_order(Responsive::<i16>::new(0).at(ContainerSize::Xl, -1)),
                )),
            json!({}),
            vec![role("textbox", "Title"), role("textbox", "Slug")],
        ),
        form(
            "on the View page, read-only",
            Operation::View,
            Form::<Post>::new().components((TextInput::new(Post::title),)),
            json!({ "title": "Rust in production" }),
            vec![role("textbox", "Title")],
        ),
        with_props(
            form(
                "a failed save's errors, on the edit page",
                Operation::Edit,
                Form::<Post>::new().components((
                    TextInput::new(Post::title)
                        .required()
                        .helper_text("Shown in lists and feeds."),
                    TextInput::new(Post::slug),
                )),
                json!({ "title": "", "slug": "rust" }),
                vec![
                    role("textbox", "Title"),
                    text("The title field is required."),
                    text("The slug has already been taken."),
                ],
            ),
            json!({ "errors": {
                "title": "The title field is required.",
                "slug": "The slug has already been taken.",
            } }),
        ),
    ]
}

fn textarea() -> Vec<Value> {
    vec![form(
        "a textarea with its rows, one that grows, and a default",
        Operation::Create,
        Form::<Post>::new().components((
            Textarea::new(Post::excerpt).rows(3).max_length(300),
            Textarea::new(Post::keywords).autosize().default("rust, ops"),
        )),
        json!({}),
        vec![role("textbox", "Excerpt"), role("textbox", "Keywords")],
    )]
}

fn one_time_code_input() -> Vec<Value> {
    vec![form(
        "a six-digit code that submits once full, and a four-digit one",
        Operation::Create,
        Form::<Post>::new().components((
            OneTimeCodeInput::new(Post::slug).submit_on_completion().required(),
            OneTimeCodeInput::new(Post::keywords).length(4),
        )),
        json!({}),
        vec![role("textbox", "Slug"), role("textbox", "Keywords")],
    )]
}

fn select() -> Vec<Value> {
    vec![
        form(
            "options with a default",
            Operation::Create,
            Form::<Post>::new().components((Select::new(Post::status)
                .options([("draft", "Draft"), ("review", "In review"), ("published", "Published")])
                .default("draft")
                .required(),)),
            json!({}),
            vec![role("combobox", "Status")],
        ),
        form(
            "a searchable multiple select with bounds",
            Operation::Create,
            Form::<Post>::new().components((Select::new(Post::tags)
                .options([("rust", "Rust"), ("ops", "Operations"), ("web", "Web")])
                .multiple()
                .searchable()
                .min_items(1)
                .max_items(3),)),
            json!({}),
            vec![role("combobox", "Tags")],
        ),
        form(
            "a yes or no select",
            Operation::Create,
            Form::<Post>::new().components((Select::new(Post::sponsored).boolean(),)),
            json!({}),
            vec![role("combobox", "Sponsored")],
        ),
        form(
            "option groups and a disabled option",
            Operation::Create,
            Form::<Post>::new().components((Select::new(Post::category)
                .option_groups([
                    ("Engineering", [("rust", "Rust"), ("web", "Web")]),
                    ("Community", [("events", "Events"), ("jobs", "Jobs")]),
                ])
                .disabled_options_with(|category| category == "jobs"),)),
            json!({}),
            vec![role("combobox", "Category")],
        ),
        form(
            "a relationship whose options the server searches, on the edit page",
            Operation::Edit,
            Form::<Post>::new().components((Select::relationship(Post::author_id, Staff::name)
                .label("Author")
                .searchable()
                .preload(),)),
            json!({ "author_id": 3 }),
            vec![role("combobox", "Author")],
        ),
        with_props(
            form(
                "the records of a many-to-many relation, on the edit page",
                Operation::Edit,
                Form::<Post>::new().components((Select::belongs_to_many(author, Staff::name)
                    .label("Authors")
                    .searchable(),)),
                json!({ "author": ["3"] }),
                vec![role("combobox", "Authors"), text("Ada Lovelace")],
            ),
            json!({ "optionLabels": { "author": [{ "value": "3", "label": "Ada Lovelace" }] } }),
        ),
        form(
            "options that follow another field's value",
            Operation::Create,
            Form::<Post>::new().components((
                Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
                Select::new(Post::category)
                    .options_with(Post::status, |_status: String| async { Ok([("rust", "Rust")]) }),
            )),
            json!({}),
            vec![role("combobox", "Status"), role("combobox", "Category")],
        ),
    ]
}

fn toggle() -> Vec<Value> {
    vec![form(
        "a toggle with its icons and colors, and one beside its label",
        Operation::Create,
        Form::<Post>::new().components((
            Toggle::new(Post::published)
                .default(true)
                .on_icon(Icon::Eye)
                .off_icon(Icon::EyeOff)
                .on_color(Color::Success)
                .off_color(Color::Danger),
            Toggle::new(Post::sponsored).without_inline(),
        )),
        json!({}),
        vec![role("switch", "Published"), role("switch", "Sponsored")],
    )]
}

fn date_time_picker() -> Vec<Value> {
    vec![form(
        "a date and time, a date between bounds, and one without seconds in a time zone",
        Operation::Edit,
        Form::<Post>::new().components((
            DateTimePicker::new(Post::published_at)
                .timezone("Europe/Paris")
                .without_seconds()
                .prefix_icon(Icon::Calendar),
            DatePicker::new(Post::embargo_on)
                .min_date(civil::date(2026, 1, 1))
                .max_date(civil::date(2026, 12, 31))
                .suffix_icon(Icon::Clock),
            DateTimePicker::new(Post::created_at).disabled(),
        )),
        json!({ "published_at": "2026-11-02T09:30:00Z", "embargo_on": "2026-11-01", "created_at": "2026-10-30T12:00:00Z" }),
        vec![label("Published at"), label("Embargo on"), label("Created at")],
    )]
}

fn wall_time_picker() -> Vec<Value> {
    vec![form(
        "a wall time, which no time zone shifts, between bounds",
        Operation::Edit,
        Form::<Post>::new().components((DateTimePicker::new(Post::launch_party_at)
            .min_date(civil::date(2026, 1, 1))
            .max_date(civil::date(2026, 12, 31))
            .without_seconds(),)),
        json!({ "launch_party_at": "2026-11-02T19:30:00" }),
        vec![label("Launch party at")],
    )]
}

/// The `after_state_updated` of the live fields' cases, which the corpus never runs.
async fn fill_slug(_: &mut FormState<Post>, _: &()) -> laravel::Result<()> {
    Ok(())
}

fn live_fields() -> Vec<Value> {
    vec![form(
        "fields that send their state as it changes, once the user leaves them, and once typing stops",
        Operation::Create,
        Form::<Post>::new().components((
            Select::new(Post::category)
                .options([("news", "News"), ("guides", "Guides")])
                .after_state_updated(fill_slug),
            TextInput::new(Post::title)
                .live_on_blur()
                .after_state_updated(fill_slug),
            TextInput::new(Post::keywords)
                .live_debounced(Duration::from_millis(500))
                .after_state_updated(fill_slug),
            TextInput::new(Post::slug),
        )),
        json!({}),
        vec![label("Category"), label("Title"), label("Keywords"), label("Slug")],
    )]
}

fn conditions() -> Vec<Value> {
    vec![form(
        "fields shown by comparisons with values and other fields, by their text and by how many items a list holds",
        Operation::Edit,
        Form::<Post>::new().components((
            TextInput::new(Post::title),
            TextInput::new(Post::reading_time),
            TextInput::new(Post::fee),
            TagsInput::new(Post::tags),
            DateTimePicker::new(Post::published_at),
            Callout::new("A long read").visible_when(field(Post::reading_time).gte(20)),
            Callout::new("Free to read").visible_when(field(Post::fee).lt(field(Post::reading_time))),
            TextInput::new(Post::keywords)
                .visible_when(field(Post::title).contains("Rust").and(field(Post::tags).count_gt(1))),
            TextInput::new(Post::slug)
                .visible_when(field(Post::published_at).gt("2026-01-01T00:00:00Z".parse::<Timestamp>().unwrap())),
            Textarea::new(Post::excerpt).visible_when(
                field(Post::title)
                    .starts_with("Learning")
                    .or(field(Post::content).blank()),
            ),
        )),
        json!({
            "title": "Learning Rust",
            "reading_time": 25,
            "fee": 0,
            "tags": ["rust", "tutorial"],
            "published_at": "2026-11-02T09:30:00Z",
        }),
        vec![
            text("A long read"),
            text("Free to read"),
            label("Keywords"),
            label("Slug"),
            label("Excerpt"),
        ],
    )]
}

fn select_parents() -> Vec<Value> {
    vec![form(
        "options that follow the values of two other fields",
        Operation::Create,
        Form::<Post>::new().components((
            Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
            TextInput::new(Post::reading_time),
            Select::new(Post::category).options_with((Post::status, Post::reading_time), |_: (String, i32)| async {
                Ok([("rust", "Rust")])
            }),
        )),
        json!({}),
        vec![role("combobox", "Status"), role("combobox", "Category")],
    )]
}

fn checkbox() -> Vec<Value> {
    vec![form(
        "a checked checkbox, and one that must be accepted",
        Operation::Create,
        Form::<Post>::new().components((
            Checkbox::new(Post::published).default(true),
            Checkbox::new(Post::sponsored)
                .label("I disclose the sponsor")
                .accepted(),
            Checkbox::new(Post::featured)
                .label("Leave it off the front page")
                .declined(),
        )),
        json!({}),
        vec![
            role("checkbox", "Published"),
            role("checkbox", "I disclose the sponsor"),
            role("checkbox", "Leave it off the front page"),
        ],
    )]
}

fn checkbox_list() -> Vec<Value> {
    vec![form(
        "options in columns that can all be checked at once",
        Operation::Edit,
        Form::<Post>::new().components((CheckboxList::new(Post::channels)
            .options([
                ("web", "Website"),
                ("newsletter", "Newsletter"),
                ("social", "Social media"),
            ])
            .columns(2)
            .bulk_toggleable(),)),
        json!({ "channels": ["web"] }),
        vec![
            role("checkbox", "Website"),
            role("checkbox", "Newsletter"),
            role("checkbox", "Social media"),
        ],
    )]
}

fn radio() -> Vec<Value> {
    vec![form(
        "options with descriptions, and a yes or no choice on one line",
        Operation::Create,
        Form::<Post>::new().components((
            Radio::new(Post::status)
                .options([("draft", "Draft"), ("published", "Published")])
                .descriptions([("draft", "Only staff see it."), ("published", "Everyone sees it.")])
                .default("draft"),
            Radio::new(Post::sponsored).boolean().inline(),
        )),
        json!({}),
        vec![
            role("radiogroup", "Status"),
            role("radio", "Draft"),
            text("Only staff see it."),
            role("radiogroup", "Sponsored"),
        ],
    )]
}

fn hidden() -> Vec<Value> {
    vec![form(
        "a hidden value beside a field",
        Operation::Create,
        Form::<Post>::new().components((Hidden::new(Post::author_id).default(3), TextInput::new(Post::title))),
        json!({}),
        vec![role("textbox", "Title")],
    )]
}

fn toggle_buttons() -> Vec<Value> {
    vec![
        form(
            "options with colors and icons, grouped",
            Operation::Create,
            Form::<Post>::new().components((ToggleButtons::new(Post::status)
                .options([("draft", "Draft"), ("published", "Published")])
                .colors([("draft", Color::Gray), ("published", Color::Success)])
                .icons([("draft", Icon::Pencil), ("published", Icon::Check)])
                .grouped()
                .default("draft"),)),
            json!({}),
            vec![role("button", "Draft"), role("button", "Published")],
        ),
        form(
            "several choices, and a yes or no choice",
            Operation::Create,
            Form::<Post>::new().components((
                ToggleButtons::new(Post::channels)
                    .options([("web", "Website"), ("newsletter", "Newsletter")])
                    .multiple(),
                ToggleButtons::new(Post::sponsored).boolean(),
            )),
            json!({}),
            vec![role("button", "Website"), role("button", "Newsletter")],
        ),
    ]
}

fn tags_input() -> Vec<Value> {
    vec![form(
        "tags with suggestions, and tags kept as text",
        Operation::Edit,
        Form::<Post>::new().components((
            TagsInput::new(Post::tags).suggestions(["rust", "ops", "web"]),
            TagsInput::separated(Post::keywords, ","),
        )),
        json!({ "tags": ["rust"], "keywords": "async,traits" }),
        vec![
            role("combobox", "Tags"),
            role("combobox", "Keywords"),
            text("rust"),
            text("async"),
        ],
    )]
}

fn key_value() -> Vec<Value> {
    vec![form(
        "pairs with their labels and placeholders",
        Operation::Edit,
        Form::<Post>::new().components((KeyValue::new(Post::sources)
            .key_label("Outlet")
            .value_label("Link")
            .key_placeholder("The Forge")
            .value_placeholder("https://"),)),
        json!({ "sources": { "Rust blog": "https://blog.rust-lang.org" } }),
        vec![
            text("Outlet"),
            text("Link"),
            role_named("button", "forms.fields.key_value.add"),
        ],
    )]
}

fn color_picker() -> Vec<Value> {
    vec![form(
        "a color with a default",
        Operation::Create,
        Form::<Post>::new().components((ColorPicker::new(Post::accent_color).default("#f97316"),)),
        json!({}),
        vec![label("Accent color")],
    )]
}

fn text_details() -> Vec<Value> {
    let money = Money {
        thousands: ',',
        decimal: '.',
        precision: 2,
    };
    vec![
        form(
            "a money mask, a pattern mask, suggestions, a copy button and a capitalized name",
            Operation::Edit,
            Form::<Post>::new().components((
                TextInput::new(Post::fee).mask(money).prefix("$"),
                TextInput::new(Post::slug).mask(Pattern::new("99-aaaa")),
                TextInput::new(Post::category)
                    .datalist(["Rust", "Laravel"])
                    .autocapitalize(Autocapitalize::Words),
                TextInput::new(Post::title).copyable(),
            )),
            json!({ "fee": 1250.5, "slug": "12-rust", "category": "Rust", "title": "Typed forms" }),
            vec![
                role("textbox", "Fee"),
                role("textbox", "Slug"),
                role("combobox", "Category"),
                role("button", "Copy Title"),
            ],
        ),
        form(
            "an accepted toggle, and a narrow textarea that Grammarly leaves alone",
            Operation::Create,
            Form::<Post>::new().components((
                Toggle::new(Post::sponsored).accepted(),
                Textarea::new(Post::excerpt).cols(40).without_grammarly(),
            )),
            json!({}),
            vec![role("switch", "Sponsored"), role("textbox", "Excerpt")],
        ),
        form(
            "an empty color with swatches, and a color in oklch with transparency",
            Operation::Create,
            Form::<Post>::new().components((
                ColorPicker::new(Post::accent_color).swatches(["#ef4444", "#f59e0b"]),
                ColorPicker::new(Post::content).format(ColorFormat::Oklch).alpha(),
            )),
            json!({}),
            vec![
                role("textbox", "Accent color"),
                role_named("button", "forms.fields.color.pick"),
            ],
        ),
    ]
}

fn money_input() -> Vec<Value> {
    vec![form(
        "an amount of money, read and grouped in the page's formatting locale beside its currency's symbol",
        Operation::Edit,
        Form::<Post>::new().components((TextInput::new(Post::fee).money("USD"),)),
        json!({ "fee": 1250.5 }),
        vec![role("spinbutton", "Fee"), text("$")],
    )]
}

fn choice_details() -> Vec<Value> {
    vec![
        form(
            "checkboxes searched, described, bounded and filled down columns, with one disabled",
            Operation::Create,
            Form::<Post>::new().components((CheckboxList::new(Post::channels)
                .options([("web", "Website"), ("newsletter", "Newsletter"), ("print", "Print")])
                .descriptions([("print", "The quarterly issue.")])
                .disabled_options_with(|value| value == "print")
                .searchable()
                .columns(2)
                .grid_direction(GridDirection::Column)
                .max_items(2),)),
            json!({}),
            vec![
                role("checkbox", "Website"),
                text("The quarterly issue."),
                role("searchbox", "Search Channels"),
            ],
        ),
        form(
            "radios in columns with one disabled, and icon buttons explained by tooltips",
            Operation::Create,
            Form::<Post>::new().components((
                Radio::new(Post::status)
                    .options([("draft", "Draft"), ("published", "Published"), ("sent", "Sent")])
                    .disabled_options_with(|value| value == "sent")
                    .columns(3),
                ToggleButtons::new(Post::channels)
                    .options([("web", "Website"), ("newsletter", "Newsletter")])
                    .icons([("web", Icon::Globe), ("newsletter", Icon::Mail)])
                    .tooltips([("web", "On the website"), ("newsletter", "In the newsletter")])
                    .hidden_button_labels()
                    .size(ActionSize::Small)
                    .full_width(),
            )),
            json!({}),
            vec![
                role("radio", "Sent"),
                role("button", "Website"),
                role("button", "Newsletter"),
            ],
        ),
        form(
            "pairs whose keys are fixed, and tags with a prefix, split keys, a color and a limit",
            Operation::Edit,
            Form::<Post>::new().components((
                KeyValue::new(Post::sources)
                    .without_adding()
                    .without_deleting()
                    .without_editing_keys(),
                TagsInput::new(Post::tags)
                    .tag_prefix("#")
                    .split_keys([SplitKey::Comma, SplitKey::Space])
                    .color(Color::Info)
                    .max_items(3),
            )),
            json!({ "sources": { "Docs": "https://laravel.com" }, "tags": ["rust"] }),
            vec![role("textbox", "Key 1"), role("combobox", "Tags"), text("#rust")],
        ),
    ]
}

fn time_picker() -> Vec<Value> {
    vec![form(
        "a time without seconds",
        Operation::Edit,
        Form::<Post>::new().components((TimePicker::new(Post::newsletter_at).without_seconds(),)),
        json!({ "newsletter_at": "08:30:00" }),
        vec![label("Newsletter at")],
    )]
}

fn date_time_picker_calendar() -> Vec<Value> {
    vec![
        form(
            "a calendar on Monday with unavailable dates and an open month, and a time in 15-minute steps",
            Operation::Edit,
            Form::<Post>::new().components((
                DateTimePicker::new(Post::published_at)
                    .timezone("Europe/Paris")
                    .minutes_step(15)
                    .prefix_icon(Icon::Calendar),
                DatePicker::new(Post::embargo_on)
                    .first_day_of_week(Weekday::Monday)
                    .disabled_dates([civil::date(2026, 12, 25)])
                    .default_focused_date(civil::date(2026, 12, 1))
                    .without_closing_on_date_selection(),
                DateTimePicker::new(Post::created_at).native().disabled(),
            )),
            json!({ "published_at": "2026-11-02T09:30:00Z", "embargo_on": null, "created_at": "2026-10-30T12:00:00Z" }),
            vec![
                label("Published at"),
                role("button", "Choose a date for Published at"),
                role("combobox", "Time of Published at"),
                label("Embargo on"),
                label("Created at"),
            ],
        ),
        form(
            "a time in seconds, typed part by part",
            Operation::Edit,
            Form::<Post>::new().components((DateTimePicker::new(Post::launch_party_at),)),
            json!({ "launch_party_at": "2026-11-02T19:30:00" }),
            vec![label("Launch party at"), role("group", "Time of Launch party at")],
        ),
    ]
}

fn time_picker_steps() -> Vec<Value> {
    vec![form(
        "a time listed in 30-minute steps between bounds",
        Operation::Edit,
        Form::<Post>::new().components((TimePicker::new(Post::newsletter_at)
            .minutes_step(30)
            .min_time(civil::time(7, 0, 0, 0))
            .max_time(civil::time(10, 0, 0, 0)),)),
        json!({ "newsletter_at": "08:30:00" }),
        vec![role("combobox", "Newsletter at")],
    )]
}

fn date_range_picker() -> Vec<Value> {
    vec![form(
        "a range from a start to an end in one calendar, in 15-minute steps",
        Operation::Edit,
        Form::<Meetup>::new().components((DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
            .label("When")
            .helper_text("Venues book their rooms by the quarter hour.")
            .timezone("Asia/Ho_Chi_Minh")
            .minutes_step(15),)),
        json!({ "starts_at": "2027-03-04T11:00:00Z", "ends_at": "2027-03-04T14:00:00Z" }),
        vec![
            role("group", "When"),
            label("Starts at"),
            label("Ends at"),
            role("button", "Choose a date for When"),
            role("combobox", "Time of Starts at"),
            role("combobox", "Time of Ends at"),
            text("Venues book their rooms by the quarter hour."),
        ],
    )]
}

fn slider() -> Vec<Value> {
    vec![form(
        "a number in steps between bounds, and a range with a thumb for each end",
        Operation::Edit,
        Form::<Post>::new().components((
            Slider::new(Post::reading_time).min_value(1).max_value(60).step(1),
            Slider::new(Post::fee_range).max_value(500.0).step(25.0),
        )),
        json!({ "reading_time": 12, "fee_range": [100.0, 250.0] }),
        vec![
            role("slider", "Reading time"),
            role("slider", "Low end of Fee range"),
            role("slider", "High end of Fee range"),
        ],
    )]
}

fn code_editor() -> Vec<Value> {
    vec![form(
        "JSON with its lines numbered, and plain text",
        Operation::Edit,
        Form::<Post>::new().components((
            CodeEditor::new(Post::schema_markup).language(Language::Json),
            CodeEditor::new(Post::keywords),
        )),
        json!({ "schema_markup": "{\n    \"@type\": \"Article\"\n}", "keywords": "rust, admin" }),
        vec![role("textbox", "Schema markup"), role("textbox", "Keywords")],
    )]
}

fn file_upload() -> Vec<Value> {
    vec![form(
        "an image, and files that can be reordered",
        Operation::Create,
        Form::<Post>::new().components((
            FileUpload::new(Post::cover)
                .image()
                .max_size_kb(2048)
                .directory("covers"),
            FileUpload::new(Post::gallery)
                .accepted_file_types(["image/png", "image/jpeg"])
                .reorderable(),
        )),
        json!({}),
        vec![text("Cover"), text("Gallery")],
    )]
}

fn file_upload_handling() -> Vec<Value> {
    vec![
        form(
            "an avatar that the image editor crops round, and a grid of images",
            Operation::Create,
            Form::<Post>::new().components((
                FileUpload::new(Post::cover).avatar().image_editor().circle_cropper(),
                FileUpload::new(Post::gallery)
                    .image()
                    .image_dimensions(ImageDimensions::new().min_width(1200))
                    .image_aspect_ratio(AspectRatio::new(16, 9))
                    .image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])
                    .automatically_resize_to_width(1920)
                    .min_size_kb(10)
                    .max_files(6)
                    .panel_layout(PanelLayout::Grid)
                    .append_files()
                    .max_parallel_uploads(2)
                    .without_pasting(),
            )),
            json!({}),
            vec![text("Cover"), text("Gallery"), text("Up to 6 files.")],
        ),
        form(
            "stored files that download and open, and that stay",
            Operation::Edit,
            Form::<Post>::new().components((FileUpload::new(Post::gallery)
                .downloadable()
                .openable()
                .without_deleting()
                .without_previews(),)),
            json!({ "gallery": ["files/agenda.pdf"] }),
            vec![text("Gallery"), text("agenda.pdf")],
        ),
    ]
}

fn rich_editor() -> Vec<Value> {
    vec![
        form(
            "the full toolbar",
            Operation::Edit,
            Form::<Post>::new().components((RichEditor::new(Post::content),)),
            json!({ "content": "<p>Rust in <strong>production</strong>.</p>" }),
            vec![
                role("textbox", "Content"),
                role_named("button", "forms.fields.editor.bold"),
            ],
        ),
        form(
            "a toolbar of its own, without links",
            Operation::Create,
            Form::<Post>::new().components((RichEditor::new(Post::excerpt)
                .toolbar_buttons(&[
                    &[RichEditorTool::Bold, RichEditorTool::Italic],
                    &[RichEditorTool::BulletList],
                ])
                .without_toolbar_buttons(&[RichEditorTool::Italic]),)),
            json!({}),
            vec![
                role("textbox", "Excerpt"),
                role_named("button", "forms.fields.editor.bold"),
            ],
        ),
    ]
}

fn rich_editor_tools() -> Vec<Value> {
    use RichEditorTool::*;
    vec![form(
        "dropdowns, colors, tables and sections, with a floating toolbar in tables",
        Operation::Edit,
        Form::<Post>::new().components((RichEditor::new(Post::content)
            .toolbar_buttons::<ToolbarItem>(&[
                &[Bold.into(), Highlight.into(), TextColor.into()],
                &[ToolbarButtonGroup::new("Heading", [H2, H3, H4])
                    .textual_buttons()
                    .into()],
                &[Table.into(), Details.into(), Grid.into()],
            ])
            .text_colors([halogen::form::TextColor::new("brand", "Brand", "#b45309").dark("#fbbf24")])
            .floating_toolbars([(RichEditorNode::Table, &[TableAddRowAfter, TableDeleteRow][..])])
            .without_sticky_toolbar()
            .min_height("16rem")
            .max_height("40rem"),)),
        json!({
            "content": "<h2>Benchmarks</h2><table><tbody><tr><th><p>Crate</p></th><th><p>Requests/s</p></th></tr><tr><td><p>axum</p></td><td><p>210k</p></td></tr></tbody></table><details><summary>Why Rust?</summary><div data-type=\"detailsContent\"><p>Speed and safety.</p></div></details>"
        }),
        vec![
            role("textbox", "Content"),
            role("button", "Heading"),
            role_named("button", "forms.fields.editor.text_color"),
            role_named("button", "forms.fields.editor.table"),
        ],
    )]
}

fn rich_editor_content() -> Vec<Value> {
    use RichEditorTool::*;
    vec![form(
        "custom blocks, mentions and merge tags",
        Operation::Edit,
        Form::<Post>::new().components((RichEditor::new(Post::content)
            .toolbar_buttons(&[&[Bold, Italic], &[CustomBlocks, MergeTags]])
            .custom_block::<MeetupCard>()
            .mentions(Mentions::new(Staff::name))
            .merge_tags([(SubscriberTag::FirstName, "First name")]),)),
        json!({
            "content": "<p>Hi <span data-type=\"mergeTag\" data-id=\"first_name\">{{ First name }}</span>, ask <span data-type=\"mention\" data-id=\"1\" data-label=\"Ann\" data-mention-suggestion-char=\"@\">@Ann</span>.</p>"
        }),
        vec![
            role("textbox", "Content"),
            role_named("button", "forms.fields.editor.custom_blocks"),
            role_named("button", "forms.fields.editor.merge_tags"),
        ],
    )]
}

fn rich_editor_collaborative() -> Vec<Value> {
    use RichEditorTool::*;
    vec![form(
        "a collaborative editor",
        Operation::Edit,
        Form::<Post>::new().components((RichEditor::new(Post::content)
            .toolbar_buttons(&[&[Bold, Italic], &[Undo, Redo]])
            .collaborative(),)),
        json!({ "content": "<p>Begin with the smallest change.</p>" }),
        vec![
            role("textbox", "Content"),
            role_named("button", "forms.fields.editor.bold"),
        ],
    )]
}

fn markdown_editor_attachments() -> Vec<Value> {
    use MarkdownEditorTool::*;
    vec![form(
        "attached images and heights",
        Operation::Edit,
        Form::<Comment>::new().components((MarkdownEditor::new(Comment::body)
            .toolbar_buttons(&[&[Bold, Link], &[AttachFiles]])
            .file_attachments_directory("comments")
            .min_height("12rem")
            .max_height("24rem"),)),
        json!({ "body": "See ![the error](https://forge.test/storage/comments/error.png)." }),
        vec![
            role("textbox", "Body"),
            role_named("button", "forms.fields.editor.attach_files"),
        ],
    )]
}

fn markdown_editor() -> Vec<Value> {
    vec![
        form(
            "the full toolbar",
            Operation::Edit,
            Form::<Comment>::new().components((MarkdownEditor::new(Comment::body),)),
            json!({ "body": "Great **post**." }),
            vec![
                role("textbox", "Body"),
                role_named("button", "forms.fields.editor.bold"),
            ],
        ),
        form(
            "a toolbar of its own and a default",
            Operation::Create,
            Form::<Comment>::new().components((MarkdownEditor::new(Comment::body)
                .default("Thanks!")
                .toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Link]])
                .without_toolbar_buttons(&[MarkdownEditorTool::Link]),)),
            json!({}),
            vec![
                role("textbox", "Body"),
                role_named("button", "forms.fields.editor.bold"),
            ],
        ),
    ]
}

fn repeater() -> Vec<Value> {
    vec![
        form(
            "items with their own form, labelled by a field, that can be cloned and collapsed",
            Operation::Edit,
            Form::<Post>::new().components((Repeater::new(Post::credits)
                .schema(|item: Form<Credit>| {
                    item.columns(2).components((
                        TextInput::new(Credit::name).required(),
                        Select::new(Credit::role).options([("photo", "Photography"), ("edit", "Editing")]),
                    ))
                })
                .item_label(Credit::name)
                .min_items(1)
                .max_items(5)
                .add_action_label("Add a credit")
                .cloneable()
                .collapsible(),)),
            json!({ "credits": [{ "name": "Ada Lovelace", "role": "edit" }] }),
            vec![
                role("textbox", "Name"),
                role("combobox", "Role"),
                role("button", "Add a credit"),
            ],
        ),
        form(
            "items that can't be added, deleted or reordered, collapsed",
            Operation::Edit,
            Form::<Post>::new().components((Repeater::new(Post::credits)
                .schema(|item: Form<Credit>| item.components((TextInput::new(Credit::name),)))
                .item_label(Credit::name)
                .without_adding()
                .without_deleting()
                .without_reordering()
                .collapsed(),)),
            json!({ "credits": [{ "name": "Ada Lovelace", "role": "edit" }] }),
            vec![text("Ada Lovelace")],
        ),
    ]
}
fn builder() -> Vec<Value> {
    vec![
        form(
            "blocks of two kinds, collapsed",
            Operation::Edit,
            Form::<Post>::new().components((Builder::new(Post::blocks)
                .block(ContentBlock::quote, |block| {
                    block.components((TextInput::new(Quote::text).required(), TextInput::new(Quote::source)))
                })
                .block(ContentBlock::figure, |block| {
                    block.components((TextInput::new(Figure::caption),))
                })
                .add_action_label("Add a block")
                .max_items(10)
                .collapsible(),)),
            json!({ "blocks": [{ "type": "quote", "data": { "text": "Ship it.", "source": null } }] }),
            vec![role("textbox", "Text"), role("button", "Add a block")],
        ),
        form(
            "blocks that can't be added, deleted or reordered",
            Operation::Edit,
            Form::<Post>::new().components((Builder::new(Post::blocks)
                .block(ContentBlock::figure, |block| {
                    block.components((TextInput::new(Figure::caption),))
                })
                .without_adding()
                .without_deleting()
                .without_reordering(),)),
            json!({ "blocks": [{ "type": "figure", "data": { "caption": "The team at RustConf" } }] }),
            vec![role("textbox", "Caption")],
        ),
    ]
}
fn list_items() -> Vec<Value> {
    vec![
        form(
            "a block picker of icons in groups and columns, searchable, with one quote at most",
            Operation::Edit,
            Form::<Post>::new().components((Builder::new(Post::blocks)
                .block(
                    ContentBlock::quote.icon(Icon::Quote).group("Text").max_items(1),
                    |block| block.components((TextInput::new(Quote::text),)),
                )
                .block(ContentBlock::figure.icon(Icon::Image).group("Media"), |block| {
                    block.components((TextInput::new(Figure::caption),))
                })
                .block_picker_columns(2)
                .block_picker_width(Width::Large)
                .searchable()
                .block_icons()
                .without_block_numbers()
                .add_action_label("Add a block"),)),
            json!({ "blocks": [{ "type": "quote", "data": { "text": "Ship it." } }] }),
            vec![role("textbox", "Text"), role("button", "Add a block")],
        ),
        form(
            "blocks that show a preview until the user edits them",
            Operation::Edit,
            Form::<Post>::new().components((Builder::new(Post::blocks)
                .block(ContentBlock::figure, |block| {
                    block.components((TextInput::new(Figure::caption),))
                })
                .block_previews(),)),
            json!({ "blocks": [{ "type": "figure", "data": { "caption": "The team at RustConf" } }] }),
            vec![text("The team at RustConf")],
        ),
        form(
            "items whose role options that another item chose can't be chosen",
            Operation::Edit,
            Form::<Post>::new().components((Repeater::new(Post::credits).schema(|item: Form<Credit>| {
                item.components((
                    TextInput::new(Credit::name).distinct(),
                    Select::new(Credit::role)
                        .options([("photo", "Photography"), ("edit", "Editing")])
                        .disable_options_when_selected_in_sibling_repeater_items(),
                ))
            }),)),
            json!({ "credits": [{ "name": "Ada Lovelace", "role": "edit" }, { "name": "Grace Hopper", "role": null }] }),
            vec![role("textbox", "Name"), role("combobox", "Role")],
        ),
    ]
}
fn list_modes() -> Vec<Value> {
    let credits = || [("Ada Lovelace", "edit"), ("Grace Hopper", "photo")];
    let record = json!({ "credits": credits().map(|(name, role)| json!({ "name": name, "role": role })) });
    vec![
        form(
            "compact items in the rows of a table, under columns that head their fields",
            Operation::Edit,
            Form::<Post>::new().components((Repeater::new(Post::credits)
                .schema(|item: Form<Credit>| {
                    item.components((
                        TextInput::new(Credit::name).required(),
                        Select::new(Credit::role).options([("photo", "Photography"), ("edit", "Editing")]),
                    ))
                })
                .table([
                    halogen::form::TableColumn::new("Name").mark_as_required(),
                    halogen::form::TableColumn::new("Role")
                        .width("12rem")
                        .alignment(Alignment::Start),
                ])
                .compact()
                .item_label(Credit::name),)),
            record.clone(),
            vec![
                role("columnheader", "Role"),
                role("button", "Reorder Grace Hopper"),
                role("textbox", "Name"),
            ],
        ),
        clicking(
            form(
                "numbered cards in a grid, moved by buttons too, deleted once confirmed, with an action of their own",
                Operation::Edit,
                Form::<Post>::new().components((Repeater::new(Post::credits)
                    .schema(|item: Form<Credit>| {
                        item.components((TextInput::new(Credit::name), TextInput::new(Credit::role)))
                    })
                    .grid(2)
                    .item_label(Credit::name)
                    .item_numbers()
                    .without_item_label_truncation()
                    .reorderable_with_buttons()
                    .requires_delete_confirmation()
                    .extra_item_actions([ClientAction::copy("Copy name", Credit::name)])
                    .add_action_alignment(Alignment::End),)),
                record.clone(),
                vec![
                    role("group", "2. Grace Hopper"),
                    role("button", "Move 2. Grace Hopper up"),
                    role("button", "Copy name"),
                    role("alertdialog", "Delete 1. Ada Lovelace?"),
                ],
            ),
            role("button", "Delete 1. Ada Lovelace"),
        ),
        form(
            "items of one field each, with a button between two that adds one there",
            Operation::Edit,
            Form::<Post>::new().components((Repeater::new(Post::credits)
                .simple(TextInput::new(Credit::name))
                .item_label(Credit::name)
                .add_between(),)),
            record,
            vec![
                role("group", "Ada Lovelace"),
                role("button", "Insert after Ada Lovelace"),
            ],
        ),
        form(
            "a new record that starts with two items",
            Operation::Create,
            Form::<Post>::new().components((Repeater::new(Post::credits)
                .schema(|item: Form<Credit>| item.components((TextInput::new(Credit::name),)))
                .default_items(2)
                .min_items(1),)),
            json!({}),
            vec![role("group", "Item 2")],
        ),
        form(
            "blocks with a button between two, deleted once confirmed",
            Operation::Edit,
            Form::<Post>::new().components((Builder::new(Post::blocks)
                .block(ContentBlock::quote, |block| {
                    block.components((TextInput::new(Quote::text),))
                })
                .add_between()
                .add_action_alignment(Alignment::Center)
                .reorderable_with_buttons()
                .requires_delete_confirmation()
                .without_block_label_truncation(),)),
            json!({ "blocks": [
                { "type": "quote", "data": { "text": "Ship it." } },
                { "type": "quote", "data": { "text": "Then fix it." } },
            ] }),
            vec![
                role("button", "Reorder Quote 2"),
                role("button", "Move Quote 2 up"),
                role("button", "Insert after Quote 1"),
            ],
        ),
        form(
            "files and tags that the user reorders by handle and by buttons",
            Operation::Edit,
            Form::<Post>::new().components((
                FileUpload::new(Post::gallery).reorderable_with_buttons(),
                TagsInput::new(Post::tags).reorderable_with_buttons(),
            )),
            json!({ "gallery": ["a.png", "b.png"], "tags": ["rust", "web"] }),
            vec![
                role("button", "Reorder b.png"),
                role("button", "Move b.png up"),
                role("button", "Reorder web"),
                role("button", "Move web back"),
            ],
        ),
    ]
}

fn section_actions() -> Vec<Value> {
    vec![form(
        "a section that saves alone on the edit page",
        Operation::Edit,
        Form::<Post>::new().components((Section::new("Search")
            .footer_actions([SaveSectionAction])
            .schema((TextInput::new(Post::keywords),)),)),
        json!({ "keywords": "rust, wasm" }),
        vec![role("heading", "Search"), role("textbox", "Keywords")],
    )]
}

macro_rules! form_action {
    ($name:ident, |$definition:ident| $build:expr) => {
        #[derive(halogen::Action)]
        struct $name;

        impl FormAction<Post> for $name {
            type User = Editor;

            fn definition($definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
                $build
            }

            async fn authorize(_: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_: &mut FormState<Post>, _: &Editor) -> laravel::Result<ActionResult> {
                Ok(ActionResult::none())
            }
        }
    };
}

form_action!(SuggestKeywords, |definition| definition
    .label("Suggest keywords")
    .icon(Icon::Star)
    .icon_button());
form_action!(CheckLinks, |definition| definition
    .label("Check links")
    .requires_confirmation());
form_action!(ShortenTitle, |definition| definition.label("Shorten").link());

fn field_state() -> Vec<Value> {
    vec![
        form(
            "fields that derive their value in uppercase, trimmed or from a template over other fields",
            Operation::Create,
            Form::<Post>::new().components((
                TextInput::new(Post::title),
                TextInput::new(Post::category),
                TextInput::new(Post::slug).derive_from(Post::title, Derive::Uppercase),
                TextInput::new(Post::excerpt).derive_from(Post::title, Derive::Trim),
                TextInput::new(Post::keywords).derive_from_template((Post::title, Post::category), "{} | {}"),
            )),
            json!({}),
            vec![
                role("textbox", "Title"),
                role("textbox", "Category"),
                role("textbox", "Slug"),
                role("textbox", "Excerpt"),
                role("textbox", "Keywords"),
            ],
        ),
        form(
            "a field that keeps its value while a condition hides it",
            Operation::Edit,
            Form::<Post>::new().components((
                Toggle::new(Post::published),
                TextInput::new(Post::slug)
                    .visible_when(field(Post::published).is_true())
                    .dehydrated_when_hidden(),
            )),
            json!({ "published": false, "slug": "hello" }),
            vec![role("switch", "Published")],
        ),
    ]
}

fn field_presentation() -> Vec<Value> {
    vec![
        form(
            "a required field's mark, its Markdown hint in a color with a tooltip on its icon, and its Markdown helper \
             text",
            Operation::Create,
            Form::<Post>::new().components((TextInput::new(Post::title)
                .required()
                .hint(Text::markdown("Starts with `https://`"))
                .hint_color(Color::Warning)
                .hint_icon(Icon::Info)
                .hint_icon_tooltip("Readers follow this link from feeds.")
                .helper_text(Text::markdown("Read [the style guide](https://theforge.test/style)."))
                .live_validation(),)),
            json!({}),
            vec![
                role("textbox", "Title"),
                text("*"),
                text("required"),
                text("https://"),
                role("link", "the style guide"),
            ],
        ),
        form(
            "a required field without its mark, a slot after a label and a character count under an input",
            Operation::Edit,
            Form::<Post>::new().components((
                TextInput::new(Post::slug)
                    .required()
                    .without_required_mark()
                    .after_label(Slot::text("Public").prefix_icon(Icon::Globe).color(Color::Info)),
                TextInput::new(Post::excerpt)
                    .max_length(160)
                    .below_content(Slot::character_count()),
            )),
            json!({ "slug": "rust-in-production", "excerpt": "What a year of Rust services taught us." }),
            vec![
                role("textbox", "Slug"),
                text("Public"),
                role("textbox", "Excerpt"),
                text("39 / 160"),
            ],
        ),
        form(
            "a section whose fields' labels sit beside their inputs, and a field whose label does",
            Operation::Create,
            Form::<Staff>::new().components((
                Section::new("Contact")
                    .inline_label()
                    .schema((TextInput::new(Staff::email).email(), TextInput::new(Staff::phone).tel())),
                TextInput::new(Staff::website).url().inline_label(),
            )),
            json!({}),
            vec![
                role("heading", "Contact"),
                role("textbox", "Email"),
                role("textbox", "Phone"),
                role("textbox", "Website"),
            ],
        ),
    ]
}

fn form_actions() -> Vec<Value> {
    vec![with_props(
        form(
            "actions beside a field's hint, inside its input's box and in a row among the form's components, which \
             the browser runs alone or the server runs on the form's state",
            Operation::Create,
            Form::<Post>::new().components((
                TextInput::new(Post::title).hint_action::<ShortenTitle>(),
                TextInput::new(Post::slug)
                    .hint_client_action(ClientAction::set(
                        "Generate from title",
                        Post::slug,
                        Post::title,
                        Derive::Slug,
                    ))
                    .suffix_client_action(
                        ClientAction::copy("Copy slug", Post::slug)
                            .icon(Icon::Copy)
                            .icon_button(),
                    ),
                TextInput::new(Post::keywords).prefix_action::<SuggestKeywords>(),
                halogen::form::Actions::new().add::<CheckLinks>(),
            )),
            json!({ "title": "Hello, World!" }),
            vec![
                label("Title"),
                role("button", "Shorten"),
                role("button", "Generate from title"),
                role("button", "Copy slug"),
                role("button", "Suggest keywords"),
                role("button", "Check links"),
            ],
        ),
        json!({ "formActions": { "shorten-title": {}, "suggest-keywords": {}, "check-links": {} } }),
    )]
}

fn layouts() -> Vec<Value> {
    vec![
        form(
            "a section with a description, and one collapsed",
            Operation::Create,
            Form::<Post>::new().components((
                Section::new("Publishing")
                    .description("When readers see the post.")
                    .schema((Toggle::new(Post::published),)),
                Section::new("Search")
                    .collapsible()
                    .collapsed()
                    .schema((TextInput::new(Post::keywords),)),
            )),
            json!({}),
            vec![
                role("heading", "Publishing"),
                text("When readers see the post."),
                role("switch", "Published"),
                role("button", "Search"),
            ],
        ),
        form(
            "a grid and a group in their own columns",
            Operation::Create,
            Form::<Post>::new().components((
                Grid::new().columns(3).column_span_full().schema((
                    TextInput::new(Post::title),
                    TextInput::new(Post::slug),
                    TextInput::new(Post::keywords),
                )),
                Group::new()
                    .columns(2)
                    .visible_when(field(Post::published).is_true())
                    .schema((
                        DateTimePicker::new(Post::published_at),
                        DatePicker::new(Post::embargo_on),
                    )),
            )),
            json!({}),
            vec![role("textbox", "Title"), role("textbox", "Slug")],
        ),
        form(
            "a fieldset, and one without its border",
            Operation::Create,
            Form::<Staff>::new().components((
                halogen::form::Fieldset::new("Contact")
                    .columns(2)
                    .schema((TextInput::new(Staff::email).email(), TextInput::new(Staff::phone).tel())),
                halogen::form::Fieldset::new("Profile")
                    .without_border()
                    .schema((TextInput::new(Staff::name),)),
            )),
            json!({}),
            vec![
                role("group", "Contact"),
                role("group", "Profile"),
                role("textbox", "Email"),
            ],
        ),
        form(
            "callouts of each status, with a color and an icon of their own",
            Operation::Create,
            Form::<Post>::new().components((
                Callout::new("Embargoed")
                    .description("Don't share it before Monday.")
                    .status(Status::Warning),
                Callout::new("Published").status(Status::Success),
                Callout::new("Rejected").status(Status::Danger),
                Callout::new("Syndicated")
                    .description("Edit it at the source.")
                    .status(Status::Info),
                Callout::new("Sponsored")
                    .color(Color::Primary)
                    .icon(Icon::Megaphone)
                    .visible_when(field(Post::sponsored).is_true()),
            )),
            json!({}),
            vec![
                text("Embargoed"),
                text("Don't share it before Monday."),
                text("Published"),
                text("Rejected"),
                text("Syndicated"),
            ],
        ),
        form(
            "tabs with icons, and vertical tabs",
            Operation::Create,
            Form::<Post>::new().components((
                Tabs::new()
                    .tab(
                        Tab::new("Content")
                            .icon(Icon::FileText)
                            .schema((TextInput::new(Post::title),)),
                    )
                    .tab(Tab::new("Search").schema((TextInput::new(Post::keywords),))),
                Tabs::new()
                    .vertical()
                    .tab(Tab::new("Money").schema((TextInput::new(Post::fee).numeric(),))),
            )),
            json!({}),
            vec![
                role("tab", "Content"),
                role("tab", "Search"),
                role("tab", "Money"),
                role("textbox", "Title"),
            ],
        ),
        with_props(
            form(
                "tabs that mark the fields of a failed save",
                Operation::Edit,
                Form::<Post>::new().components((Tabs::new()
                    .tab(Tab::new("Content").schema((TextInput::new(Post::title),)))
                    .tab(Tab::new("Search").schema((TextInput::new(Post::keywords),))),)),
                json!({ "title": "Rust in production", "keywords": "rust" }),
                vec![
                    role("tab", "Content"),
                    text("The keywords may not be greater than 5 items."),
                ],
            ),
            json!({ "errors": { "keywords": "The keywords may not be greater than 5 items." } }),
        ),
        form(
            "a wizard's steps with their descriptions and icons",
            Operation::Create,
            Form::<Post>::new().components((Wizard::new()
                .step(
                    Step::new("Draft")
                        .description("What the post says.")
                        .icon(Icon::Pencil)
                        .schema((TextInput::new(Post::title).required(),)),
                )
                .step(Step::new("Publish").schema((Toggle::new(Post::published),))),)),
            json!({}),
            vec![
                text("Draft"),
                text("What the post says."),
                text("Publish"),
                role("textbox", "Title"),
                role_named("button", "forms.wizard.next"),
            ],
        ),
        form(
            "entries in a form, on the edit page",
            Operation::Edit,
            Form::<Post>::new().components((
                TextEntry::new(Post::created_at).label("Created").date_time(),
                TextInput::new(Post::title),
            )),
            json!({ "created_at": "2026-10-30T12:00:00Z", "title": "Rust in production" }),
            vec![role("textbox", "Title"), text("Created")],
        ),
    ]
}

fn ai_access() -> Vec<Value> {
    vec![with_props(
        form(
            "the user's AI access, with a token, a client that their organization manages and New token",
            Operation::Edit,
            Form::<Post>::new().components((AiAccess::new(),)),
            json!({ "id": 1 }),
            vec![
                role("heading", "AI access"),
                text("Claude Code"),
                text("Read · Posts, Comments"),
                text("Read, Write · All resources"),
                text("Claude"),
                text("Managed by https://idp.example.com"),
                role("button", "New token"),
                role("button", "Revoke Claude Code"),
                role("button", "Revoke Claude"),
            ],
        ),
        json!({
            "aiAccess": {
                "tokens": [{
                    "id": "01KC0Z3J1T6Q9M8V7X5N4B2A0R",
                    "name": "Claude Code",
                    "grant": { "scopes": ["read"], "resources": ["Posts", "Comments"] },
                    "createdAt": "2026-12-01T03:00:00Z",
                    "lastUsedAt": "2026-12-08T03:00:00Z",
                    "expiresAt": "2026-12-31T03:00:00Z",
                    "isExpired": false,
                }],
                "clients": [{
                    "id": "https://claude.ai/oauth/client.json",
                    "name": "Claude",
                    "host": "claude.ai",
                    "grant": { "scopes": ["read", "write"] },
                    "issuer": "https://idp.example.com",
                    "connectedAt": "2026-12-02T03:00:00Z",
                }],
                "tokensUrl": "/admin/access-tokens",
                "clientsUrl": "/admin/ai-clients",
                "isOwn": true,
                "newToken": {
                    "scopes": ["read", "write", "delete", "actions"],
                    "resources": [{ "value": "posts", "label": "Posts" }, { "value": "comments", "label": "Comments" }],
                    "expiresInDays": [7, 30, 90],
                    "defaultExpiresInDays": 30,
                    "confirmUrl": "/admin/confirm-password",
                },
                "mcpUrl": "http://localhost/admin/mcp",
            },
        }),
    )]
}

fn layout_options() -> Vec<Value> {
    vec![
        with_props(
            form(
                "a main column beside an aside in a Flex row, with fused fields and a section's header action",
                Operation::Edit,
                Form::<Post>::new().components((Flex::new().from(ContainerSize::Xl4).schema((
                    Group::new().schema((
                        TextInput::new(Post::title),
                        FusedGroup::new("Slug and keywords").columns(3).schema((
                            TextInput::new(Post::slug),
                            TextInput::new(Post::keywords).column_span(2),
                        )),
                    )),
                    Group::new().without_grow().schema((
                        Section::new("Publishing")
                            .icon(Icon::Eye)
                            .compact()
                            .header_actions(halogen::form::Actions::new().add::<CheckLinks>())
                            .schema((Toggle::new(Post::published),)),
                        Section::new("Search engines")
                            .secondary()
                            .persist_collapsed()
                            .schema((TextInput::new(Post::excerpt),)),
                    )),
                )),)),
                json!({ "title": "Rust in production", "slug": "rust", "keywords": "rust", "published": true }),
                vec![
                    role("textbox", "Title"),
                    role("group", "Slug and keywords"),
                    role("textbox", "Slug"),
                    role("heading", "Publishing"),
                    role("button", "Check links"),
                    role("button", "Search engines"),
                ],
            ),
            json!({ "formActions": { "check-links": {} } }),
        ),
        form(
            "a section beside its heading, with columns of its own",
            Operation::Create,
            Form::<Post>::new().components((Section::new("Money")
                .description("What the post costs.")
                .aside()
                .columns(2)
                .schema((
                    TextInput::new(Post::fee).numeric(),
                    TextInput::new(Post::reading_time).numeric(),
                )),)),
            json!({}),
            vec![role("heading", "Money"), text("What the post costs."), label("Fee")],
        ),
        with_props(
            form(
                "content among a form's components: a placeholder, text, an icon, an image, a list and a callout's \
                 actions",
                Operation::Create,
                Form::<Post>::new().components((
                    EmptyState::new("No sources yet")
                        .description("Sources show here once the post cites some.")
                        .icon(Icon::Inbox),
                    prime::Text::new("Readers see a post once it is published.").color(Color::Warning),
                    prime::Icon::new(Icon::Lock).label("Locked"),
                    prime::Image::new("/storage/covers/rust.jpg", "The cover").width(320),
                    prime::Image::decorative("/storage/rule.png"),
                    prime::UnorderedList::new(["Pick the date", "Check the cover"]),
                    Callout::new("Links")
                        .description("Check them before publishing.")
                        .status(Status::Info)
                        .control_actions(halogen::form::Actions::new().add::<ShortenTitle>())
                        .footer_actions(halogen::form::Actions::new().add::<CheckLinks>()),
                )),
                json!({}),
                vec![
                    text("No sources yet"),
                    text("Sources show here once the post cites some."),
                    text("Readers see a post once it is published."),
                    role("img", "Locked"),
                    role("img", "The cover"),
                    text("Pick the date"),
                    role("button", "Shorten"),
                    role("button", "Check links"),
                ],
            ),
            json!({ "formActions": { "shorten-title": {}, "check-links": {} } }),
        ),
        form(
            "tabs with badges and their own columns, which start on their second tab without a container",
            Operation::Create,
            Form::<Post>::new().components((Tabs::new()
                .active_tab(2)
                .without_container()
                .persist_tab()
                .tab(
                    Tab::new("Content")
                        .badge("New")
                        .badge_color(Color::Success)
                        .columns(2)
                        .schema((TextInput::new(Post::title), TextInput::new(Post::slug))),
                )
                .tab(
                    Tab::new("Credits")
                        .badge_count(author)
                        .schema((TextInput::new(Post::keywords),)),
                ),)),
            json!({}),
            vec![
                role("tab", "Content New"),
                role("tab", "Credits 0"),
                role("textbox", "Keywords"),
            ],
        ),
        form(
            "a wizard whose steps the user may skip to, on its second step",
            Operation::Create,
            Form::<Post>::new().components((Wizard::new()
                .skippable()
                .start_on_step(2)
                .submit_label("Publish")
                .completed_icon(Icon::Check)
                .step(
                    Step::new("Draft")
                        .columns(2)
                        .schema((TextInput::new(Post::title), TextInput::new(Post::slug))),
                )
                .step(Step::new("Schedule").schema((Toggle::new(Post::published),)))
                .step(Step::new("Promote").schema((Toggle::new(Post::featured),))),)),
            json!({}),
            vec![
                text("Draft"),
                text("Promote"),
                role("switch", "Published"),
                role_named("button", "forms.wizard.next"),
            ],
        ),
        form(
            "a form with a table of contents, at its own width",
            Operation::Create,
            Form::<Post>::new()
                .max_width(Width::FourExtraLarge)
                .table_of_contents()
                .components((
                    Section::new("Content").schema((TextInput::new(Post::title),)),
                    Section::new("Publishing").schema((Toggle::new(Post::published),)),
                )),
            json!({}),
            vec![
                role_named("navigation", "forms.table_of_contents"),
                role("link", "Content"),
                role("link", "Publishing"),
                role("heading", "Content"),
            ],
        ),
    ]
}

fn text_entry() -> Vec<Value> {
    vec![
        with_props(
            infolist(
                "text, a badge with colors and labels, a link and a copy button",
                Infolist::<Post>::new().columns(2).components((
                    TextEntry::new(Post::title)
                        .copyable()
                        .url_with(|_| Some("/blog/rust-in-production".to_owned()))
                        .open_url_in_new_tab(),
                    TextEntry::new(Post::status)
                        .badge()
                        .colors([
                            ("draft".to_owned(), Color::Gray),
                            ("published".to_owned(), Color::Success),
                        ])
                        .labels([("published".to_owned(), "Live")]),
                    TextEntry::new(Post::excerpt)
                        .line_clamp(2)
                        .limit(80)
                        .helper_text("The first lines.")
                        .tooltip("As feeds show it"),
                    TextEntry::new(Post::keywords).placeholder("None").inline_label(),
                    TextEntry::new(Post::slug)
                        .hidden_label()
                        .icon(Icon::Link)
                        .color(Color::Primary),
                )),
                json!({
                    "title": "Rust in production",
                    "status": "published",
                    "excerpt": "What a year of Rust services taught us.",
                    "keywords": null,
                    "slug": "rust-in-production",
                }),
                vec![
                    role("link", "Rust in production"),
                    json!({ "role": "button", "name": { "message": "table.copy", "replace": { "label": "Title" } } }),
                    text("Live"),
                    text("The first lines."),
                    text("None"),
                    text("rust-in-production"),
                ],
            ),
            json!({ "entryUrls": { "title": "/blog/rust-in-production" } }),
        ),
        infolist(
            "dates, numbers and money, with a prefix, a suffix and an alignment",
            Infolist::<Post>::new().components((
                TextEntry::new(Post::published_at).date_time(),
                TextEntry::new(Post::embargo_on).date(),
                TextEntry::new(Post::created_at).since(),
                TextEntry::new(Post::updated_at).time(),
                TextEntry::new(Post::reading_time)
                    .numeric(0)
                    .suffix(" min")
                    .alignment(Alignment::End),
                TextEntry::new(Post::fee).money("USD"),
                TextEntry::new(Post::id).prefix("#"),
            )),
            json!({
                "published_at": "2026-11-02T09:30:00Z",
                "embargo_on": "2026-11-01",
                "created_at": "2026-10-30T12:00:00Z",
                "updated_at": "2026-11-03T16:45:00Z",
                "reading_time": 7,
                "fee": 1250.5,
                "id": 1,
            }),
            vec![text("Published at"), text("Embargo on"), text("$1,250.50"), text("#1")],
        ),
        infolist(
            "a list, a bulleted list and a list cut short",
            Infolist::<Post>::new().components((
                TextEntry::new(Post::tags).list(),
                TextEntry::new(Post::channels).bulleted(),
                TextEntry::new(Post::gallery).list().limit_list(1),
            )),
            json!({
                "tags": ["rust", "ops"],
                "channels": ["web", "newsletter"],
                "gallery": ["/storage/a.jpg", "/storage/b.jpg"],
            }),
            vec![text("rust"), text("ops"), text("web"), text("newsletter")],
        ),
        infolist(
            "a related record's attribute and a computed state",
            Infolist::with_relations([EntryRelation::column(author, Staff::name, "author__name", no_author)])
                .components((
                    TextEntry::relationship(author, Staff::name).label("Author"),
                    TextEntry::computed("words", |_: &Post| 1200).label("Words").numeric(0),
                )),
            json!({ "author__name": "Ada Lovelace", "words": 1200 }),
            vec![text("Author"), text("Ada Lovelace"), text("Words")],
        ),
    ]
}

fn icon_entry() -> Vec<Value> {
    vec![infolist(
        "a yes or no icon, and icons and colors by value",
        Infolist::<Post>::new().components((
            IconEntry::new(Post::published).boolean(),
            IconEntry::new(Post::featured)
                .true_icon(Icon::Star)
                .false_icon(Icon::StarOff)
                .true_color(Color::Warning)
                .false_color(Color::Gray),
            IconEntry::new(Post::status)
                .icons([
                    ("draft".to_owned(), Icon::Pencil),
                    ("published".to_owned(), Icon::Check),
                ])
                .colors([("published".to_owned(), Color::Success)]),
        )),
        json!({ "published": true, "featured": false, "status": "published" }),
        vec![text("Published"), text("Featured"), text("Status")],
    )]
}

fn image_entry() -> Vec<Value> {
    vec![infolist(
        "an image with its text alternative, and stacked decorative images",
        Infolist::<Post>::new().components((
            ImageEntry::new(Post::cover).alt("The post's cover").size(160),
            ImageEntry::new(Post::gallery)
                .decorative()
                .circular()
                .stacked()
                .limit(2),
        )),
        json!({
            "cover": "/storage/covers/rust.jpg",
            "gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"],
        }),
        vec![role("img", "The post's cover"), text("Gallery")],
    )]
}

fn key_value_entry() -> Vec<Value> {
    vec![infolist(
        "pairs with their labels",
        Infolist::<Post>::new().components((KeyValueEntry::new(Post::sources)
            .key_label("Outlet")
            .value_label("Link"),)),
        json!({ "sources": { "Rust blog": "https://blog.rust-lang.org" } }),
        vec![
            text("Outlet"),
            text("Link"),
            text("Rust blog"),
            text("https://blog.rust-lang.org"),
        ],
    )]
}

fn repeatable_entry() -> Vec<Value> {
    let talk = |title: &str, speaker: &str| schema::EntryStates {
        values: json!({ "title": title, "speaker": speaker })
            .as_object()
            .unwrap()
            .clone(),
        urls: BTreeMap::new(),
    };
    vec![infolist(
        "a meetup's talks, each in a grid",
        Infolist::with_relations([EntryRelation::records(agenda, "agenda", no_talks)]).components((
            RepeatableEntry::relationship(agenda)
                .label("Agenda")
                .grid(2)
                .columns(2)
                .schema((TextEntry::new(Talk::title), TextEntry::new(Talk::speaker))),
        )),
        json!({ "agenda": [
            talk("Rust in production", "Ada Lovelace"),
            talk("Async traits", "Grace Hopper"),
        ] }),
        vec![text("Agenda"), text("Rust in production"), text("Grace Hopper")],
    )]
}

fn entry_presentation() -> Vec<Value> {
    vec![
        infolist(
            "rendered rich text, a headline, a monospace slug with an icon after it, a cut excerpt, split keywords, an \
             expandable list and dates in a zone",
            Infolist::<Post>::new().components((
                TextEntry::new(Post::content).html().column_span_full(),
                TextEntry::new(Post::title)
                    .size(TextSize::Large)
                    .weight(FontWeight::SemiBold),
                TextEntry::new(Post::slug)
                    .font_family(FontFamily::Mono)
                    .icon(Icon::Link)
                    .icon_color(Color::Primary)
                    .icon_position(IconPosition::After)
                    .without_wrap(),
                TextEntry::new(Post::excerpt).words(4),
                TextEntry::new(Post::keywords).separator(",").badge(),
                TextEntry::new(Post::tags)
                    .badge()
                    .limit_list(1)
                    .expandable_limited_list(),
                TextEntry::new(Post::published_at)
                    .since()
                    .date_time_tooltip()
                    .timezone("Asia/Ho_Chi_Minh"),
                TextEntry::new(Post::created_at)
                    .date_time()
                    .date_style(DateStyle::Long)
                    .time_style(DateStyle::Short),
            )),
            json!({
                "content": "<p>A <strong>year</strong> of Rust services.</p>",
                "title": "Rust in production",
                "slug": "rust-in-production",
                "excerpt": "What a year of Rust services taught us.",
                "keywords": "rust,ops",
                "tags": ["rust", "ops", "async"],
                "published_at": "2026-11-02T09:30:00Z",
                "created_at": "2026-10-30T12:00:00Z",
            }),
            vec![
                text("year"),
                text("Rust in production"),
                text("rust-in-production"),
                text("ops"),
                text("Published at"),
            ],
        ),
        infolist(
            "a color with its copy button, and code",
            Infolist::<Post>::new().components((
                ColorEntry::new(Post::accent_color).copyable(),
                CodeEntry::new(Post::schema_markup).language(Language::Json),
            )),
            json!({
                "accent_color": "#2563eb",
                "schema_markup": { "@type": "Article", "headline": "Rust in production" },
            }),
            vec![
                text("#2563eb"),
                json!({ "role": "button", "name": { "message": "table.copy", "replace": { "label": "Accent color" } } }),
                text("Schema markup"),
            ],
        ),
        infolist(
            "icons named by their values' labels, beside them or alone",
            Infolist::<Post>::new().components((
                IconEntry::new(Post::status)
                    .icons([
                        ("draft".to_owned(), Icon::Pencil),
                        ("published".to_owned(), Icon::Check),
                    ])
                    .labels([("draft".to_owned(), "Draft"), ("published".to_owned(), "Published")])
                    .size(IconSize::Medium),
                IconEntry::new(Post::featured)
                    .boolean()
                    .labels([(true, "Featured"), (false, "Not featured")])
                    .icon_only(),
            )),
            json!({ "status": "published", "featured": true }),
            vec![text("Published"), role("img", "Featured")],
        ),
        infolist(
            "square images, stacked with a ring and an overlap, that wrap",
            Infolist::<Post>::new().components((ImageEntry::new(Post::gallery)
                .decorative()
                .square()
                .image_width(64)
                .size(64)
                .stacked()
                .ring(4)
                .overlap(12)
                .wrap(),)),
            json!({ "gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"] }),
            vec![text("Gallery")],
        ),
        infolist(
            "a list column's items as the rows of a table, without a container",
            Infolist::<Post>::new().components((RepeatableEntry::new(Post::credits)
                .schema((TextEntry::new(Credit::name), TextEntry::new(Credit::role)))
                .table([
                    TableColumn::new("Name").width("12rem"),
                    TableColumn::new("Role").alignment(Alignment::End),
                ])
                .without_container(),)),
            json!({ "credits": [
                { "values": { "name": "Ada Lovelace", "role": "Editing" }, "urls": {} },
                { "values": { "name": "Grace Hopper", "role": "Photography" }, "urls": {} },
            ] }),
            vec![
                role("columnheader", "Name"),
                role("columnheader", "Role"),
                text("Ada Lovelace"),
                text("Photography"),
            ],
        ),
    ]
}

fn infolist_section_actions() -> Vec<Value> {
    let infolist = Infolist::<Post>::new().components((Section::new("Publishing")
        .header_actions(
            InfolistActions::new().add::<Feature>().add_url(
                UrlAction::new("View on the blog")
                    .url_with(|_: &Post| Some("https://forge.example/rust".to_owned()))
                    .open_url_in_new_tab(),
            ),
        )
        .schema((TextEntry::new(Post::title),)),));
    let actions = Actions::<Posts>::new().add::<Feature>();
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let access = runtime
        .block_on(infolist.access_on::<Posts>(&Editor, &Post, &[&actions], None))
        .unwrap();
    vec![json!({
        "name": "a record action and a URL action in a section's header",
        "infolist": infolist.to_schema_for(&access),
        "record": { "title": "Rust in production" },
        "expect": [role("heading", "Publishing"), text("Rust in production")],
    })]
}

fn infolist_layouts() -> Vec<Value> {
    vec![infolist(
        "entries in sections, a lazy section, a fieldset, a grid, a group and tabs",
        Infolist::<Post>::new().components((
            Section::new("Details").schema((TextEntry::new(Post::title),)),
            Section::new("Activity")
                .lazy()
                .schema((TextEntry::computed("comments", |_: &Post| 3).label("Comments"),)),
            halogen::form::Fieldset::new("Money").schema((TextEntry::new(Post::fee).money("USD"),)),
            Grid::new()
                .columns(2)
                .schema((TextEntry::new(Post::slug), TextEntry::new(Post::status))),
            Group::new().schema((TextEntry::new(Post::keywords),)),
            Tabs::new().tab(Tab::new("Search").schema((TextEntry::new(Post::excerpt),))),
        )),
        json!({
            "title": "Rust in production",
            "fee": 1250.5,
            "slug": "rust-in-production",
            "status": "published",
            "keywords": "rust",
            "excerpt": "A year of Rust.",
        }),
        vec![
            role("heading", "Details"),
            role("heading", "Activity"),
            role("group", "Money"),
            role("tab", "Search"),
            text("Rust in production"),
        ],
    )]
}

fn text_column() -> Vec<Value> {
    vec![
        list(
            "sortable and searchable text, a badge, dates, money and a description",
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title)
                        .sortable()
                        .searchable()
                        .description(Post::excerpt)
                        .wrap()
                        .line_clamp(2),
                    TextColumn::new(Post::status)
                        .badge()
                        .colors([
                            ("draft".to_owned(), Color::Gray),
                            ("published".to_owned(), Color::Success),
                        ])
                        .labels([("published".to_owned(), "Live")]),
                    TextColumn::new(Post::published_at)
                        .date_time()
                        .sortable()
                        .placeholder("Not yet"),
                    TextColumn::new(Post::created_at).since(),
                    TextColumn::new(Post::embargo_on).date(),
                    TextColumn::new(Post::fee).money("USD").alignment(Alignment::End),
                    TextColumn::new(Post::reading_time).numeric(0).suffix(" min"),
                ))
                .to_schema(),
            posts(),
            vec![
                role("columnheader", "Title"),
                text("Rust in production"),
                text("Live"),
                text("Not yet"),
                text("$1,250.50"),
                text("7 min"),
            ],
        ),
        list(
            "a list, an icon, a tooltip, a copy button, a default and a computed state",
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::tags).list().limit_list(1),
                    TextColumn::new(Post::slug)
                        .icon(Icon::Link)
                        .copyable()
                        .tooltip("The post's URL")
                        .color(Color::Primary)
                        .limit(20),
                    TextColumn::new(Post::status)
                        .default("draft".to_owned())
                        .prefix("Status: "),
                    TextColumn::computed("words", |_: &Post| 1200).label("Words").numeric(0),
                ))
                .to_schema(),
            posts(),
            vec![
                role("columnheader", "Tags"),
                role("columnheader", "Words"),
                text("rust"),
            ],
        ),
        list(
            "a related record's attribute, a count and a sum",
            Table::<Post>::with_relation_keys([
                RelationKey::new(author, RelationValue::Column("name"), "author__name"),
                RelationKey::new(author, RelationValue::Count, "author_count"),
                RelationKey::new(author, RelationValue::Sum("id"), "author_sum_id"),
            ])
            .columns((
                TextColumn::relationship(author, Staff::name)
                    .label("Author")
                    .sortable()
                    .searchable(),
                TextColumn::count(author).label("Authors"),
                TextColumn::sum(author, Staff::id).label("Author ids"),
            ))
            .to_schema(),
            json!([{ "id": 1, "title": "Rust in production", "author__name": "Ada Lovelace", "author_count": 1, "author_sum_id": 3 }]),
            vec![role("columnheader", "Author"), text("Ada Lovelace")],
        ),
        clicking(
            list(
                "columns that the user toggles, a width, a breakpoint and a header tooltip",
                Table::<Post>::new()
                    .columns((
                        TextColumn::new(Post::title).toggleable().width("40%"),
                        TextColumn::new(Post::slug).toggleable_hidden_by_default(),
                        TextColumn::new(Post::status)
                            .visible_from(ContainerSize::Xl3)
                            .header_tooltip("Where the post is in its review"),
                    ))
                    .to_schema(),
                posts(),
                vec![
                    role("columnheader", "Title"),
                    role_named("button", "table.columns"),
                    text("Rust in production"),
                ],
            ),
            role_named("button", "table.view"),
        ),
    ]
}

fn icon_column() -> Vec<Value> {
    vec![list(
        "a yes or no icon, and icons and colors by value",
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title),
                IconColumn::new(Post::published).boolean().sortable(),
                IconColumn::new(Post::featured)
                    .true_icon(Icon::Star)
                    .false_color(Color::Gray),
                IconColumn::new(Post::status)
                    .icons([
                        ("draft".to_owned(), Icon::Pencil),
                        ("published".to_owned(), Icon::Check),
                    ])
                    .colors([("published".to_owned(), Color::Success)]),
            ))
            .to_schema(),
        posts(),
        vec![
            role("columnheader", "Published"),
            role("columnheader", "Featured"),
            role("columnheader", "Status"),
        ],
    )]
}

fn icon_column_labels() -> Vec<Value> {
    vec![list(
        "labels beside a yes or no icon, and labels on hover and focus of icons by value",
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title),
                IconColumn::new(Post::published)
                    .boolean()
                    .labels([(true, "Live"), (false, "Not live")]),
                IconColumn::new(Post::status)
                    .icons([
                        ("draft".to_owned(), Icon::Pencil),
                        ("published".to_owned(), Icon::Check),
                    ])
                    .labels([("draft".to_owned(), "Draft"), ("published".to_owned(), "Published")])
                    .icon_only(),
            ))
            .to_schema(),
        posts(),
        vec![
            role("columnheader", "Published"),
            role("columnheader", "Status"),
            text("Not live"),
            role("img", "Draft"),
        ],
    )]
}

fn column_details() -> Vec<Value> {
    vec![
        list(
            "an exists icon, a boolean as yes or no, and each row's link named by the record's title",
            Table::<Post>::with_relation_keys([RelationKey::new(author, RelationValue::Exists, "author_exists")])
                .columns((
                    TextColumn::new(Post::id).label("ID"),
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::featured),
                    IconColumn::exists(author).label("Credited"),
                ))
                .to_schema(),
            json!([
                { "id": 1, "title": "Rust in production", "featured": true, "author_exists": true },
                { "id": 2, "title": "Draft: async traits", "featured": false, "author_exists": false },
            ]),
            vec![
                role("link", "Rust in production"),
                role("link", "Draft: async traits"),
                text("No"),
                role_named("img", "values.true"),
                role_named("img", "values.false"),
            ],
        ),
        clicking(
            list(
                "a header tooltip that a press opens",
                Table::<Post>::new()
                    .columns((
                        TextColumn::new(Post::title),
                        TextColumn::new(Post::status).header_tooltip("Where the post is in its review"),
                    ))
                    .to_schema(),
                posts(),
                vec![role("tooltip", "Where the post is in its review")],
            ),
            role("button", "Where the post is in its review"),
        ),
    ]
}

fn image_column() -> Vec<Value> {
    vec![list(
        "an image with its text alternative, and stacked decorative images",
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title),
                ImageColumn::new(Post::cover).alt("Cover").circular().image_height(40),
                ImageColumn::new(Post::gallery).decorative().stacked().limit(2),
            ))
            .to_schema(),
        json!([
            { "id": 1, "title": "Rust in production", "cover": "/storage/covers/rust.jpg", "gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"] },
        ]),
        vec![
            role("columnheader", "Cover"),
            role("img", "Cover"),
            role("columnheader", "Gallery"),
        ],
    )]
}

fn column_presentation() -> Vec<Value> {
    let rendered = |table: Table<Post>, records: Value| {
        let mut page = json!({ "data": records });
        table.render_values(&mut page);
        list("", table.to_schema(), page["data"].take(), vec![])
    };
    let named = |mut case: Value, name: &str, expect: Vec<Value>| {
        case["name"] = json!(name);
        case["expect"] = Value::Array(expect);
        case
    };
    vec![
        named(
            rendered(
                Table::<Post>::new().columns((
                    TextColumn::new(Post::title)
                        .weight(FontWeight::Bold)
                        .size(TextSize::Large),
                    TextColumn::new(Post::slug).font_family(FontFamily::Mono),
                    TextColumn::new(Post::content).markdown().line_clamp(2),
                    TextColumn::new(Post::excerpt).words(3),
                    TextColumn::new(Post::created_at).since().date_time_tooltip(),
                    TextColumn::new(Post::published_at)
                        .date_time()
                        .date_style(DateStyle::Long)
                        .timezone("America/New_York"),
                    TextColumn::new(Post::tags)
                        .bulleted()
                        .limit_list(1)
                        .expandable_limited_list(),
                    TextColumn::new(Post::keywords).separator(",").badge(),
                    TextColumn::computed("fee_cents", |_: &Post| 125_050)
                        .label("Fee")
                        .money("USD")
                        .divide_by(100),
                    TextColumn::computed("views", |_: &Post| 1_250_000)
                        .label("Views")
                        .compact()
                        .locale("en-US"),
                )),
                json!([{
                    "id": 1,
                    "title": "Rust in production",
                    "slug": "rust-in-production",
                    "content": "**Fast** builds <script>alert(1)</script>",
                    "excerpt": "What a year of Rust services taught us.",
                    "created_at": "2026-10-30T12:00:00Z",
                    "published_at": "2026-11-02T09:30:00Z",
                    "tags": ["rust", "ops"],
                    "keywords": "rust, ops",
                    "fee_cents": 125_050,
                    "views": 1_250_000,
                }]),
            ),
            "Markdown, cut words, type, a date on hover, bullets that expand, a separator, and divided and short numbers",
            vec![
                text("Fast"),
                text("What a year…"),
                text("ops"),
                text("$1,250.50"),
                text("1.3M"),
                text("rust"),
            ],
        ),
        named(
            rendered(
                Table::<Post>::new().columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::status).badge(),
                    IconColumn::new(Post::featured).boolean(),
                )),
                json!([{
                    "id": 1,
                    "title": "Rust in production",
                    "status": "published",
                    "featured": true,
                    schema::CELL_STATES: {
                        "status": { "color": "danger", "description": "Two seats left" },
                        "featured": { "icon": "pin", "tooltip": "Pinned to the front page" },
                    },
                }]),
            ),
            "a tooltip, a color, an icon and a description that each row's closures give its cells",
            vec![
                text("Two seats left"),
                text("published"),
                role_named("img", "values.true"),
            ],
        ),
        named(
            rendered(
                Table::<Post>::new().columns((
                    TextColumn::new(Post::title),
                    IconColumn::list(Post::channels)
                        .icons([("email".to_owned(), Icon::Mail), ("web".to_owned(), Icon::Globe)])
                        .size(IconSize::Large)
                        .wrap(),
                    ImageColumn::new(Post::gallery)
                        .decorative()
                        .square()
                        .image_width(32)
                        .stacked()
                        .ring(3)
                        .overlap(12)
                        .limit(2)
                        .wrap(),
                    ColorColumn::new(Post::accent_color).copyable(),
                )),
                json!([{
                    "id": 1,
                    "title": "Rust in production",
                    "channels": ["email", "web"],
                    "gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"],
                    "accent_color": "#2563eb",
                }]),
            ),
            "a list of icons, square stacked images with their rings, and a color that copies",
            vec![
                role("img", "email"),
                role("img", "web"),
                text("#2563eb"),
                json!({ "role": "button", "name": { "message": "table.copy", "replace": { "label": "Accent color" } } }),
            ],
        ),
    ]
}

fn filters() -> Vec<Value> {
    vec![
        list(
            "ternary, select, date and query filters above the table",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((
                    TernaryFilter::new(Post::published)
                        .placeholder("Any")
                        .true_label("Published")
                        .false_label("Drafts"),
                    SelectFilter::new(Post::status)
                        .options([("draft", "Draft"), ("published", "Published")])
                        .multiple()
                        .default("draft"),
                    DateFilter::new(Post::published_at),
                    QueryFilter::new("long_reads").label("Long reads").toggle(),
                ))
                .filters_layout(FiltersLayout::AboveContent)
                .to_schema(),
            posts(),
            vec![
                role("combobox", "Published"),
                role("combobox", "Status"),
                role("group", "Published at"),
                role("switch", "Long reads"),
            ],
        ),
        list(
            "a relationship filter with an empty option, in a dropdown",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((
                    SelectFilter::relationship(author, Staff::name)
                        .label("Author")
                        .searchable()
                        .preload()
                        .has_empty_option()
                        .empty_option_label("Nobody"),
                    TernaryFilter::new(Post::featured).default(true),
                ))
                .filters_layout(FiltersLayout::Dropdown)
                .to_schema(),
            posts(),
            vec![role_named("button", "table.filters.label")],
        ),
    ]
}

fn filter_layouts() -> Vec<Value> {
    let filters = || {
        (
            SelectFilter::new(Post::status)
                .options([("draft", "Draft"), ("published", "Published")])
                .multiple(),
            DateFilter::new(Post::published_at).time(),
        )
    };
    vec![
        list(
            "filters above the table in three columns, one taking times",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters(filters())
                .filters_layout(FiltersLayout::AboveContent)
                .filters_form_columns(3)
                .to_schema(),
            posts(),
            vec![
                role_named("group", "table.filters.label"),
                role("combobox", "Status"),
                role("group", "Published at"),
            ],
        ),
        list(
            "a dropdown of filters in two columns",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters(filters())
                .filters_layout(FiltersLayout::Dropdown)
                .filters_form_columns(2)
                .to_schema(),
            posts(),
            vec![role_named("button", "table.filters.label")],
        ),
    ]
}

fn filter_forms() -> Vec<Value> {
    let status = || {
        SelectFilter::new(Post::status)
            .options([("draft", "Draft"), ("published", "Published")])
            .always_visible()
    };
    vec![
        list(
            "a query builder in a collapsible sidebar, in a section, that waits for Apply",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((
                    status(),
                    TernaryFilter::new(Post::featured),
                    QueryBuilder::new().label("Segment").always_visible().constraints((
                        TextConstraint::new(Post::title),
                        SelectConstraint::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
                    )),
                ))
                .filters_layout(FiltersLayout::BeforeContentCollapsible)
                .defer_filters()
                .filters_form_schema((FiltersSection::new("Rules")
                    .description("Posts that match every rule.")
                    .collapsible()
                    .filters(["builder"]),))
                .to_schema(),
            posts(),
            vec![
                role_named("complementary", "table.filters.label"),
                role_named("button", "table.filters.hide"),
                role("combobox", "Status"),
                role_named("button", "table.filters.add"),
                role("button", "Rules"),
                role_named("button", "table.filters.query_builder.add_rule"),
                role_named("button", "table.filters.apply"),
            ],
        ),
        list(
            "a custom filter's form in a grid of its own, below the table",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((
                    TernaryFilter::new(Post::featured),
                    QueryFilter::new("reading_time")
                        .label("Reading time")
                        .schema(|form: Form<ReadingTime>| {
                            form.columns(2).components((
                                TextInput::new(ReadingTime::min).label("From").integer(),
                                TextInput::new(ReadingTime::max).label("To").integer(),
                            ))
                        }),
                ))
                .filters_layout(FiltersLayout::BelowContent)
                .filters_form_schema((FiltersGrid::new(1).filters(["reading_time"]),))
                .to_schema(),
            posts(),
            vec![
                role_named("group", "table.filters.label"),
                role("group", "Reading time"),
                role("spinbutton", "From"),
                role("spinbutton", "To"),
            ],
        ),
        list(
            "filters in a modal of their own width",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((status(), TernaryFilter::new(Post::featured)))
                .filters_layout(FiltersLayout::Modal)
                .filters_form_width(Width::ExtraLarge)
                .filters_form_max_height("24rem")
                .to_schema(),
            posts(),
            vec![role_named("button", "table.filters.label")],
        ),
    ]
}

fn tables() -> Vec<Value> {
    vec![
        list(
            "tabs with badges, a default sort, page sizes and a poll",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title).sortable(), TextColumn::new(Post::status)))
                .searchable([Post::title])
                .tabs([
                    halogen::table::Tab::new("all").label("All"),
                    halogen::table::Tab::new("drafts")
                        .label("Drafts")
                        .icon(Icon::Pencil)
                        .filter(Post::status, "draft".to_owned())
                        .badge_count(),
                ])
                .default_sort(Post::title, halogen::table::SortDirection::Desc)
                .poll(std::time::Duration::from_secs(30))
                .to_schema(),
            posts(),
            vec![
                role("tab", "All"),
                role("tab", "Drafts"),
                role_named("textbox", "table.search"),
                role("columnheader", "Title"),
            ],
        ),
        list(
            "an empty list with its own heading, description and icon",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .empty_state_heading("No posts yet")
                .empty_state_description("Write the first one.")
                .empty_state_icon(Icon::FileText)
                .to_schema(),
            json!([]),
            vec![text("No posts yet"), text("Write the first one.")],
        ),
        list(
            "a list that refreshes as records change, exports and imports",
            {
                let form = Form::<Post>::new().components((TextInput::new(Post::title), TextInput::new(Post::excerpt)));
                let import = ImportAction::<Post>::new()
                    .columns([
                        ImportColumn::new(Post::title).required_mapping(),
                        ImportColumn::new(Post::excerpt).label("Summary"),
                    ])
                    .max_rows(1000);
                let mut table = Table::<Post>::new()
                    .columns((TextColumn::new(Post::title),))
                    .to_schema();
                // The resource sets these beside its table, as `#[halogen::resource]` does; no builder sets the
                // reserved `live` yet.
                table.toolbar_actions = BulkActions::<Posts>::new().add_import().add_export().to_schema();
                table.importer = Some(import.to_schema(&form));
                table.live = Some(schema::Live { auto: false });
                table
            },
            posts(),
            vec![
                role_named("button", "table.export"),
                role_named("button", "table.import"),
            ],
        ),
    ]
}

fn record_actions() -> Vec<Value> {
    let table = |actions: Actions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.record_actions = actions.to_schema();
        table
    };
    let first = || json!([posts()[0].clone()]);
    vec![
        clicking(
            list(
                "the built-in edit, view and delete",
                table(
                    Actions::new()
                        .add::<ViewAction>()
                        .add::<EditAction>()
                        .add::<DeleteAction>(),
                ),
                first(),
                vec![
                    role_named("menuitem", "actions.view"),
                    role_named("menuitem", "actions.edit"),
                    role_named("menuitem", "actions.delete"),
                ],
            ),
            role_named("button", "table.actions.open"),
        ),
        clicking_through(
            list(
                "the built-in delete's confirmation",
                table(Actions::new().add::<DeleteAction>()),
                first(),
                vec![any("alertdialog")],
            ),
            vec![
                role_named("button", "table.actions.open"),
                role_named("menuitem", "actions.delete"),
            ],
        ),
        clicking_through(
            list(
                "the built-in view in a modal",
                table(Actions::new().add_with::<ViewAction>(|definition| definition.in_modal())),
                first(),
                vec![any("dialog")],
            ),
            vec![
                role_named("button", "table.actions.open"),
                role_named("menuitem", "actions.view"),
            ],
        ),
        clicking(
            list(
                "a link, a button and an icon button, with colors, icons and a tooltip",
                table(
                    Actions::new().add::<Feature>().add::<Pin>().add::<Archive>().add_url(
                        UrlAction::new("View on the blog")
                            .url_with(|_: &Post| Some("https://forge.example/rust".to_owned()))
                            .open_url_in_new_tab(),
                    ),
                ),
                first(),
                vec![
                    role("menuitem", "Pin"),
                    role("menuitem", "Archive"),
                    role("menuitem", "View on the blog"),
                ],
            ),
            role_named("button", "table.actions.open"),
        ),
        clicking(
            list(
                "a confirmation with its own heading, description, button and icon, and a field",
                table(Actions::new().add::<Publish>()),
                first(),
                vec![
                    role("dialog", "Publish the post"),
                    text("Readers see it at once."),
                    role("button", "Publish now"),
                    label("Publish at"),
                ],
            ),
            role("button", "Publish"),
        ),
        clicking(
            list(
                "a slide-over with a required field",
                table(Actions::new().add::<HandOver>()),
                first(),
                vec![any("dialog"), role("textbox", "Reason")],
            ),
            role("button", "Hand over"),
        ),
        clicking(
            list(
                "a group of actions in a menu",
                table(
                    Actions::new().group(
                        ActionGroup::new()
                            .add::<Unpublish>()
                            .add::<Duplicate>()
                            .add_url(UrlAction::new("Preview").url_with(|_: &Post| Some("/preview/1".to_owned()))),
                    ),
                ),
                first(),
                vec![
                    role("menuitem", "Unpublish"),
                    role("menuitem", "Duplicate"),
                    role("menuitem", "Preview"),
                ],
            ),
            role_named("button", "table.actions.open"),
        ),
    ]
}

fn action_presentation() -> Vec<Value> {
    let table = |actions: Actions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.record_actions = actions.to_schema();
        table
    };
    let first = || json!([posts()[0].clone()]);
    vec![
        clicking(
            list(
                "a badge, an outlined large button with its icon after its label, a label from md up and a count badge",
                table(
                    Actions::new()
                        .add_with::<Feature>(|definition| definition.badge().color(Color::Info))
                        .add_with::<Pin>(|definition| {
                            definition
                                .outlined()
                                .size(ActionSize::Large)
                                .icon_position(IconPosition::After)
                        })
                        .add_with::<Archive>(|definition| definition.button().labeled_from(ContainerSize::Lg))
                        .add_with::<Duplicate>(|definition| {
                            definition.count_badge(Badge::new(3).color(Color::Warning))
                        }),
                ),
                first(),
                vec![role("menuitem", "Pin"), role("menuitem", "Archive"), text("3")],
            ),
            role_named("button", "table.actions.open"),
        ),
        clicking(
            list(
                "a menu with a labelled section, placed above its trigger, narrow and short",
                table(
                    Actions::new().group(
                        ActionGroup::new()
                            .add::<Duplicate>()
                            .group(ActionGroup::new().label("Danger zone").add::<Unpublish>())
                            .dropdown_placement(DropdownPlacement::TopStart)
                            .dropdown_width(Width::Small)
                            .max_height(240),
                    ),
                ),
                first(),
                vec![
                    role("menuitem", "Duplicate"),
                    text("Danger zone"),
                    role("menuitem", "Unpublish"),
                ],
            ),
            role_named("button", "table.actions.open"),
        ),
        list(
            "a button group",
            table(Actions::new().group(ActionGroup::new().button_group().add::<Pin>().add::<Archive>())),
            first(),
            vec![any("group"), role("button", "Pin"), role("button", "Archive")],
        ),
    ]
}

fn toolbar_actions() -> Vec<Value> {
    let table = |actions: BulkActions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.toolbar_actions = actions.to_schema();
        table
    };
    vec![
        clicking(
            list(
                "the built-in delete and actions of the host, once a row is selected",
                table(BulkActions::new().add::<PublishSelected>().add::<DeleteBulkAction>()),
                posts(),
                vec![
                    role("button", "Publish selected"),
                    role_named("button", "table.selection.delete"),
                ],
            ),
            role_named("checkbox", "table.selection.select_row"),
        ),
        clicking(
            list(
                "a group of bulk actions",
                table(
                    BulkActions::new().group(BulkActionGroup::new().add::<ArchiveSelected>().add::<FeatureSelected>()),
                ),
                posts(),
                vec![role("button", "Archive selected"), role("button", "Feature selected")],
            ),
            role_named("checkbox", "table.selection.select_row"),
        ),
    ]
}

fn optimistic_actions() -> Vec<Value> {
    let mut table = Table::<Post>::new()
        .columns((TextColumn::new(Post::title),))
        .to_schema();
    table.toolbar_actions = BulkActions::<Posts>::new().add::<DraftSelected>().to_schema();
    vec![clicking(
        list(
            "a bulk action whose selected rows show its outcome at once",
            table,
            posts(),
            vec![role("button", "Return to draft")],
        ),
        role_named("checkbox", "table.selection.select_row"),
    )]
}

fn table_layout() -> Vec<Value> {
    let table =
        || Table::<Post>::new().columns((TextColumn::new(Post::title), TextColumn::new(Post::status).toggleable()));
    vec![
        clicking(
            list(
                "a selectable list without bulk actions, comfortable, which forgets its query",
                table()
                    .selectable()
                    .density(TableDensity::Comfortable)
                    .without_query_persistence()
                    .to_schema(),
                posts(),
                vec![
                    role_named("checkbox", "table.selection.select_page"),
                    role_named("button", "table.columns"),
                ],
            ),
            role_named("button", "table.view"),
        ),
        clicking_through(
            list(
                "a column manager in a modal of two columns",
                table()
                    .column_manager_layout(ColumnManagerLayout::Modal)
                    .column_manager_columns(2)
                    .to_schema(),
                posts(),
                vec![any("dialog"), role_named("button", "table.layout.apply")],
            ),
            vec![
                role_named("button", "table.view"),
                role_named("button", "table.columns"),
            ],
        ),
        list(
            "a list without a column to toggle, which shows no column manager",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .to_schema(),
            posts(),
            vec![role("columnheader", "Title")],
        ),
    ]
}

fn table_lazy_loaded() -> Vec<Value> {
    vec![list(
        "a list that loads its records after its page",
        Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .lazy_loaded()
            .to_schema(),
        posts(),
        vec![role("columnheader", "Title")],
    )]
}

/// `case` on page `page` of `total` posts, ten to a page, as the paginator of a numbered page sends it, which the
/// scene's records fill.
fn on_page(case: Value, page: u64, total: u64) -> Value {
    let mut paginator =
        serde_json::to_value(Paginator::new(posts().as_array().unwrap().clone(), total, 10, page)).unwrap();
    paginator.as_object_mut().unwrap().remove("data");
    with_props(case, json!({ "paginator": paginator }))
}

fn table_pagination() -> Vec<Value> {
    let bulk = |table: Table<Post>| {
        let mut table = table.columns((TextColumn::new(Post::title),)).to_schema();
        table.toolbar_actions = BulkActions::<Posts>::new().add::<PublishSelected>().to_schema();
        table
    };
    vec![
        on_page(
            list(
                "links to the first and last pages, and a field that goes to a typed page",
                Table::<Post>::new()
                    .columns((TextColumn::new(Post::title),))
                    .extreme_pagination_links()
                    .to_schema(),
                posts(),
                vec![
                    role_named("button", "table.pagination.first"),
                    role_named("button", "table.pagination.last"),
                    role_named("spinbutton", "table.pagination.jump"),
                ],
            ),
            15,
            300,
        ),
        clicking(
            list(
                "a page size of every record a selection holds",
                Table::<Post>::new()
                    .columns((TextColumn::new(Post::title),))
                    .paginated([10, 25])
                    .all_pagination_page_option()
                    .to_schema(),
                posts(),
                vec![role_named("option", "table.pagination.all")],
            ),
            role_named("combobox", "table.pagination.per_page"),
        ),
        on_page(
            clicking_through(
                list(
                    "every matching record selected but one",
                    bulk(Table::new()),
                    posts(),
                    vec![json!({
                        "text": { "message": "table.selection.all_matching_except", "replace": { "count": "119", "records": "120 posts" } }
                    })],
                ),
                vec![
                    role_named("checkbox", "table.selection.select_page"),
                    json!({ "role": "button", "name": { "message": "table.selection.select_all", "replace": { "records": "120 posts" } } }),
                    role_named("checkbox", "table.selection.select_row"),
                ],
            ),
            1,
            120,
        ),
    ]
}

fn reordering() -> Vec<Value> {
    let table = || {
        Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .without_pagination()
            .default_sort(Post::position, halogen::table::SortDirection::Asc)
            .reorderable(Post::position)
            .to_schema()
    };
    vec![
        list(
            "a list whose records the user puts in order, by the button that lets them",
            table(),
            posts(),
            vec![
                role_named("button", "table.reorder.enable"),
                role("columnheader", "Title"),
            ],
        ),
        clicking(
            list(
                "the rows that move by their handles, which the button turns on",
                table(),
                posts(),
                vec![
                    role_named("button", "table.reorder.disable"),
                    role_named_with(
                        "button",
                        "forms.fields.sortable.handle",
                        json!({ "label": "Rust in production" }),
                    ),
                ],
            ),
            role_named("button", "table.reorder.enable"),
        ),
    ]
}

fn custom_colors() -> Vec<Value> {
    const TEAL: Color = Color::custom("teal");
    vec![list(
        "text, a badge and an icon in a color that the panel registers",
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title).color(TEAL),
                TextColumn::new(Post::status)
                    .badge()
                    .colors([("draft".to_owned(), Color::Gray), ("published".to_owned(), TEAL)]),
                IconColumn::new(Post::featured).true_icon(Icon::Star).true_color(TEAL),
            ))
            .to_schema(),
        posts(),
        vec![
            role("columnheader", "Status"),
            role("columnheader", "Featured"),
            text("Rust in production"),
        ],
    )]
}

fn table_counts() -> Vec<Value> {
    let capped = |count: &str| {
        json!({
            "text": {
                "message": "table.pagination.capped_range",
                "replace": { "from": "1", "to": "2", "count": count },
            }
        })
    };
    let mut refine = on_page(
        list(
            "a search that finds more records than the list reads, which asks to be refined",
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title).searchable(),))
                .to_schema(),
            posts(),
            vec![capped("100"), json!({ "text": { "message": "table.search_capped" } })],
        ),
        1,
        100,
    );
    refine["props"]["searchCapped"] = json!(true);
    vec![
        on_page(
            list(
                "a total past the count limit, which reads as that many and more, on a page with no number of pages",
                Table::<Post>::new()
                    .columns((TextColumn::new(Post::title),))
                    .count_limit(100)
                    .to_schema(),
                posts(),
                vec![
                    capped("100"),
                    json!({ "text": { "message": "table.pagination.current_page", "replace": { "page": "1" } } }),
                ],
            ),
            1,
            101,
        ),
        refine,
    ]
}

fn editable_columns() -> Vec<Value> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            ToggleColumn::new(Post::featured)
                .on_icon(Icon::Star)
                .on_color(Color::Success),
            CheckboxColumn::new(Post::published).without_optimistic(),
            SelectColumn::new(Post::status)
                .options([("draft", "Draft"), ("published", "Published"), ("archived", "Archived")])
                .disabled_options_with(|value| value == "archived")
                .placeholder("No status"),
            SelectColumn::new(Post::author_id)
                .label("Author")
                .options([(3, "Ada"), (4, "Linus")])
                .searchable_options(),
            TextInputColumn::new(Post::reading_time).suffix("min").placeholder("0"),
            TextInputColumn::new(Post::fee)
                .step(0.01)
                .prefix("$")
                .suffix_icon(Icon::Tag)
                .suffix_icon_color(Color::Gray),
        ))
        .to_schema();
    vec![list(
        "a switch, a checkbox, a select with a disabled option, a searchable select, and number inputs with affixes",
        table,
        posts(),
        vec![
            role("switch", "Featured"),
            role("checkbox", "Published"),
            role("combobox", "Status"),
            role("button", "Author"),
            role("spinbutton", "Reading time"),
            role("spinbutton", "Fee"),
        ],
    )]
}

fn select_column_relationship() -> Vec<Value> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            SelectColumn::relationship(Post::author_id, Staff::name)
                .label("Author")
                .searchable_options(),
        ))
        .to_schema();
    let mut records = posts();
    for (record, label) in records
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(["Ada Lovelace", "Linus Torvalds"])
    {
        record[schema::CELL_STATES] = json!({ "author_id": { "label": label } });
    }
    vec![list(
        "a related record's select, which shows the title that each row carries and searches the records on the server",
        table,
        records,
        vec![role("button", "Author"), text("Ada Lovelace"), text("Linus Torvalds")],
    )]
}

fn cell_links() -> Vec<Value> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextColumn::new(Post::status)
                // The list runs the closure on the server; the row below carries its URL.
                .url_with(|_: &Post| None)
                .open_url_in_new_tab(),
        ))
        .to_schema();
    let mut records = posts();
    records[0][schema::CELL_STATES] = json!({ "status": { "url": "https://example.com/status/published" } });
    vec![list(
        "a status that links to its page on another site, in a new tab, where its row carries a URL",
        table,
        records,
        vec![role("link", "published"), text("draft")],
    )]
}

fn saved_views() -> Vec<Value> {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::title), TextColumn::new(Post::status).sortable()))
        .to_schema();
    vec![clicking_through(
        with_props(
            list(
                "a Views menu with the user's own default view and one that the team shares",
                table.clone(),
                posts(),
                vec![
                    role("menuitemradio", "Drafts to edit"),
                    role("menuitemradio", "This week's tutorials"),
                    role_named("menuitem", "table.views.save"),
                ],
            ),
            json!({
                "savedViews": {
                    "views": [
                        {
                            "id": "01JE0000000000000000000001",
                            "name": "Drafts to edit",
                            "state": { "query": "filter%5Bstatus%5D=draft", "layout": null },
                            "shared": false,
                            "isDefault": false,
                            "isOwn": true,
                        },
                        {
                            "id": "01JE0000000000000000000002",
                            "name": "This week's tutorials",
                            "state": { "query": "sort=-title", "layout": null },
                            "shared": true,
                            "isDefault": false,
                            "isOwn": false,
                        },
                    ],
                    "canShare": false,
                },
            }),
        ),
        vec![
            role_named("button", "table.view"),
            role_named("button", "table.views.label"),
        ],
    )]
}

fn table_chrome() -> Vec<Value> {
    let table = |position: RecordActionsPosition| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title), TextColumn::new(Post::status)))
            .record_actions_position(position)
            .to_schema();
        table.record_actions = Actions::<Posts>::new().add::<EditAction>().to_schema();
        table.toolbar_actions = BulkActions::<Posts>::new().add::<DeleteBulkAction>().to_schema();
        table
    };
    vec![
        clicking(
            list(
                "row actions before the checkboxes, with a row selected",
                table(RecordActionsPosition::BeforeCells),
                posts(),
                vec![
                    role_named("button", "table.selection.delete"),
                    role_named("button", "table.actions.open"),
                    role("columnheader", "Title"),
                ],
            ),
            role_named("checkbox", "table.selection.select_row"),
        ),
        list(
            "row actions between the checkboxes and the columns",
            table(RecordActionsPosition::BeforeColumns),
            posts(),
            vec![
                role_named("checkbox", "table.selection.select_page"),
                role_named("button", "table.actions.open"),
                role("columnheader", "Status"),
            ],
        ),
    ]
}

fn lazy_column_state() -> Vec<Value> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextColumn::computed("reach", |_: &Post| "Trending").lazy(),
        ))
        .to_schema();
    vec![with_props(
        list(
            "a lazy column's value, which the page's lazy states hold apart from the row, and a placeholder for a row that waits for its own",
            table,
            posts(),
            vec![role("columnheader", "Reach"), text("Trending")],
        ),
        json!({ "lazyStates": { "1": { "reach": "Trending" } } }),
    )]
}

fn summaries() -> Vec<Value> {
    let footer = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextColumn::new(Post::fee)
                .money("USD")
                .summarize((Sum::new().label("Total fees"), Average::new())),
            TextColumn::new(Post::reading_time)
                .numeric(0)
                .suffix(" min")
                .summarize(Range::new()),
        ))
        .to_schema();
    let grouped = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextColumn::new(Post::fee).money("USD").summarize(Sum::new()),
        ))
        .groups([halogen::table::Group::new(Post::status).label("Status")])
        .to_schema();
    vec![
        with_props(
            list(
                "a footer that sums and averages the page's fees apart from all the records', and ranges their reading times",
                footer,
                posts(),
                vec![
                    role_named("rowheader", "table.summary.page"),
                    role_named_with("rowheader", "table.summary.all", json!({ "label": "posts" })),
                    text("Total fees"),
                    text("$3,750.50"),
                    text("$1,875.25"),
                    text("7 min to 12 min"),
                ],
            ),
            json!({
                "summaries": {
                    "page": {
                        "fee": { "sum": 1250.5, "average": 1250.5 },
                        "reading_time": { "range": { "min": 7, "max": 7 } },
                    },
                    "all": {
                        "fee": { "sum": 3750.5, "average": 1875.25 },
                        "reading_time": { "range": { "min": 7, "max": 12 } },
                    },
                },
            }),
        ),
        with_props(
            list(
                "a group's row of summaries under its records, over all of the group's records",
                grouped,
                posts(),
                vec![
                    role("rowheader", "Published"),
                    role("rowheader", "Draft"),
                    text("$0.00"),
                ],
            ),
            json!({
                "query": { "group": { "name": "status", "descending": true } },
                "groups": [
                    {
                        "key": "published",
                        "title": "Published",
                        "start": 0,
                        "count": 1,
                        "summaries": { "fee": { "sum": 1250.5 } },
                    },
                    {
                        "key": "draft",
                        "title": "Draft",
                        "start": 1,
                        "count": 1,
                        "summaries": { "fee": { "sum": 0 } },
                    },
                ],
                "summaries": { "all": { "fee": { "sum": 1250.5 } } },
            }),
        ),
    ]
}

fn table_query() -> Vec<Value> {
    let grouped = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title).sortable(),
            TextColumn::new(Post::status).sortable(),
        ))
        .groups([halogen::table::Group::new(Post::status).label("Status").collapsible()])
        .to_schema();
    vec![
        clicking(
            with_props(
                list(
                    "a list grouped by status under collapsible group rows, sorted by two columns in turn",
                    grouped.clone(),
                    posts(),
                    vec![
                        role("button", "Published"),
                        role("button", "Draft"),
                        role_named("combobox", "table.group.label"),
                        role("columnheader", "Title"),
                        text("Rust in production"),
                    ],
                ),
                json!({
                    "query": {
                        "group": { "name": "status", "descending": true },
                        "sort": [{ "name": "status", "descending": false }, { "name": "title", "descending": true }],
                    },
                    "groups": [
                        { "key": "published", "title": "Published", "start": 0, "count": 1 },
                        { "key": "draft", "title": "Draft", "start": 1, "count": 1 },
                    ],
                }),
            ),
            role_named("button", "table.view"),
        ),
        clicking(
            with_props(
                list(
                    "a group row that collapses its records",
                    grouped,
                    posts(),
                    vec![role("button", "Draft"), text("Draft: async traits")],
                ),
                json!({
                    "query": { "group": { "name": "status", "descending": false } },
                    "groups": [
                        { "key": "published", "title": "Published", "start": 0, "count": 1 },
                        { "key": "draft", "title": "Draft", "start": 1, "count": 1 },
                    ],
                }),
            ),
            role("button", "Published"),
        ),
        with_props(
            list(
                "tabs whose badges take their colors, opening on the default tab",
                Table::<Post>::new()
                    .columns((TextColumn::new(Post::title),))
                    .tabs([
                        halogen::table::Tab::new("all").label("All"),
                        halogen::table::Tab::new("drafts")
                            .label("Drafts")
                            .filter(Post::status, "draft".to_owned())
                            .badge_count()
                            .badge_color(Color::Warning),
                    ])
                    .default_tab("drafts")
                    .to_schema(),
                posts(),
                vec![role("tab", "All"), any("tab"), text("7")],
            ),
            json!({ "tabCounts": { "drafts": 7 } }),
        ),
        list(
            "a search that names its columns, beside a column's search of its own",
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title).searchable(),
                    TextColumn::new(Post::status).searchable_individually(),
                ))
                .search_debounce(Duration::from_millis(250))
                .to_schema(),
            posts(),
            vec![
                json!({ "role": "textbox", "name": { "message": "table.search" } }),
                json!({ "role": "textbox", "name": { "message": "table.search_column", "replace": { "label": "Status" } } }),
            ],
        ),
    ]
}

fn table_cards() -> Vec<Value> {
    let cards = || {
        Table::<Post>::new()
            .columns_layout((
                Split::new((
                    Stack::new((TextColumn::new(Post::title).sortable(), TextColumn::new(Post::status))),
                    TextColumn::new(Post::reading_time).suffix(" min").grow(),
                ))
                .from(ContainerSize::Sm),
                Panel::new((TextColumn::new(Post::excerpt),)).collapsed(),
            ))
            .content_grid(2)
            .to_schema()
    };
    vec![
        clicking(
            list(
                "a columns layout in a grid of cards, with a collapsed panel",
                cards(),
                posts(),
                vec![
                    role("list", "Posts"),
                    text("Rust in production"),
                    role_named("button", "table.panel.show"),
                    role_named("combobox", "table.sort.label"),
                ],
            ),
            role_named("button", "table.view"),
        ),
        clicking(
            list(
                "a card's panel, expanded",
                cards(),
                json!([posts()[0].clone()]),
                vec![
                    role_named("button", "table.panel.hide"),
                    text("What a year of Rust services taught us."),
                ],
            ),
            role_named("button", "table.panel.show"),
        ),
    ]
}

fn table_options() -> Vec<Value> {
    let mut grouped = Table::<Post>::new()
        .columns((TextColumn::new(Post::title),))
        .column_group(
            ColumnGroup::new(
                "Publishing",
                (
                    IconColumn::new(Post::published).boolean(),
                    TextColumn::new(Post::status).action::<Archive>(),
                ),
            )
            .wrap_header(),
        )
        .heading("Moderation queue")
        .description("What waits for an editor.")
        .striped()
        .column_borders()
        .to_schema();
    grouped.record_actions = Actions::<Posts>::new().add::<Archive>().to_schema();
    let mut colored = posts();
    colored[1]["$color"] = json!("danger");
    let expanding = Table::<Post>::new()
        .columns((TextColumn::new(Post::title),))
        .record_click(RecordClick::Expand)
        .expand(Infolist::new().components((TextEntry::new(Post::excerpt).label("Excerpt"),)))
        .expand_single()
        .to_schema();
    vec![
        list(
            "a heading, a group over columns, stripes, borders, a tinted row and a value that runs an action",
            grouped,
            colored,
            vec![
                role("heading", "Moderation queue"),
                text("What waits for an editor."),
                role("columnheader", "Publishing"),
                role("button", "published: Archive"),
            ],
        ),
        list(
            "rows that expand",
            expanding,
            posts(),
            vec![
                role("button", "Show more of Rust in production"),
                role("button", "Show more of Draft: async traits"),
            ],
        ),
    ]
}

fn relation_manager_actions() -> Vec<Value> {
    let table = |header: HeaderActions<Posts>, rows: Actions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.header_actions = header
            .iter()
            .map(|action| action.action().to_schema("post").into())
            .collect();
        table.record_actions = rows.to_schema();
        table
    };
    vec![
        list(
            "a many-to-many manager's create, attach, edit and detach",
            table(
                HeaderActions::new().add::<CreateAction>().add::<AttachAction>(),
                Actions::new().add::<EditAction>().add::<DetachAction>(),
            ),
            json!([posts()[0].clone()]),
            vec![
                role_named_with("button", "resources.actions.new", json!({ "label": "post" })),
                role_named("button", "actions.attach"),
                role_named("button", "actions.edit"),
                role_named("button", "table.actions.open"),
            ],
        ),
        list(
            "a one-to-many manager's associate, delete and dissociate",
            table(
                HeaderActions::new().add::<AssociateAction>(),
                Actions::new().add::<DeleteAction>().add::<DissociateAction>(),
            ),
            json!([posts()[0].clone()]),
            vec![
                role_named("button", "actions.associate"),
                role_named("button", "table.actions.open"),
            ],
        ),
    ]
}

fn soft_deletes() -> Vec<Value> {
    let table = |actions: Actions<TrashedPosts>, bulk: BulkActions<TrashedPosts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .filters((TrashedFilter::new(),))
            .filters_layout(FiltersLayout::AboveContent)
            .to_schema();
        table.record_actions = actions.to_schema();
        table.toolbar_actions = bulk.to_schema();
        table
    };
    let first = || json!([posts()[0].clone()]);
    vec![
        clicking(
            list(
                "the trash's filter, the restore in the row, and a delete without confirmation beside the delete for good",
                table(
                    Actions::new()
                        .add::<DeleteAction>()
                        .add::<RestoreAction>()
                        .add::<ForceDeleteAction>(),
                    BulkActions::new(),
                ),
                first(),
                vec![
                    role("combobox", "Trashed"),
                    role_named("button", "actions.restore"),
                    role_named("menuitem", "actions.delete"),
                    role_named("menuitem", "actions.force_delete"),
                ],
            ),
            role_named("button", "table.actions.open"),
        ),
        clicking(
            list(
                "the selected records' delete, restore and delete for good",
                table(
                    Actions::new(),
                    BulkActions::new()
                        .add::<DeleteBulkAction>()
                        .add::<RestoreBulkAction>()
                        .add::<ForceDeleteBulkAction>(),
                ),
                first(),
                vec![
                    role_named("button", "table.selection.delete"),
                    role_named("button", "table.selection.restore"),
                    role_named("button", "table.selection.force_delete"),
                ],
            ),
            role_named("checkbox", "table.selection.select_row"),
        ),
    ]
}

fn select_choices() -> Vec<Value> {
    vec![
        form(
            "options with descriptions and icons, its own messages, affixes and a list above it",
            Operation::Create,
            Form::<Post>::new().components((Select::new(Post::status)
                .options([("draft", "Draft"), ("published", "Published")])
                .descriptions([("draft", "Only the staff can read it.")])
                .icons([("published", Icon::Globe)])
                .searchable()
                .search_prompt("Type a status")
                .no_search_results_message("No such status.")
                .position(SelectPosition::Top)
                .without_option_label_wrapping()
                .prefix("Now")
                .suffix_icon(Icon::Info),)),
            json!({}),
            vec![role("combobox", "Status"), text("Now")],
        ),
        form(
            "a reorderable multiple select, on the edit page",
            Operation::Edit,
            Form::<Post>::new().components((Select::new(Post::tags)
                .options([("rust", "Rust"), ("ops", "Operations")])
                .multiple()
                .reorderable(),)),
            json!({ "tags": ["rust", "ops"] }),
            vec![role("combobox", "Tags"), role("button", "Move Rust down")],
        ),
        with_props(
            form(
                "a relationship with its avatars and the option forms its user may open, on the edit page",
                Operation::Edit,
                Form::<Post>::new().components((Select::relationship(Post::author_id, Staff::name)
                    .label("Author")
                    .option_image_with(|_: &Staff| Some("/storage/avatars/ada.png".to_owned()))
                    .search_debounce(Duration::from_millis(500))
                    .create_option_form()
                    .edit_option_form(),)),
                json!({ "author_id": 3 }),
                vec![role("combobox", "Author")],
            ),
            json!({ "optionLabels": { "author_id": "Ada Lovelace" } }),
        ),
    ]
}

fn select_search_results() -> Vec<Value> {
    vec![with_props(
        form(
            "options that the server finds as the user types, on the edit page",
            Operation::Edit,
            Form::<Post>::new().components((Select::new(Post::category)
                .search_results_with(|search: String| async move { Ok([(search.clone(), search)]) })
                .option_label_with(|category: String| async move { Ok(Some(category)) }),)),
            json!({ "category": "rust" }),
            vec![role("combobox", "Category")],
        ),
        json!({ "optionLabels": { "category": "Rust" } }),
    )]
}

fn tree_select() -> Vec<Value> {
    vec![with_props(
        form(
            "a tree of related records, on the edit page",
            Operation::Edit,
            Form::<Post>::new().components((Select::tree(Post::author_id, Staff::name, Staff::id)
                .label("Mentor")
                .expanded(),)),
            json!({ "author_id": 3 }),
            vec![role("button", "Mentor"), text("Ada Lovelace")],
        ),
        json!({ "optionLabels": { "author_id": "Ada Lovelace" } }),
    )]
}

/// A dashboard's widgets, each with its data, which the page holds under the widget's prop.
fn widgets(name: &str, widgets: Vec<(&str, &str, &str, Value)>, expect: Vec<Value>) -> Value {
    let data: serde_json::Map<String, Value> = widgets
        .iter()
        .map(|(name, _, _, data)| ((*name).to_owned(), data.clone()))
        .collect();
    let widgets: Vec<Value> = widgets
        .iter()
        .map(|(name, component, heading, _)| json!({ "name": name, "component": component, "heading": heading }))
        .collect();
    json!({ "name": name, "widgets": widgets, "data": data, "expect": expect })
}

/// What a case expects the page to show: an element that carries the renderer contract's `hook`, with `text` as
/// its whole text.
fn hook(hook: &str, text: &str) -> Value {
    json!({ "hook": hook, "text": text })
}

/// What a case expects the page to show: an element of `role` named in the panel's own words, by the key of the
/// message that names it and the message's replacements.
fn role_named_with(role: &str, message: &str, replace: Value) -> Value {
    json!({ "role": role, "name": { "message": message, "replace": replace } })
}

/// A chart's filter in the corpus: the window of the trend that it shows.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Window {
    #[default]
    Quarter,
    Year,
}

impl HasLabel for Window {
    fn label(&self) -> String {
        match self {
            Self::Quarter => "Last 12 weeks".into(),
            Self::Year => "This year".into(),
        }
    }
}

impl HasOptions for Window {
    const VALUES: &'static [Self] = &[Self::Quarter, Self::Year];
}

/// The week of a trend that starts on Monday `day` of November 2026.
fn week(day: i8, aggregate: f64, partial: bool) -> TrendValue {
    TrendValue {
        start: civil::date(2026, 11, day).at(0, 0, 0, 0),
        interval: Interval::Week,
        aggregate,
        partial,
    }
}

fn chart_widgets() -> Vec<Value> {
    let news = [week(23, 3.0, false), week(30, 5.0, true)];
    let heading = json!({ "heading": "Posts per week" });
    vec![
        widgets(
            "A weekly trend stacked by section, with its filter and its collapse, and its week in progress",
            vec![(
                "posts-per-week",
                "ChartWidget",
                "Posts per week",
                serde_json::to_value(
                    ChartWidget::bar()
                        .trend("News", &news)
                        .dataset(Dataset::new("Tutorials", [1.0, 2.0]).color(Color::Info))
                        .stacked()
                        .curve(Curve::Smooth)
                        .max_height(240)
                        .filter(&Window::Quarter)
                        .collapsible(),
                )
                .unwrap(),
            )],
            vec![
                hook("data-halogen-chart-labels", "Nov 23"),
                hook("data-halogen-chart-labels", "Nov 30"),
                role_named_with("combobox", "widgets.chart.filter", heading.clone()),
                role_named_with("button", "widgets.chart.collapse", heading),
            ],
        ),
        widgets(
            "A partition as a polar area, a radar, and a bubble chart",
            vec![
                (
                    "posts-by-section",
                    "ChartWidget",
                    "Posts by section",
                    serde_json::to_value(
                        ChartWidget::polar_area()
                            .labels(["News", "Tutorials"])
                            .dataset(Dataset::new("Posts", [8.0, 3.0])),
                    )
                    .unwrap(),
                ),
                (
                    "reading",
                    "ChartWidget",
                    "Reading by section",
                    serde_json::to_value(
                        ChartWidget::radar()
                            .labels(["News", "Tutorials", "Opinion"])
                            .dataset(Dataset::new("Views", [120.0, 80.0, 40.0])),
                    )
                    .unwrap(),
                ),
                (
                    "talks",
                    "ChartWidget",
                    "Talks by length and audience",
                    serde_json::to_value(
                        ChartWidget::bubble()
                            .dataset(Dataset::bubbles("Talks", [(20.0, 40.0, 3.0), (45.0, 90.0, 5.0)])),
                    )
                    .unwrap(),
                ),
            ],
            vec![
                text("Posts by section"),
                text("Reading by section"),
                text("Talks by length and audience"),
            ],
        ),
        widgets(
            "A chart without values, which shows its empty state and its action",
            vec![(
                "audience-growth",
                "ChartWidget",
                "Audience growth",
                serde_json::to_value(
                    ChartWidget::line().empty_state(
                        WidgetEmptyState::new("No subscribers yet")
                            .description("Readers who subscribe show here.")
                            .action("Add a subscriber", "/admin/subscribers/create"),
                    ),
                )
                .unwrap(),
            )],
            vec![text("No subscribers yet"), role("link", "Add a subscriber")],
        ),
        widgets(
            "Stats with an icon, a link to the records they count, colors and a sparkline",
            vec![(
                "posts-overview",
                "StatsOverviewWidget",
                "Posts",
                json!({
                    "stats": [
                        Stat::new("Published", 112)
                            .icon(Icon::Newspaper)
                            .url("/admin/posts?tab=published")
                            .description("In the last 30 days")
                            .color(Color::Success)
                            .description_color(Color::Gray)
                            .chart_color(Color::Info)
                            .chart([3.0, 5.0, 4.0, 8.0]),
                        Stat::new("Pending comments", 4),
                    ],
                }),
            )],
            vec![text("Published"), text("112"), any("link"), text("Pending comments")],
        ),
    ]
}

/// What a dashboard's widgets read: the section whose posts they count, every section unless set.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct NewsroomFilters {
    pub section: Option<String>,
}

/// The sections that a dashboard's filter offers.
fn section() -> Select<NewsroomFilters, Option<String>> {
    Select::new(NewsroomFilters::section)
        .label("Section")
        .options([("news", "News"), ("tutorials", "Tutorials")])
}

/// The panel's home page, of three columns, whose filter sits above its widgets.
struct Newsroom;

impl PanelPage for Newsroom {
    type User = Editor;
    const SLUG: &'static str = "";
}

impl Dashboard for Newsroom {
    type Filters = NewsroomFilters;

    const TITLE: Option<&'static str> = Some("Newsroom");

    fn columns() -> schema::Columns {
        3.into()
    }

    fn filters(form: Form<NewsroomFilters>) -> Form<NewsroomFilters> {
        form.components((section(),))
    }

    fn widgets(widgets: Widgets<Editor, NewsroomFilters>) -> Widgets<Editor, NewsroomFilters> {
        widgets
    }
}

/// A dashboard at a slug of its own, whose filter opens from its header and which the browser keeps.
struct Desk;

impl PanelPage for Desk {
    type User = Editor;
    const SLUG: &'static str = "desk";
}

impl Dashboard for Desk {
    type Filters = NewsroomFilters;

    const TITLE: Option<&'static str> = Some("Desk");
    const SHOULD_PERSIST_FILTERS: bool = true;
    const HAS_FILTERS_IN_MODAL: bool = true;

    fn filters(form: Form<NewsroomFilters>) -> Form<NewsroomFilters> {
        form.components((section(),))
    }

    fn widgets(widgets: Widgets<Editor, NewsroomFilters>) -> Widgets<Editor, NewsroomFilters> {
        widgets
    }
}

/// A case of a dashboard's page: the dashboard's schema as its builder gives it, at `url`, with the widgets that the
/// page shows, each named, drawn and headed as `widgets` says, and their data.
fn dashboard(
    name: &str,
    mut dashboard: schema::Dashboard,
    url: &str,
    shown: Vec<(&str, &str, &str, Value)>,
    expect: Vec<Value>,
) -> Value {
    dashboard.url = url.into();
    let mut page = widgets(name, shown, expect);
    let mut dashboard = serde_json::to_value(dashboard).unwrap();
    dashboard["widgets"] = page["widgets"].take();
    json!({ "name": name, "dashboard": dashboard, "data": page["data"].take(), "expect": page["expect"].take() })
}

fn dashboards() -> Vec<Value> {
    vec![
        dashboard(
            "A home dashboard of three columns, whose section filter sits above its widgets",
            dashboard_schema::<Newsroom>(),
            "/admin",
            vec![(
                "posts-overview",
                "StatsOverviewWidget",
                "Posts",
                json!({ "stats": [Stat::new("Published", 112)] }),
            )],
            vec![
                role("heading", "Newsroom"),
                role("combobox", "Section"),
                text("Published"),
                text("112"),
            ],
        ),
        dashboard(
            "A dashboard at a slug of its own, whose filters open from its header and which keeps them",
            dashboard_schema::<Desk>(),
            "/admin/desk",
            vec![(
                "pending-comments",
                "StatsOverviewWidget",
                "Comments",
                json!({ "stats": [Stat::new("Pending", 4)] }),
            )],
            vec![
                role("heading", "Desk"),
                role_named("button", "table.filters.label"),
                text("Pending"),
                text("4"),
            ],
        ),
    ]
}

support::model!(HttpLogEntry { id: i64, path: String });

/// A resource whose model's name has several words and an acronym, which Rust spells as one word (`HttpLogEntry`, the
/// API Guidelines' C-CASE) and Go in one case (`HTTPLogEntry`): its slug and labels derive from the name as
/// `#[halogen::resource]` derives them, which the contract's naming rule makes the same in every language.
fn resource_names() -> Vec<Value> {
    let labels = Labels::new("HttpLogEntry");
    let resource = schema::Resource {
        slug: labels.slug,
        model_label: labels.model_label.text(),
        plural_model_label: labels.plural_model_label.text(),
        navigation_label: labels.navigation_label.text(),
        record_route_key_name: "id".into(),
        table: Table::<HttpLogEntry>::new()
            .columns((TextColumn::new(HttpLogEntry::path),))
            .to_schema(),
        ..schema::Resource::default()
    };
    vec![json!({
        "name": "the empty list of a resource named by the contract's rule",
        "resource": resource,
        "records": [],
        "expect": [{ "text": { "message": "table.empty_state.heading", "replace": { "label": "http log entries" } } }],
    })]
}

/// A declaration of `conformance/parity/cases.json`: its ID, and what Rust builds for it.
pub type Declaration = (&'static str, fn() -> Vec<Value>);

/// Rust's implementation of each declaration of `conformance/parity/cases.json`, by its ID: the cases it builds.
pub fn declarations() -> Vec<Declaration> {
    vec![
        ("forms/text-input", text_input),
        ("forms/textarea", textarea),
        ("forms/select", select),
        ("forms/toggle", toggle),
        ("forms/date-time-picker", date_time_picker),
        ("forms/date-time-picker-wall-time", wall_time_picker),
        ("forms/checkbox", checkbox),
        ("forms/live-fields", live_fields),
        ("forms/conditions", conditions),
        ("forms/select-parents", select_parents),
        ("forms/checkbox-list", checkbox_list),
        ("forms/radio", radio),
        ("forms/hidden", hidden),
        ("forms/toggle-buttons", toggle_buttons),
        ("forms/tags-input", tags_input),
        ("forms/key-value", key_value),
        ("forms/color-picker", color_picker),
        ("forms/text-details", text_details),
        ("forms/money-input", money_input),
        ("forms/choice-details", choice_details),
        ("forms/time-picker", time_picker),
        ("forms/date-time-picker-calendar", date_time_picker_calendar),
        ("forms/time-picker-steps", time_picker_steps),
        ("forms/date-range-picker", date_range_picker),
        ("forms/slider", slider),
        ("forms/code-editor", code_editor),
        ("forms/file-upload", file_upload),
        ("forms/file-upload-handling", file_upload_handling),
        ("forms/rich-editor", rich_editor),
        ("forms/rich-editor-tools", rich_editor_tools),
        ("forms/rich-editor-content", rich_editor_content),
        ("forms/rich-editor-collaborative", rich_editor_collaborative),
        ("forms/markdown-editor", markdown_editor),
        ("forms/markdown-editor-attachments", markdown_editor_attachments),
        ("forms/repeater", repeater),
        ("forms/builder", builder),
        ("forms/list-items", list_items),
        ("forms/list-modes", list_modes),
        ("forms/form-layouts", layouts),
        ("forms/layout-options", layout_options),
        ("forms/section-actions", section_actions),
        ("forms/form-actions", form_actions),
        ("forms/field-state", field_state),
        ("forms/field-presentation", field_presentation),
        ("forms/ai-access", ai_access),
        ("infolists/text-entry", text_entry),
        ("infolists/icon-entry", icon_entry),
        ("infolists/image-entry", image_entry),
        ("infolists/key-value-entry", key_value_entry),
        ("infolists/repeatable-entry", repeatable_entry),
        ("infolists/infolist-layouts", infolist_layouts),
        ("infolists/infolist-section-actions", infolist_section_actions),
        ("infolists/entry-presentation", entry_presentation),
        ("tables/text-column", text_column),
        ("tables/icon-column", icon_column),
        ("tables/icon-column-labels", icon_column_labels),
        ("tables/column-details", column_details),
        ("tables/image-column", image_column),
        ("tables/column-presentation", column_presentation),
        ("tables/filters", filters),
        ("tables/filter-layouts", filter_layouts),
        ("tables/filter-forms", filter_forms),
        ("tables/tables", tables),
        ("actions/record-actions", record_actions),
        ("actions/action-presentation", action_presentation),
        ("actions/toolbar-actions", toolbar_actions),
        ("tables/table-layout", table_layout),
        ("tables/table-pagination", table_pagination),
        ("tables/table-lazy-loaded", table_lazy_loaded),
        ("tables/saved-views", saved_views),
        ("tables/table-chrome", table_chrome),
        ("tables/table-cards", table_cards),
        ("tables/table-query", table_query),
        ("tables/summaries", summaries),
        ("tables/lazy-column-state", lazy_column_state),
        ("tables/table-options", table_options),
        ("actions/relation-manager-actions", relation_manager_actions),
        ("forms/select-choices", select_choices),
        ("forms/select-search-results", select_search_results),
        ("forms/tree-select", tree_select),
        ("widgets/chart-widgets", chart_widgets),
        ("widgets/dashboards", dashboards),
        ("tables/table-counts", table_counts),
        ("tables/editable-columns", editable_columns),
        ("forms/one-time-code-input", one_time_code_input),
        ("resources/soft-deletes", soft_deletes),
        ("resources/resource-names", resource_names),
        ("actions/optimistic-actions", optimistic_actions),
        ("tables/reordering", reordering),
        ("tables/custom-colors", custom_colors),
        ("tables/select-column-relationship", select_column_relationship),
        ("tables/cell-links", cell_links),
    ]
}
