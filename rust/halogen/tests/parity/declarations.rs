//! Rust's half of builder parity: the cases of each corpus file, built with the real builders (D31). A declaration
//! gives what the builders make of each case, every built-in component, layout, column, filter and action in each of
//! its states, and the runner compares it with the file.

use crate::{Built, support};

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use halogen::action::{
    ActionGroup, Actions, BulkActionGroup, BulkActions, ClientAction, DeleteAction, DeleteBulkAction, DetachAction,
    DissociateAction, EditAction, ForceDeleteAction, ForceDeleteBulkAction, FormAction, RestoreAction,
    RestoreBulkAction, SaveSectionAction, UrlAction, ViewAction,
};
use halogen::entries::{
    CodeEntry, ColorEntry, EntryRelation, FileEntry, IconEntry, ImageEntry, Infolist, InfolistActions, KeyValueEntry,
    ProgressEntry, RepeatableEntry, SparklineEntry, TableColumn, TextEntry,
};
use halogen::form::FormState;
use halogen::form::{
    AiAccess, Builder, Callout, Checkbox, CheckboxList, CodeEditor, ColorPicker, DatePicker, DateRangePicker,
    DateTimePicker, Derive, EmptyState, FileUpload, Flex, Form, FusedGroup, Grid, Group, Hidden, IconPicker, KeyValue,
    Language, MarkdownEditor, MarkdownEditorTool, MorphToSelect, MorphToSelectType, OneTimeCodeInput, Operation,
    PhoneInput, Radio, Repeater, RichEditor, RichEditorNode, RichEditorTool, SaveButton, Section, Select, Slider, Slot,
    Step, Tab, Tabs, TagsInput, Text, TextInput, Textarea, TimePicker, Toggle, ToggleButtons, ToolbarButtonGroup,
    ToolbarItem, Wizard, field, prime,
};
use halogen::form::{
    AspectRatio, Autocapitalize, Autocomplete, Change, ColorFormat, GridDirection, ImageDimensions, Money, PanelLayout,
    Pattern, PhoneFormat, Read, RelatedValue, Save, SplitKey,
};
use halogen::i18n::Label;
use halogen::import::{ImportAction, ImportColumn};
use halogen::macro_support::{ActionsSpec, BulkActionsSpec, FormSpec, InfolistSpec, Labels, TableSpec};
use halogen::relation_manager::{AssociateAction, AttachAction, CreateAction, HeaderActions};
use halogen::rich_content::{CustomBlock, Mentions};
use halogen::schema::props::NamedImage;
use halogen::schema::{
    self, ActionSize, Alignment, ContainerSize, DropdownPlacement, FiltersLayout, IconPosition, Responsive,
    SelectPosition,
};
use halogen::table::{
    Average, Board, Calendar, CalendarView, CheckboxColumn, CollapsiblePanel, ColorColumn, ColumnGroup, Count,
    CustomSummary, DateConstraint, DateFilter, DateRange, DateStyle, FiltersGrid, FiltersSection, FontFamily,
    FontWeight, IconColumn, IconSize, ImageColumn, ProgressColumn, QueryBuilder, QueryFilter, Range,
    RecordActionsPosition, RecordClick, RelationKey, RelationValue, SelectColumn, SelectConstraint, SelectFilter,
    SparklineColumn, Split, Stack, Sum, Table, TableDensity, TernaryFilter, TextColumn, TextConstraint,
    TextInputColumn, TextSize, ToggleColumn, TrashedFilter,
};
use halogen::testing::dashboard_schema;
use halogen::widgets::{
    ChartWidget, Curve, Dataset, EmptyState as WidgetEmptyState, Formatted, Interval, Stat, TrendValue, Widgets,
};
use halogen::{
    ActionDefinition, ActionResult, Badge, BulkAction, Color, Dashboard, ErasedRecord, HasColor, HasIcon, HasLabel,
    HasOptions, HasRelation, Icon, ModelResource, PanelPage, RecordAbility, ResourcePage, RowPatch, SoftDeletes,
    Status, Width,
};
use laravel::auth::{Access, Authenticatable};
use laravel::db::{self, Json};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, Weekday, civil};
use schemars::JsonSchema;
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

#[derive(
    Clone,
    Copy,
    PartialEq,
    Serialize,
    Deserialize,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[color(Gray)]
    #[icon(PencilLine)]
    Draft,
    #[color(Success)]
    #[icon(CircleCheck)]
    Ready,
}

support::model!(Post {
    id: i64,
    title: String,
    slug: String,
    excerpt: Option<String>,
    content: Option<String>,
    status: String,
    stage: Stage,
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
    icon: Option<String>,
    tags: Json<Vec<String>>,
    keywords: Option<String>,
    sources: Json<BTreeMap<String, String>>,
    links: Json<Vec<(String, String)>>,
    cover: Option<String>,
    gallery: Json<Vec<String>>,
    author_id: i64,
    parent_id: Option<i64>,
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
    created_at: Timestamp,
});

support::model!(Comment { id: i64, body: String });

/// A card of a meetup, which a post's content holds.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct MeetupCard {
    pub meetup_id: i64,
}

impl CustomBlock for MeetupCard {
    const ID: &'static str = "meetup-card";

    fn label() -> Label {
        "Meetup card".into()
    }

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

// A bar reads its maximum from the record's attributes.
impl Clone for Post {
    fn clone(&self) -> Self {
        Self
    }
}

impl Serialize for Post {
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

/// What a post's sparkline draws, which the corpus never reads.
#[model]
struct Remark {
    id: i64,
}

fn comments(_: &Post) -> db::Builder<Remark> {
    Remark::query()
}

fn agenda(_: &Meetup) {}

fn talk(_: &Meetup) {}

/// The JSON of a post's author and a meetup's talks, which a View page of the corpus never loads.
fn no_author(_: &Post) -> Value {
    Value::Null
}

fn no_talks(_: &Meetup) -> &[Talk] {
    &[]
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Photo(String);

impl From<Photo> for NamedImage {
    fn from(Photo(name): Photo) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }
}

struct Photos;

impl RelatedValue<Post> for Photos {
    type Value = Vec<Photo>;

    async fn load(&self, records: &[&Post], _read: &Read) -> laravel::Result<Vec<Vec<Photo>>> {
        Ok(records.iter().map(|_| Vec::new()).collect())
    }

    async fn save(&self, _record: &Post, _value: Vec<Photo>, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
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
            _ => "/admin/posts/1".into(),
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
            _ => "/admin/posts/1".into(),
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

        impl halogen::Action for $name {
            type Model = Post;
            type User = Editor;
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

        impl BulkAction for $name {
            type Model = Post;
            type User = Editor;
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

fn text_input() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((TextInput::new(Post::title)
                    .required()
                    .max_length(120)
                    .placeholder("A headline")
                    .helper_text("Shown in lists and feeds.")
                    .hint("Keep it short")
                    .hint_icon(Icon::Info)
                    .autofocus(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Staff>::new()
                .components((
                    TextInput::new(Staff::email).email().unique(),
                    TextInput::new(Staff::phone).tel(),
                    TextInput::new(Staff::website).url(),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Staff>::new()
                .components((TextInput::new(Staff::password)
                    .password()
                    .revealable()
                    .required_on(Operation::Create)
                    .confirmed(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::fee)
                        .numeric()
                        .min_value(0.0)
                        .max_value(10_000.0)
                        .step(0.5)
                        .prefix("$")
                        .suffix("USD"),
                    TextInput::new(Post::reading_time).integer().min_value(1).suffix("min"),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((TextInput::new(Post::slug)
                    .prefix_icon(Icon::Link)
                    .suffix_icon(Icon::Globe),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::slug).read_only(),
                    TextInput::new(Post::title).disabled_on(Operation::Edit),
                    TextInput::new(Post::excerpt).hidden_label(),
                    TextInput::new(Post::keywords).hidden_on(Operation::Edit),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Toggle::new(Post::published),
                    TextInput::new(Post::slug)
                        .visible_when(field(Post::published).is_true())
                        .required_when(field(Post::status).eq("published")),
                    TextInput::new(Post::keywords).hidden_when(field(Post::status).is_in(["draft", "archived"])),
                    TextInput::new(Post::excerpt).disabled_when(!field(Post::title).filled()),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .columns(Responsive::new(1).from(ContainerSize::Md, 2).from(ContainerSize::Xl, 3))
                .components((
                    TextInput::new(Post::title).column_span_full(),
                    TextInput::new(Post::slug)
                        .column_span(2)
                        .column_start(Responsive::new(1).from(ContainerSize::Xl, 2))
                        .column_order(Responsive::<i16>::new(0).from(ContainerSize::Xl, -1)),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((TextInput::new(Post::title),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::title)
                        .required()
                        .helper_text("Shown in lists and feeds."),
                    TextInput::new(Post::slug),
                ))
                .to_schema(),
        ),
    ]
}

fn textarea() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Textarea::new(Post::excerpt).rows(3).max_length(300),
                Textarea::new(Post::keywords).autosize().default("rust, ops"),
            ))
            .to_schema(),
    )]
}

fn one_time_code_input() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                OneTimeCodeInput::new(Post::slug).submit_on_completion().required(),
                OneTimeCodeInput::new(Post::keywords).length(4),
            ))
            .to_schema(),
    )]
}

fn select() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Select::new(Post::status)
                    .options([("draft", "Draft"), ("review", "In review"), ("published", "Published")])
                    .default("draft")
                    .required(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Select::new(Post::tags)
                    .options([("rust", "Rust"), ("ops", "Operations"), ("web", "Web")])
                    .multiple()
                    .searchable()
                    .min_items(1)
                    .max_items(3),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Select::new(Post::sponsored).boolean(),))
                .to_schema(),
        ),
        seen_form(
            Form::<Post>::new().components((Select::new(Post::category)
                .option_groups([
                    ("Engineering", [("rust", "Rust"), ("web", "Web")]),
                    ("Community", [("events", "Events"), ("jobs", "Jobs")]),
                ])
                .disabled_options_with(|category, _| category == "jobs"),)),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Select::relationship(Post::author_id, Staff::name)
                    .label("Author")
                    .searchable()
                    .preload(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Select::belongs_to_many(author, Staff::name)
                    .label("Authors")
                    .searchable(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
                    Select::new(Post::category)
                        .options_with(Post::status, |_status: String| async { Ok([("rust", "Rust")]) }),
                ))
                .to_schema(),
        ),
    ]
}

fn toggle() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Toggle::new(Post::published)
                    .default(true)
                    .on_icon(Icon::Eye)
                    .off_icon(Icon::EyeOff)
                    .on_color(Color::Success)
                    .off_color(Color::Danger),
                Toggle::new(Post::sponsored).without_inline(),
            ))
            .to_schema(),
    )]
}

fn date_time_picker() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                DateTimePicker::new(Post::published_at)
                    .timezone("Europe/Paris")
                    .without_seconds()
                    .prefix_icon(Icon::Calendar),
                DatePicker::new(Post::embargo_on)
                    .min_date(civil::date(2026, 1, 1))
                    .max_date(civil::date(2026, 12, 31))
                    .suffix_icon(Icon::Clock),
                DateTimePicker::new(Post::created_at).disabled(),
            ))
            .to_schema(),
    )]
}

fn wall_time_picker() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((DateTimePicker::new(Post::launch_party_at)
                .min_date(civil::date(2026, 1, 1))
                .max_date(civil::date(2026, 12, 31))
                .without_seconds(),))
            .to_schema(),
    )]
}

/// The `after_state_updated` of the live fields' cases, which the corpus never runs.
async fn fill_slug(_: &mut FormState<Post>, _: &()) -> laravel::Result<()> {
    Ok(())
}

fn live_fields() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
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
            ))
            .to_schema(),
    )]
}

fn save_buttons() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
                TextInput::new(Post::keywords),
            ))
            .save_buttons([
                SaveButton::new("send-to-press")
                    .set(Post::status, "published")
                    .visible_when(field(Post::status).eq("draft")),
                SaveButton::new("retire")
                    .label("Retire the article")
                    .set(Post::status, "draft")
                    .set(Post::keywords, None::<String>)
                    .hidden_on(Operation::Create)
                    .hidden_when(field(Post::status).eq("draft")),
            ])
            .to_schema(),
    )]
}

fn conditions() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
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
            ))
            .to_schema(),
    )]
}

fn select_parents() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
                TextInput::new(Post::reading_time),
                Select::new(Post::category)
                    .options_with((Post::status, Post::reading_time), |_: (String, i32)| async {
                        Ok([("rust", "Rust")])
                    }),
            ))
            .to_schema(),
    )]
}

fn choice_parents() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]),
                Radio::new(Post::category)
                    .options_with(Post::status, |_status: String| async { Ok([("rust", "Rust")]) }),
                CheckboxList::new(Post::tags)
                    .options_with((Post::status, Post::category), |_: (String, String)| async {
                        Ok([("rust", "Rust")])
                    }),
                ToggleButtons::new(Post::channels)
                    .multiple()
                    .options_with(Post::status, |_status: String| async { Ok([("web", "Website")]) }),
            ))
            .to_schema(),
    )]
}

fn checkbox() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Checkbox::new(Post::published).default(true),
                Checkbox::new(Post::sponsored)
                    .label("I disclose the sponsor")
                    .accepted(),
                Checkbox::new(Post::featured)
                    .label("Leave it off the front page")
                    .declined(),
            ))
            .to_schema(),
    )]
}

fn checkbox_list() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((CheckboxList::new(Post::channels)
                    .options([
                        ("web", "Website"),
                        ("newsletter", "Newsletter"),
                        ("social", "Social media"),
                    ])
                    .columns(2)
                    .bulk_toggleable(),))
                .to_schema(),
        ),
        // The editor may not choose print, as the request's user.
        seen_form(
            Form::<Post>::new().components((CheckboxList::new(Post::channels)
                .options([("web", "Website")])
                .option_groups([
                    ("Email", vec![("newsletter", "Newsletter"), ("digest", "Weekly digest")]),
                    ("Paper", vec![("print", "Print")]),
                ])
                .disabled_options_with(|value, offer| value == "print" && offer.user::<Editor>().is_some()),)),
        ),
        Built::form(
            Form::<Post>::new()
                .components((CheckboxList::new(Post::channels)
                    .options([("web", "Website"), ("newsletter", "Newsletter")])
                    .descriptions([("newsletter", "Every Friday.")])
                    .cards()
                    .icons([("newsletter", Icon::Mail)]),))
                .to_schema(),
        ),
    ]
}

// The form as the editor sees it, with what its closures decide for a request.
fn seen_form(form: Form<Post>) -> Built {
    let form = FormSpec::from(form);
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let access = runtime.block_on(form.access(&Editor)).unwrap();
    Built::form(form.to_schema_for(&access))
}

fn seen_table(table: Table<Post>) -> Built {
    let table = TableSpec::from(table);
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let seen = runtime.block_on(table.for_user(Some(&Editor))).unwrap();
    Built::table(seen.to_schema())
}

fn radio() -> Vec<Built> {
    let status = || {
        Radio::new(Post::status)
            .options([("draft", "Draft"), ("published", "Published")])
            .descriptions([("draft", "Only staff see it."), ("published", "Everyone sees it.")])
            .default("draft")
    };
    vec![
        Built::form(
            Form::<Post>::new()
                .components((status(), Radio::new(Post::sponsored).boolean().inline()))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((status()
                    .cards()
                    .icons([("draft", Icon::Pencil), ("published", Icon::Globe)])
                    .columns(2),))
                .to_schema(),
        ),
    ]
}

fn hidden() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((Hidden::new(Post::author_id).default(3), TextInput::new(Post::title)))
            .to_schema(),
    )]
}

fn toggle_buttons() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((ToggleButtons::new(Post::status)
                    .options([("draft", "Draft"), ("published", "Published")])
                    .colors([("draft", Color::Gray), ("published", Color::Success)])
                    .icons([("draft", Icon::Pencil), ("published", Icon::Check)])
                    .grouped()
                    .default("draft"),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    ToggleButtons::new(Post::channels)
                        .options([("web", "Website"), ("newsletter", "Newsletter")])
                        .multiple(),
                    ToggleButtons::new(Post::sponsored).boolean(),
                ))
                .to_schema(),
        ),
    ]
}

fn tags_input() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    TagsInput::new(Post::tags).suggestions(["rust", "ops", "web"]),
                    TagsInput::separated(Post::keywords, ","),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((TagsInput::new(Post::tags)
                    .suggestions(["rust", "ops", "web"])
                    .without_new_tags()
                    .empty_message("No topic matches."),))
                .to_schema(),
        ),
    ]
}

fn key_value() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((KeyValue::new(Post::sources)
                    .key_label("Outlet")
                    .value_label("Link")
                    .key_placeholder("The Forge")
                    .value_placeholder("https://"),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((KeyValue::new(Post::links).key_label("Outlet").value_label("Link"),))
                .to_schema(),
        ),
    ]
}

fn icon_picker() -> Vec<Built> {
    let picker = || {
        Built::form(
            Form::<Post>::new()
                .components((IconPicker::new(Post::icon),))
                .to_schema(),
        )
    };
    vec![
        Built::form(
            Form::<Post>::new()
                .components((IconPicker::new(Post::icon).default(Icon::Newspaper),))
                .to_schema(),
        ),
        picker(),
        picker(),
    ]
}

fn phone_input() -> Vec<Built> {
    let phone = || PhoneInput::new(Post::keywords).label("Phone").default_country("VN");
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    phone().only(["VN", "SG", "TH"]).helper_text("The box office."),
                    PhoneInput::new(Post::slug)
                        .label("Desk")
                        .required()
                        .format(PhoneFormat::National)
                        .autocomplete(Autocomplete::Off)
                        .default("+842438260199"),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((phone().format(PhoneFormat::National),))
                .to_schema(),
        ),
        Built::form(Form::<Post>::new().components((phone(),)).to_schema()),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::category)
                        .label("Phone")
                        .phone(PhoneFormat::International),
                    TextColumn::new(Post::slug).label("Desk").phone(PhoneFormat::National),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::keywords)
                        .label("Phone")
                        .phone(PhoneFormat::International),
                    TextEntry::new(Post::slug).label("Desk").phone(PhoneFormat::National),
                ))
                .to_schema(),
        ),
    ]
}

fn color_picker() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((ColorPicker::new(Post::accent_color).default("#f97316"),))
            .to_schema(),
    )]
}

fn text_details() -> Vec<Built> {
    let money = Money {
        thousands: ',',
        decimal: '.',
        precision: 2,
    };
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::fee).mask(money).prefix("$"),
                    TextInput::new(Post::slug).mask(Pattern::new("99-aaaa")),
                    TextInput::new(Post::category)
                        .datalist(["Rust", "Laravel"])
                        .autocapitalize(Autocapitalize::Words),
                    TextInput::new(Post::title)
                        .copyable()
                        .merge_tags([(SubscriberTag::FirstName, "First name")]),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Toggle::new(Post::sponsored).accepted(),
                    Textarea::new(Post::excerpt).cols(40).without_grammarly(),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    ColorPicker::new(Post::accent_color).swatches(["#ef4444", "#f59e0b"]),
                    ColorPicker::new(Post::content).format(ColorFormat::Oklch).alpha(),
                ))
                .to_schema(),
        ),
    ]
}

fn money_input() -> Vec<Built> {
    let deposit = TextInput::new(Post::reading_time)
        .label("Deposit")
        .money("KWD")
        .minor_units();
    vec![
        Built::form(
            Form::<Post>::new()
                .components((TextInput::new(Post::fee).money("USD"),))
                .to_schema(),
        ),
        Built::form(Form::<Post>::new().components((deposit,)).to_schema()),
    ]
}

fn choice_details() -> Vec<Built> {
    vec![
        seen_form(
            Form::<Post>::new().components((CheckboxList::new(Post::channels)
                .options([("web", "Website"), ("newsletter", "Newsletter"), ("print", "Print")])
                .descriptions([("print", "The quarterly issue.")])
                .disabled_options_with(|value, _| value == "print")
                .searchable()
                .columns(2)
                .grid_direction(GridDirection::Column)
                .max_items(2),)),
        ),
        seen_form(
            Form::<Post>::new().components((
                Radio::new(Post::status)
                    .options([("draft", "Draft"), ("published", "Published"), ("sent", "Sent")])
                    .disabled_options_with(|value, _| value == "sent")
                    .columns(3),
                ToggleButtons::new(Post::channels)
                    .options([("web", "Website"), ("newsletter", "Newsletter")])
                    .icons([("web", Icon::Globe), ("newsletter", Icon::Mail)])
                    .tooltips([("web", "On the website"), ("newsletter", "In the newsletter")])
                    .hidden_button_labels()
                    .size(ActionSize::Small)
                    .full_width(),
            )),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    KeyValue::new(Post::sources)
                        .without_adding()
                        .without_deleting()
                        .without_editing_keys(),
                    TagsInput::new(Post::tags)
                        .tag_prefix("#")
                        .split_keys([SplitKey::Comma, SplitKey::Space])
                        .color(Color::Info)
                        .max_items(3),
                ))
                .to_schema(),
        ),
    ]
}

fn time_picker() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((TimePicker::new(Post::newsletter_at).without_seconds(),))
            .to_schema(),
    )]
}

fn date_time_picker_calendar() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    DateTimePicker::new(Post::published_at)
                        .timezone("Europe/Paris")
                        .minutes_step(15)
                        .prefix_icon(Icon::Calendar),
                    DatePicker::new(Post::embargo_on)
                        .first_day_of_week(Weekday::Monday)
                        .disabled_dates([civil::date(2026, 12, 25)]),
                    DateTimePicker::new(Post::created_at).native().disabled(),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((DateTimePicker::new(Post::launch_party_at),))
                .to_schema(),
        ),
    ]
}

fn time_picker_steps() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((TimePicker::new(Post::newsletter_at)
                .minutes_step(30)
                .min_time(civil::time(7, 0, 0, 0))
                .max_time(civil::time(10, 0, 0, 0)),))
            .to_schema(),
    )]
}

fn date_range_picker() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Meetup>::new()
                .components((DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
                    .label("When")
                    .helper_text("Venues book their rooms by the quarter hour.")
                    .timezone("Asia/Ho_Chi_Minh")
                    .minutes_step(15),))
                .to_schema(),
        ),
        Built::form(
            Form::<Meetup>::new()
                .components((DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
                    .label("When")
                    .hidden_label()
                    .timezone("Asia/Ho_Chi_Minh")
                    .minutes_step(15),))
                .to_schema(),
        ),
        Built::form(
            Form::<Meetup>::new()
                .components((
                    TextInput::new(Meetup::title),
                    DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
                        .without_seconds()
                        .timezone("Asia/Ho_Chi_Minh")
                        .visible_on(Operation::Edit)
                        .disabled_when(field(Meetup::title).filled()),
                ))
                .to_schema(),
        ),
    ]
}

fn slider() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Slider::new(Post::reading_time).min_value(1).max_value(60).step(1),
                Slider::new(Post::fee_range).max_value(500.0).step(25.0),
            ))
            .to_schema(),
    )]
}

fn code_editor() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                CodeEditor::new(Post::schema_markup).language(Language::Json),
                CodeEditor::new(Post::keywords),
            ))
            .to_schema(),
    )]
}

fn file_upload() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                FileUpload::new(Post::cover).image().max_size(2048).directory("covers"),
                FileUpload::new(Post::gallery)
                    .accepted_file_types(["image/png", "image/jpeg"])
                    .reorderable(),
            ))
            .to_schema(),
    )]
}

fn file_upload_handling() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    FileUpload::new(Post::cover).avatar().image_editor().circle_cropper(),
                    FileUpload::new(Post::gallery)
                        .image()
                        .image_dimensions(ImageDimensions::new().min_width(1200))
                        .image_aspect_ratio(AspectRatio::new(16, 9))
                        .image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])
                        .automatically_resize_to_width(1920)
                        .min_size(10)
                        .max_files(6)
                        .panel_layout(PanelLayout::Grid)
                        .append_files()
                        .max_parallel_uploads(2)
                        .without_pasting(),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((FileUpload::new(Post::gallery)
                    .downloadable()
                    .openable()
                    .without_deleting()
                    .without_previews(),))
                .to_schema(),
        ),
    ]
}

fn rich_editor() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((RichEditor::new(Post::content),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((RichEditor::new(Post::excerpt)
                    .toolbar_buttons(&[
                        &[RichEditorTool::Bold, RichEditorTool::Italic],
                        &[RichEditorTool::BulletList],
                    ])
                    .without_toolbar_buttons(&[RichEditorTool::Italic]),))
                .to_schema(),
        ),
    ]
}

fn rich_editor_tools() -> Vec<Built> {
    use RichEditorTool::*;
    vec![Built::form(
        Form::<Post>::new()
            .components((RichEditor::new(Post::content)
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
                .max_height("40rem")
                .min_length(10)
                .max_length(300)
                .below_content(Slot::character_count()),))
            .to_schema(),
    )]
}

fn rich_editor_content() -> Vec<Built> {
    use RichEditorTool::*;
    vec![Built::form(
        Form::<Post>::new()
            .components((RichEditor::new(Post::content)
                .toolbar_buttons(&[&[Bold, Italic], &[CustomBlocks, MergeTags]])
                .custom_block::<MeetupCard>()
                .mentions(Mentions::new(Staff::name))
                .merge_tags([(SubscriberTag::FirstName, "First name")]),))
            .to_schema(),
    )]
}

fn rich_editor_collaborative() -> Vec<Built> {
    use RichEditorTool::*;
    vec![Built::form(
        Form::<Post>::new()
            .components((RichEditor::new(Post::content)
                .toolbar_buttons(&[&[Bold, Italic], &[Undo, Redo]])
                .collaborative(),))
            .to_schema(),
    )]
}

fn markdown_editor_attachments() -> Vec<Built> {
    use MarkdownEditorTool::*;
    vec![Built::form(
        Form::<Comment>::new()
            .components((MarkdownEditor::new(Comment::body)
                .toolbar_buttons(&[&[Bold, Link], &[AttachFiles]])
                .file_attachments_directory("comments")
                .min_height("12rem")
                .max_height("24rem"),))
            .to_schema(),
    )]
}

fn markdown_editor() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Comment>::new()
                .components((MarkdownEditor::new(Comment::body),))
                .to_schema(),
        ),
        Built::form(
            Form::<Comment>::new()
                .components((MarkdownEditor::new(Comment::body)
                    .default("Thanks!")
                    .toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Link]])
                    .without_toolbar_buttons(&[MarkdownEditorTool::Link]),))
                .to_schema(),
        ),
    ]
}

fn repeater() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits)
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
                    .collapsible(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits)
                    .schema(|item: Form<Credit>| item.components((TextInput::new(Credit::name),)))
                    .item_label(Credit::name)
                    .without_adding()
                    .without_deleting()
                    .without_reordering()
                    .collapsed(),))
                .to_schema(),
        ),
    ]
}
fn builder() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Builder::new(Post::blocks)
                    .block(ContentBlock::quote, |block| {
                        block.components((TextInput::new(Quote::text).required(), TextInput::new(Quote::source)))
                    })
                    .block(ContentBlock::figure, |block| {
                        block.components((TextInput::new(Figure::caption),))
                    })
                    .add_action_label("Add a block")
                    .max_items(10)
                    .collapsible(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Builder::new(Post::blocks)
                    .block(ContentBlock::figure, |block| {
                        block.components((TextInput::new(Figure::caption),))
                    })
                    .without_adding()
                    .without_deleting()
                    .without_reordering(),))
                .to_schema(),
        ),
    ]
}
fn list_items() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Builder::new(Post::blocks)
                    .block(
                        ContentBlock::quote.icon(Icon::Quote).group("Text").max_items(1),
                        |block| block.components((TextInput::new(Quote::text),)),
                    )
                    .block(ContentBlock::figure.icon(Icon::Image).group("Media"), |block| {
                        block.components((TextInput::new(Figure::caption),))
                    })
                    .searchable()
                    .block_icons()
                    .add_action_label("Add a block"),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Builder::new(Post::blocks)
                    .block(ContentBlock::figure, |block| {
                        block.components((TextInput::new(Figure::caption),))
                    })
                    .block_previews(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits).schema(|item: Form<Credit>| {
                    item.components((
                        TextInput::new(Credit::name).distinct(),
                        Select::new(Credit::role)
                            .options([("photo", "Photography"), ("edit", "Editing")])
                            .distinct_sibling_options(),
                    ))
                }),))
                .to_schema(),
        ),
    ]
}
fn list_modes() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits)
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
                    .item_label(Credit::name),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits)
                    .schema(|item: Form<Credit>| {
                        item.components((TextInput::new(Credit::name), TextInput::new(Credit::role)))
                    })
                    .grid(2)
                    .item_label(Credit::name)
                    .item_numbers()
                    .requires_delete_confirmation()
                    .extra_item_actions([ClientAction::copy("Copy name", Credit::name)]),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits)
                    .simple(TextInput::new(Credit::name))
                    .item_label(Credit::name)
                    .add_between(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Repeater::new(Post::credits)
                    .schema(|item: Form<Credit>| item.components((TextInput::new(Credit::name),)))
                    .default_items(2)
                    .min_items(1),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Builder::new(Post::blocks)
                    .block(ContentBlock::quote, |block| {
                        block.components((TextInput::new(Quote::text),))
                    })
                    .add_between()
                    .requires_delete_confirmation(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    FileUpload::new(Post::gallery).reorderable(),
                    TagsInput::new(Post::tags).reorderable(),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Repeater::new(Post::credits)
                        .schema(|item: Form<Credit>| item.components((TextInput::new(Credit::name),)))
                        .item_label(Credit::name)
                        .without_reordering_buttons(),
                    Builder::new(Post::blocks)
                        .block(ContentBlock::quote, |block| {
                            block.components((TextInput::new(Quote::text),))
                        })
                        .without_reordering_buttons(),
                    KeyValue::new(Post::links).without_reordering_buttons(),
                    FileUpload::new(Post::gallery)
                        .reorderable()
                        .without_reordering_buttons(),
                    TagsInput::new(Post::tags).reorderable().without_reordering_buttons(),
                ))
                .to_schema(),
        ),
    ]
}

fn section_actions() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((Section::new("Search")
                .footer_actions([SaveSectionAction])
                .schema((TextInput::new(Post::keywords),)),))
            .to_schema(),
    )]
}

macro_rules! form_action {
    ($name:ident, |$definition:ident| $build:expr) => {
        #[derive(halogen::Action)]
        struct $name;

        impl FormAction<Post> for $name {
            type User = Editor;
            type Input = ();

            fn definition($definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
                $build
            }

            async fn authorize(_: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_: &mut FormState<Post>, _: &Editor, _: ()) -> laravel::Result<ActionResult> {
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

fn field_state() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::title),
                    TextInput::new(Post::category),
                    TextInput::new(Post::slug).derive_from(Post::title, Derive::Uppercase),
                    TextInput::new(Post::excerpt).derive_from(Post::title, Derive::Trim),
                    TextInput::new(Post::keywords).derive_from_template((Post::title, Post::category), "{} | {}"),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Toggle::new(Post::published),
                    TextInput::new(Post::slug)
                        .visible_when(field(Post::published).is_true())
                        .dehydrated_when_hidden(),
                ))
                .to_schema(),
        ),
    ]
}

fn field_presentation() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((TextInput::new(Post::title)
                    .required()
                    .hint(Text::markdown("Starts with `https://`"))
                    .hint_color(Color::Warning)
                    .hint_icon(Icon::Info)
                    .hint_icon_tooltip("Readers follow this link from feeds.")
                    .helper_text(Text::markdown("Read [the style guide](https://theforge.test/style)."))
                    .live_validation(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::slug)
                        .required()
                        .without_required_mark()
                        .after_label(Slot::text("Public").prefix_icon(Icon::Globe).color(Color::Info)),
                    TextInput::new(Post::excerpt)
                        .max_length(160)
                        .below_content(Slot::character_count()),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Staff>::new()
                .components((
                    Section::new("Contact")
                        .inline_label()
                        .schema((TextInput::new(Staff::email).email(), TextInput::new(Staff::phone).tel())),
                    TextInput::new(Staff::website).url().inline_label(),
                ))
                .to_schema(),
        ),
    ]
}

fn form_actions() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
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
                halogen::form::FormActions::new().add::<CheckLinks>(),
            ))
            .to_schema(),
    )]
}

fn related_records() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::title),
                    Group::belongs_to(author).schema(|author: Form<Staff>| {
                        author.columns(2).components((
                            TextInput::new(Staff::name).required(),
                            TextInput::new(Staff::email).email(),
                            TextInput::new(Staff::phone).tel(),
                        ))
                    }),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Meetup>::new()
                .components((
                    TextInput::new(Meetup::title).required(),
                    halogen::form::Fieldset::has_one(talk)
                        .label("Opening talk")
                        .schema(|talk: Form<Talk>| talk.components((TextInput::new(Talk::speaker).required(),))),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Toggle::new(Post::published),
                    Group::belongs_to(author)
                        .schema(|author: Form<Staff>| author.components((TextInput::new(Staff::name).required(),)))
                        .disabled_when(field(Post::published).is_true()),
                ))
                .to_schema(),
        ),
    ]
}

fn layouts() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    Section::new("Publishing")
                        .description("When readers see the post.")
                        .schema((Toggle::new(Post::published),)),
                    Section::new("Search")
                        .collapsible()
                        .collapsed()
                        .schema((TextInput::new(Post::keywords),)),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Staff>::new()
                .components((
                    halogen::form::Fieldset::new("Contact")
                        .columns(2)
                        .schema((TextInput::new(Staff::email).email(), TextInput::new(Staff::phone).tel())),
                    halogen::form::Fieldset::new("Profile")
                        .without_border()
                        .schema((TextInput::new(Staff::name),)),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Tabs::new()
                    .tab(Tab::new("Content").schema((TextInput::new(Post::title),)))
                    .tab(Tab::new("Search").schema((TextInput::new(Post::keywords),))),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Wizard::new()
                    .step(
                        Step::new("Draft")
                            .description("What the post says.")
                            .icon(Icon::Pencil)
                            .schema((TextInput::new(Post::title).required(),)),
                    )
                    .step(Step::new("Publish").schema((Toggle::new(Post::published),))),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    TextEntry::new(Post::created_at).label("Created").date_time(),
                    TextInput::new(Post::title),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
                    Toggle::new(Post::published),
                    Section::new("Address")
                        .disabled_when(field(Post::published).is_true())
                        .schema((
                            TextInput::new(Post::slug).disabled_when(field(Post::keywords).filled()),
                            TextInput::new(Post::keywords),
                        )),
                ))
                .to_schema(),
        ),
    ]
}

fn ai_access() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new().components((AiAccess::new(),)).to_schema(),
    )]
}

fn layout_options() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Flex::new().from(ContainerSize::Xl4).schema((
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
                            .header_actions(halogen::form::FormActions::new().add::<CheckLinks>())
                            .schema((Toggle::new(Post::published),)),
                        Section::new("Search engines")
                            .secondary()
                            .persist_collapsed()
                            .schema((TextInput::new(Post::excerpt),)),
                    )),
                )),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Section::new("Money")
                    .description("What the post costs.")
                    .aside()
                    .columns(2)
                    .schema((
                        TextInput::new(Post::fee).numeric(),
                        TextInput::new(Post::reading_time).numeric(),
                    )),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((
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
                        .control_actions(halogen::form::FormActions::new().add::<ShortenTitle>())
                        .footer_actions(halogen::form::FormActions::new().add::<CheckLinks>()),
                ))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Tabs::new()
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
                    ),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Wizard::new()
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
                    .step(Step::new("Promote").schema((Toggle::new(Post::featured),))),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .max_width(Width::FourExtraLarge)
                .table_of_contents()
                .components((
                    Section::new("Content").schema((TextInput::new(Post::title),)),
                    Section::new("Publishing").schema((Toggle::new(Post::published),)),
                ))
                .to_schema(),
        ),
    ]
}

fn text_entry() -> Vec<Built> {
    vec![
        Built::infolist(
            Infolist::<Post>::new()
                .components((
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
                        .icons([("published".to_owned(), Icon::Check)])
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
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::tags).list(),
                    TextEntry::new(Post::channels).bulleted(),
                    TextEntry::new(Post::gallery).list().limit_list(1),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::with_relations([EntryRelation::column(author, Staff::name, "author__name", no_author)])
                .components((
                    TextEntry::relationship(author, Staff::name).label("Author").avatar(),
                    TextEntry::computed("words", |_: &Post| 1200).label("Words").numeric(0),
                ))
                .to_schema(),
        ),
    ]
}

fn icon_entry() -> Vec<Built> {
    vec![Built::infolist(
        Infolist::<Post>::new()
            .components((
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
            ))
            .to_schema(),
    )]
}

fn progress_entry() -> Vec<Built> {
    vec![Built::infolist(
        Infolist::<Post>::new()
            .components((
                ProgressEntry::new(Post::position)
                    .label("Checklist")
                    .max(Post::reading_time),
                ProgressEntry::new(Post::reading_time)
                    .max_value(20)
                    .color(Color::Info)
                    .thresholds([(100, Color::Gray)]),
                ProgressEntry::new(Post::fee).max_with(|_: &Post| 2000),
            ))
            .to_schema(),
    )]
}

fn sparkline_entry() -> Vec<Built> {
    let trend = RelationValue::Trend("created_at");
    vec![Built::infolist(
        Infolist::with_relations([EntryRelation::aggregate(comments, trend, "comments_trend_created_at")])
            .components((
                SparklineEntry::trend(comments, Staff::created_at)
                    .per(Interval::Week)
                    .last(4)
                    .label("Comments per week"),
                SparklineEntry::loaded("views", |_: &Post| 0_i64, daily_views)
                    .color(Color::Info)
                    .placeholder("Not measured"),
            ))
            .to_schema(),
    )]
}

async fn daily_views(_: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<f64>>> {
    Ok(HashMap::new())
}

fn image_entry() -> Vec<Built> {
    vec![
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    ImageEntry::new(Post::cover).alt("The post's cover").size(160),
                    ImageEntry::new(Post::gallery)
                        .decorative()
                        .circular()
                        .stacked()
                        .limit(2),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components([ImageEntry::related::<Photos>("photos").size(40).square().wrap()])
                .to_schema(),
        ),
    ]
}

fn file_entry() -> Vec<Built> {
    vec![Built::infolist(
        Infolist::<Post>::new()
            .components((
                FileEntry::new(Post::gallery).disk("local").label("Slides"),
                FileEntry::new(Post::cover)
                    .disk("local")
                    .label("Poster")
                    .placeholder("No poster"),
            ))
            .to_schema(),
    )]
}

fn openable_images() -> Vec<Built> {
    vec![
        Built::infolist(
            Infolist::<Post>::new()
                .components((ImageEntry::new(Post::gallery)
                    .disk("local")
                    .alt("The meetup")
                    .openable()
                    .label("Photos"),))
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    ImageColumn::new(Post::cover)
                        .disk("local")
                        .alt("The post's cover")
                        .openable(),
                ))
                .to_schema(),
        ),
    ]
}

fn key_value_entry() -> Vec<Built> {
    vec![
        Built::infolist(
            Infolist::<Post>::new()
                .components((KeyValueEntry::new(Post::sources)
                    .key_label("Outlet")
                    .value_label("Link"),))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((KeyValueEntry::new(Post::links),))
                .to_schema(),
        ),
    ]
}

fn repeatable_entry() -> Vec<Built> {
    vec![Built::infolist(
        Infolist::with_relations([EntryRelation::records(agenda, "agenda", no_talks)])
            .components((RepeatableEntry::relationship(agenda)
                .label("Agenda")
                .grid(2)
                .columns(2)
                .schema((TextEntry::new(Talk::title), TextEntry::new(Talk::speaker))),))
            .to_schema(),
    )]
}

fn entry_presentation() -> Vec<Built> {
    vec![
        Built::infolist(
            Infolist::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    ColorEntry::new(Post::accent_color).copyable(),
                    CodeEntry::new(Post::schema_markup).language(Language::Json),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((ImageEntry::new(Post::gallery)
                    .decorative()
                    .square()
                    .image_width(64)
                    .size(64)
                    .stacked()
                    .ring(4)
                    .overlap(12)
                    .wrap(),))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((RepeatableEntry::new(Post::credits)
                    .schema((TextEntry::new(Credit::name), TextEntry::new(Credit::role)))
                    .table([
                        TableColumn::new("Name").width("12rem"),
                        TableColumn::new("Role").alignment(Alignment::End),
                    ])
                    .without_container(),))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::status)
                        .badge()
                        .colors([("draft".to_owned(), Color::Gray)])
                        .color_with(|_: &Post| Some(Color::Danger))
                        .icon_with(|_: &Post| Some(Icon::Clock))
                        .tooltip_with(|_: &Post| "Due yesterday".to_owned()),
                    TextEntry::new(Post::fee)
                        .tooltip("Before tax")
                        .tooltip_with(|_: &Post| None::<String>),
                    IconEntry::new(Post::featured)
                        .boolean()
                        .color_with(|_: &Post| Some(Color::Warning))
                        .icon_with(|_: &Post| Some(Icon::Pin)),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::fee).money("USD").divide_by(100),
                    TextEntry::new(Post::reading_time).compact(),
                ))
                .to_schema(),
        ),
    ]
}

fn infolist_section_actions() -> Vec<Built> {
    let infolist = Infolist::<Post>::new().components((Section::new("Publishing")
        .header_actions(
            InfolistActions::new().add::<Feature>().add_url(
                UrlAction::new("View on the blog")
                    .url_with(|_: &Post| Some("https://forge.example/rust".to_owned()))
                    .open_url_in_new_tab(),
            ),
        )
        .schema((TextEntry::new(Post::title),)),));
    let infolist = InfolistSpec::from(infolist);
    let actions = ActionsSpec::from(Actions::<Posts>::new().add::<Feature>());
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let access = runtime
        .block_on(infolist.access_on(&Editor, &ErasedRecord::new("posts", &Post), &[&actions], None))
        .unwrap();
    vec![Built::infolist(infolist.to_schema_for(&access))]
}

fn infolist_layouts() -> Vec<Built> {
    vec![
        Built::infolist(
            Infolist::<Post>::new()
                .components((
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
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    Section::new("Publishing").columns(3).schema((
                        TextEntry::new(Post::slug),
                        TextEntry::new(Post::status),
                        TextEntry::new(Post::keywords),
                    )),
                    Tabs::new().tab(
                        Tab::new("Search")
                            .columns(2)
                            .schema((TextEntry::new(Post::title), TextEntry::new(Post::excerpt))),
                    ),
                ))
                .to_schema(),
        ),
    ]
}

fn text_column() -> Vec<Built> {
    vec![
        Built::table(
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
        ),
        Built::table(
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
        ),
        Built::table(
            Table::<Post>::with_relation_keys([
                RelationKey::new(author, RelationValue::Column("name"), "author__name"),
                RelationKey::new(author, RelationValue::Count, "author_count"),
                RelationKey::new(author, RelationValue::Sum("id"), "author_sum_id"),
                RelationKey::new(comments, RelationValue::Max("created_at"), "comments_max_created_at"),
            ])
            .columns((
                TextColumn::relationship(author, Staff::name)
                    .label("Author")
                    .avatar()
                    .sortable()
                    .searchable(),
                TextColumn::count(author).label("Authors"),
                TextColumn::sum(author, Staff::id).label("Author ids"),
                TextColumn::max(comments, Staff::created_at)
                    .label("Last comment")
                    .date(),
            ))
            .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title).toggleable().width("40%"),
                    TextColumn::new(Post::slug).toggleable_hidden_by_default(),
                    TextColumn::new(Post::status)
                        .visible_from(ContainerSize::Xl3)
                        .header_tooltip("Where the post is in its review"),
                ))
                .to_schema(),
        ),
    ]
}

fn icon_column() -> Vec<Built> {
    vec![Built::table(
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
    )]
}

fn progress_column() -> Vec<Built> {
    vec![Built::table(
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title),
                ProgressColumn::new(Post::position)
                    .label("Checklist")
                    .max(Post::reading_time)
                    .sortable(),
                ProgressColumn::new(Post::reading_time)
                    .max_value(20)
                    .color(Color::Info)
                    .placeholder("Not measured"),
                ProgressColumn::new(Post::fee).max_value(2000.0).lower_is_better(),
            ))
            .to_schema(),
    )]
}

fn record_currency() -> Vec<Built> {
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::fee).money_with(|_: &Post| "JPY".to_owned()),
                    TextColumn::new(Post::reading_time)
                        .label("Deposit")
                        .money("EUR")
                        .money_with(|_: &Post| None::<String>),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::fee).money_with(|_: &Post| "JPY".to_owned()),
                    TextEntry::new(Post::reading_time)
                        .label("Deposit")
                        .money("EUR")
                        .money_with(|_: &Post| None::<String>),
                ))
                .to_schema(),
        ),
    ]
}

fn minor_units() -> Vec<Built> {
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::fee)
                        .money_with(|_: &Post| "JPY".to_owned())
                        .minor_units(),
                    TextColumn::new(Post::reading_time)
                        .label("Deposit")
                        .money("EUR")
                        .minor_units(),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::fee)
                        .money_with(|_: &Post| "JPY".to_owned())
                        .minor_units(),
                    TextEntry::new(Post::reading_time)
                        .label("Deposit")
                        .money("EUR")
                        .minor_units(),
                ))
                .to_schema(),
        ),
    ]
}

fn sparkline_column() -> Vec<Built> {
    let trend = RelationValue::Trend("created_at");
    vec![Built::table(
        Table::<Post>::with_relation_keys([RelationKey::new(comments, trend, "comments_trend_created_at")])
            .columns((
                TextColumn::new(Post::title),
                SparklineColumn::trend(comments, Staff::created_at)
                    .per(Interval::Week)
                    .last(4)
                    .label("Comments per week")
                    .color(Color::Info)
                    .placeholder("No comments"),
                SparklineColumn::loaded("views", |_: &Post| 0_i64, daily_views),
            ))
            .to_schema(),
    )]
}

fn text_column_icons() -> Vec<Built> {
    vec![Built::table(
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title),
                TextColumn::new(Post::status)
                    .badge()
                    .labels([("draft".to_owned(), "Draft"), ("published".to_owned(), "Published")])
                    .colors([
                        ("draft".to_owned(), Color::Gray),
                        ("published".to_owned(), Color::Success),
                    ])
                    .icons([
                        ("draft".to_owned(), Icon::Pencil),
                        ("published".to_owned(), Icon::Check),
                    ]),
                TextColumn::new(Post::tags)
                    .badge()
                    .icons([("rust".to_owned(), Icon::Code)]),
                TextColumn::new(Post::reading_time)
                    .icon(Icon::Clock)
                    .icons([(7, Icon::Zap)]),
            ))
            .to_schema(),
    )]
}

fn icon_column_labels() -> Vec<Built> {
    vec![Built::table(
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
    )]
}

fn column_details() -> Vec<Built> {
    vec![
        Built::table(
            Table::<Post>::with_relation_keys([RelationKey::new(author, RelationValue::Exists, "author_exists")])
                .columns((
                    TextColumn::new(Post::id).label("ID"),
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::featured),
                    IconColumn::exists(author).label("Credited"),
                ))
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::status).header_tooltip("Where the post is in its review"),
                ))
                .to_schema(),
        ),
    ]
}

fn image_column() -> Vec<Built> {
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    ImageColumn::new(Post::cover).alt("Cover").circular().image_height(40),
                    ImageColumn::new(Post::gallery).decorative().stacked().limit(2),
                ))
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    ImageColumn::related("photos", Photos).square().limit(2),
                ))
                .to_schema(),
        ),
    ]
}

fn column_presentation() -> Vec<Built> {
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((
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
                ))
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::status).badge(),
                    IconColumn::new(Post::featured).boolean(),
                ))
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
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
                ))
                .to_schema(),
        ),
    ]
}

fn filters() -> Vec<Built> {
    vec![
        Built::table(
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
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((
                    SelectFilter::relationship(author, Staff::name)
                        .label("Author")
                        .searchable()
                        .preload()
                        .empty_option()
                        .empty_option_label("Nobody"),
                    TernaryFilter::new(Post::featured).default(true),
                ))
                .filters_layout(FiltersLayout::Dropdown)
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((SelectFilter::query("topics")
                    .placeholder("Any topic")
                    .multiple()
                    .search_results_with(|_: String| async { Ok([("rust", "Rust")]) })
                    .option_labels_with(|_: Vec<String>| async { Ok([("rust", "Rust")]) }),))
                .filters_layout(FiltersLayout::Dropdown)
                .to_schema(),
        ),
    ]
}

fn filter_layouts() -> Vec<Built> {
    let filters = || {
        (
            SelectFilter::new(Post::status)
                .options([("draft", "Draft"), ("published", "Published")])
                .multiple(),
            DateFilter::new(Post::published_at).time(),
        )
    };
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters(filters())
                .filters_layout(FiltersLayout::AboveContent)
                .filters_form_columns(3)
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters(filters())
                .filters_layout(FiltersLayout::Dropdown)
                .filters_form_columns(2)
                .to_schema(),
        ),
    ]
}

fn date_ranges() -> Vec<Built> {
    vec![Built::table(
        Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .filters((
                DateFilter::new(Post::published_at).default(DateRange::Last7Days),
                QueryBuilder::new()
                    .label("Segment")
                    .constraints((DateConstraint::new(Post::published_at),)),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .to_schema(),
    )]
}

fn filter_forms() -> Vec<Built> {
    let status = || {
        SelectFilter::new(Post::status)
            .options([("draft", "Draft"), ("published", "Published")])
            .always_visible()
    };
    vec![
        Built::table(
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
        ),
        Built::table(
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
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .filters((status(), TernaryFilter::new(Post::featured).promoted()))
                .filters_layout(FiltersLayout::Modal)
                .filters_form_width(Width::ExtraLarge)
                .filters_form_max_height("24rem")
                .to_schema(),
        ),
    ]
}

fn tables() -> Vec<Built> {
    vec![
        Built::table(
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
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .empty_state_heading("No posts yet")
                .empty_state_description("Write the first one.")
                .empty_state_icon(Icon::FileText)
                .to_schema(),
        ),
        Built::table({
            let form = Form::<Post>::new().components((TextInput::new(Post::title), TextInput::new(Post::excerpt)));
            let import = ImportAction::<Post>::new()
                .columns([
                    ImportColumn::new(Post::title).required_mapping(),
                    ImportColumn::new(Post::excerpt).label("Summary"),
                ])
                .csv_encoding("windows-1258")
                .max_rows(1000);
            let mut table = Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .to_schema();
            // The resource sets these beside its table, as `#[halogen::resource]` does; no builder sets the
            // reserved `live` yet.
            table.toolbar_actions =
                BulkActionsSpec::from(BulkActions::<Posts>::new().add_import().add_export()).to_schema();
            table.importer = Some(import.importer().to_schema(&form.into()));
            table.live = Some(schema::Live { auto: false });
            table
        }),
    ]
}

fn record_actions() -> Vec<Built> {
    let table = |actions: Actions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.record_actions = ActionsSpec::from(actions).to_schema();
        table
    };
    vec![
        Built::table(table(
            Actions::new()
                .add::<ViewAction>()
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )),
        Built::table(table(Actions::new().add::<DeleteAction>())),
        Built::table(table(
            Actions::new().add_with::<ViewAction>(|definition| definition.in_modal()),
        )),
        Built::table(table(
            Actions::new().add::<Feature>().add::<Pin>().add::<Archive>().add_url(
                UrlAction::new("View on the blog")
                    .url_with(|_: &Post| Some("https://forge.example/rust".to_owned()))
                    .open_url_in_new_tab(),
            ),
        )),
        Built::table(table(Actions::new().add::<Publish>())),
        Built::table(table(Actions::new().add::<HandOver>())),
        Built::table(table(
            Actions::new().group(
                ActionGroup::new()
                    .add::<Unpublish>()
                    .add::<Duplicate>()
                    .add_url(UrlAction::new("Preview").url_with(|_: &Post| Some("/preview/1".to_owned()))),
            ),
        )),
    ]
}

fn action_presentation() -> Vec<Built> {
    let table = |actions: Actions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.record_actions = ActionsSpec::from(actions).to_schema();
        table
    };
    vec![
        Built::table(table(
            Actions::new()
                .add_with::<Feature>(|definition| definition.badge().color(Color::Info))
                .add_with::<Pin>(|definition| {
                    definition
                        .outlined()
                        .size(ActionSize::Large)
                        .icon_position(IconPosition::After)
                })
                .add_with::<Archive>(|definition| definition.button().labeled_from(ContainerSize::Lg))
                .add_with::<Duplicate>(|definition| definition.count_badge(Badge::new(3).color(Color::Warning))),
        )),
        Built::table(table(
            Actions::new().group(
                ActionGroup::new()
                    .add::<Duplicate>()
                    .group(ActionGroup::new().label("Danger zone").add::<Unpublish>())
                    .dropdown_placement(DropdownPlacement::TopStart)
                    .max_height(240),
            ),
        )),
        Built::table(table(
            Actions::new().group(ActionGroup::new().button_group().add::<Pin>().add::<Archive>()),
        )),
    ]
}

fn toolbar_actions() -> Vec<Built> {
    let table = |actions: BulkActions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.toolbar_actions = BulkActionsSpec::from(actions).to_schema();
        table
    };
    vec![
        Built::table(table(
            BulkActions::new().add::<PublishSelected>().add::<DeleteBulkAction>(),
        )),
        Built::table(table(
            BulkActions::new().group(BulkActionGroup::new().add::<ArchiveSelected>().add::<FeatureSelected>()),
        )),
    ]
}

fn optimistic_actions() -> Vec<Built> {
    let mut table = Table::<Post>::new()
        .columns((TextColumn::new(Post::title),))
        .to_schema();
    table.toolbar_actions = BulkActionsSpec::from(BulkActions::<Posts>::new().add::<DraftSelected>()).to_schema();
    vec![Built::table(table)]
}

fn table_layout() -> Vec<Built> {
    let table =
        || Table::<Post>::new().columns((TextColumn::new(Post::title), TextColumn::new(Post::status).toggleable()));
    vec![
        Built::table(
            table()
                .selectable()
                .density(TableDensity::Comfortable)
                .without_query_persistence()
                .to_schema(),
        ),
        Built::table(table().to_schema()),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .to_schema(),
        ),
    ]
}

fn table_lazy_loaded() -> Vec<Built> {
    vec![Built::table(
        Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .lazy_loaded()
            .to_schema(),
    )]
}

fn table_pagination() -> Vec<Built> {
    let bulk = |table: Table<Post>| {
        let mut table = table.columns((TextColumn::new(Post::title),)).to_schema();
        table.toolbar_actions = BulkActionsSpec::from(BulkActions::<Posts>::new().add::<PublishSelected>()).to_schema();
        table
    };
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .extreme_pagination_links()
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .paginated([10, 25])
                .all_pagination_page_option()
                .to_schema(),
        ),
        Built::table(bulk(Table::new())),
    ]
}

fn reordering() -> Vec<Built> {
    let table = || {
        Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .reorderable(Post::position)
            .to_schema()
    };
    vec![Built::table(table()), Built::table(table())]
}

fn tree() -> Vec<Built> {
    let table = || {
        Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .default_sort(Post::position, halogen::table::SortDirection::Asc)
            .tree(Post::parent_id)
    };
    vec![
        Built::table(table().to_schema()),
        Built::table(table().to_schema()),
        Built::table(table().reorderable(Post::position).max_depth(2).to_schema()),
    ]
}

fn board() -> Vec<Built> {
    let table = || Table::<Post>::new().columns((TextColumn::new(Post::title),));
    vec![
        Built::table(
            table()
                .board(Board::new(Post::stage).colors(Stage::colors()).icons(Stage::icons()))
                .to_schema(),
        ),
        Built::table(
            table()
                .board(Board::relationship(Post::author_id, Staff::name))
                .to_schema(),
        ),
    ]
}

fn calendar() -> Vec<Built> {
    let table = || Table::<Post>::new().columns((TextColumn::new(Post::title),));
    vec![
        Built::table(
            table()
                .calendar(Calendar::new(Post::published_at).title(Post::title))
                .to_schema(),
        ),
        Built::table(
            table()
                .calendar(
                    Calendar::new(Post::embargo_on)
                        .default_view(CalendarView::Agenda)
                        .without_moves(),
                )
                .to_schema(),
        ),
        Built::table(
            table()
                .calendar(
                    Calendar::new(Post::published_at)
                        .title(Post::title)
                        .color(Color::Success),
                )
                .to_schema(),
        ),
    ]
}

fn custom_colors() -> Vec<Built> {
    const TEAL: Color = Color::custom("teal");
    vec![Built::table(
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title).color(TEAL),
                TextColumn::new(Post::status)
                    .badge()
                    .colors([("draft".to_owned(), Color::Gray), ("published".to_owned(), TEAL)]),
                IconColumn::new(Post::featured).true_icon(Icon::Star).true_color(TEAL),
            ))
            .to_schema(),
    )]
}

fn table_counts() -> Vec<Built> {
    vec![
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title),))
                .count_limit(100)
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((TextColumn::new(Post::title).searchable(),))
                .to_schema(),
        ),
    ]
}

fn editable_columns() -> Vec<Built> {
    let table = Table::<Post>::new().columns((
        TextColumn::new(Post::title),
        ToggleColumn::new(Post::featured)
            .on_icon(Icon::Star)
            .on_color(Color::Success),
        CheckboxColumn::new(Post::published).without_optimistic(),
        SelectColumn::new(Post::status)
            .options([("draft", "Draft"), ("published", "Published"), ("archived", "Archived")])
            .disabled_options_with(|value, _| value == "archived")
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
    ));
    vec![seen_table(table)]
}

fn select_column_relationship() -> Vec<Built> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            SelectColumn::relationship(Post::author_id, Staff::name)
                .label("Author")
                .searchable_options()
                // The list runs the closure on the server; the first row below carries its color.
                .color_with(|_: &Post| None),
        ))
        .to_schema();
    vec![Built::table(table)]
}

fn cell_links() -> Vec<Built> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextColumn::new(Post::status)
                // The list runs the closure on the server; the row below carries its URL.
                .url_with(|_: &Post| None)
                .open_url_in_new_tab(),
        ))
        .to_schema();
    let images = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            ImageColumn::new(Post::cover)
                .alt("The post's cover")
                .url_with(|_: &Post| None)
                .open_url_in_new_tab(),
        ))
        .to_schema();
    vec![Built::table(table), Built::table(images)]
}

fn record_peek() -> Vec<Built> {
    let table =
        Table::<Post>::with_relation_keys([RelationKey::new(author, RelationValue::Column("name"), "author__name")])
            .columns((
                TextColumn::new(Post::title),
                TextColumn::relationship(author, Staff::name).label("Author").peek(),
            ))
            .to_schema();
    let infolist = Infolist::with_relations([EntryRelation::column(author, Staff::name, "author__name", no_author)])
        .components((TextEntry::relationship(author, Staff::name)
            .label("Author")
            .peek_with(|peek| peek.entry(Staff::name)),))
        .to_schema();
    vec![Built::table(table), Built::infolist(infolist)]
}

fn saved_views() -> Vec<Built> {
    let table = Table::<Post>::new()
        .columns((TextColumn::new(Post::title), TextColumn::new(Post::status).sortable()))
        .to_schema();
    vec![Built::table(table)]
}

fn table_chrome() -> Vec<Built> {
    let table = |position: RecordActionsPosition| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title), TextColumn::new(Post::status)))
            .record_actions_position(position)
            .to_schema();
        table.record_actions = ActionsSpec::from(Actions::<Posts>::new().add::<EditAction>()).to_schema();
        table.toolbar_actions =
            BulkActionsSpec::from(BulkActions::<Posts>::new().add::<DeleteBulkAction>()).to_schema();
        table
    };
    vec![
        Built::table(table(RecordActionsPosition::BeforeCells)),
        Built::table(table(RecordActionsPosition::BeforeColumns)),
    ]
}

fn lazy_column_state() -> Vec<Built> {
    let table = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextColumn::computed("reach", |_: &Post| "Trending").lazy(),
        ))
        .to_schema();
    vec![Built::table(table)]
}

fn summaries() -> Vec<Built> {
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
    let custom = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title).summarize(
                CustomSummary::<String>::new("first_title", laravel::db::col("posts.title").min()).label("First title"),
            ),
            TextColumn::new(Post::fee)
                .money("USD")
                .summarize(CustomSummary::<f64>::new("unpaid", laravel::db::col("posts.fee").sum()).label("Unpaid")),
        ))
        .to_schema();
    let inputs_and_bars = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            TextInputColumn::new(Post::reading_time)
                .suffix("min")
                .summarize((Sum::new(), Range::new())),
            ProgressColumn::new(Post::fee)
                .max_value(2000.0)
                .summarize(Sum::new().label("Total fees")),
        ))
        .to_schema();
    vec![
        Built::table(footer),
        Built::table(grouped),
        Built::table(custom),
        Built::table(inputs_and_bars),
    ]
}

fn icon_counts() -> Vec<Built> {
    let footer = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            IconColumn::new(Post::published)
                .boolean()
                .labels([(true, "Live"), (false, "Not live")])
                .summarize(Count::new().icons()),
        ))
        .to_schema();
    let grouped = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::title),
            IconColumn::new(Post::status)
                .icons([
                    ("draft".to_owned(), Icon::Pencil),
                    ("published".to_owned(), Icon::Check),
                ])
                .labels([("draft".to_owned(), "Draft"), ("published".to_owned(), "Published")])
                .icon_only()
                .summarize(Count::new().icons().label("Posts")),
        ))
        .groups([halogen::table::Group::new(Post::status).label("Status")])
        .to_schema();
    vec![Built::table(footer), Built::table(grouped)]
}

fn table_query() -> Vec<Built> {
    let grouped = |by: fn(halogen::table::Group<Post, String>) -> halogen::table::Group<Post, String>| {
        Table::<Post>::new()
            .columns((
                TextColumn::new(Post::title).sortable(),
                TextColumn::new(Post::status).sortable(),
            ))
            .groups([by(halogen::table::Group::new(Post::status).label("Status"))])
            .to_schema()
    };
    vec![
        Built::table(grouped(halogen::table::Group::collapsible)),
        Built::table(grouped(halogen::table::Group::collapsible)),
        Built::table(grouped(halogen::table::Group::collapsed)),
        Built::table(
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
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title).searchable(),
                    TextColumn::new(Post::status).searchable_individually(),
                ))
                .search_debounce(Duration::from_millis(250))
                .to_schema(),
        ),
    ]
}

fn table_cards() -> Vec<Built> {
    let cards = || {
        Table::<Post>::new()
            .columns_layout((
                Split::new((
                    Stack::new((TextColumn::new(Post::title).sortable(), TextColumn::new(Post::status))),
                    TextColumn::new(Post::reading_time).suffix(" min").grow(),
                ))
                .from(ContainerSize::Sm),
                CollapsiblePanel::new((TextColumn::new(Post::excerpt),)).collapsed(),
            ))
            .content_grid(2)
            .to_schema()
    };
    vec![Built::table(cards()), Built::table(cards())]
}

fn table_options() -> Vec<Built> {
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
    grouped.record_actions = ActionsSpec::from(Actions::<Posts>::new().add::<Archive>()).to_schema();
    let expanding = Table::<Post>::new()
        .columns((TextColumn::new(Post::title),))
        .record_click(RecordClick::Expand)
        .expand(Infolist::new().components((TextEntry::new(Post::excerpt).label("Excerpt"),)))
        .expand_single()
        .to_schema();
    vec![Built::table(grouped), Built::table(expanding)]
}

fn relation_manager_actions() -> Vec<Built> {
    let table = |header: HeaderActions<Posts>, rows: Actions<Posts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .to_schema();
        table.header_actions = header
            .iter()
            .map(|action| action.action().to_schema("post").into())
            .collect();
        table.record_actions = ActionsSpec::from(rows).to_schema();
        table
    };
    vec![
        Built::table(table(
            HeaderActions::new().add::<CreateAction>().add::<AttachAction>(),
            Actions::new().add::<EditAction>().add::<DetachAction>(),
        )),
        Built::table(table(
            HeaderActions::new().add::<AssociateAction>(),
            Actions::new().add::<DeleteAction>().add::<DissociateAction>(),
        )),
    ]
}

fn soft_deletes() -> Vec<Built> {
    let table = |actions: Actions<TrashedPosts>, bulk: BulkActions<TrashedPosts>| {
        let mut table = Table::<Post>::new()
            .columns((TextColumn::new(Post::title),))
            .filters((TrashedFilter::new(),))
            .filters_layout(FiltersLayout::AboveContent)
            .to_schema();
        table.record_actions = ActionsSpec::from(actions).to_schema();
        table.toolbar_actions = BulkActionsSpec::from(bulk).to_schema();
        table
    };
    vec![
        Built::table(table(
            Actions::new()
                .add::<DeleteAction>()
                .add::<RestoreAction>()
                .add::<ForceDeleteAction>(),
            BulkActions::new(),
        )),
        Built::table(table(
            Actions::new(),
            BulkActions::new()
                .add::<DeleteBulkAction>()
                .add::<RestoreBulkAction>()
                .add::<ForceDeleteBulkAction>(),
        )),
    ]
}

fn select_choices() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((Select::new(Post::status)
                    .options([("draft", "Draft"), ("published", "Published")])
                    .descriptions([("draft", "Only the staff can read it.")])
                    .icons([("published", Icon::Globe)])
                    .searchable()
                    .empty_message("No such status.")
                    .position(SelectPosition::Top)
                    .prefix("Now")
                    .suffix_icon(Icon::Info),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Select::new(Post::tags)
                    .options([("rust", "Rust"), ("ops", "Operations")])
                    .multiple()
                    .reorderable(),))
                .to_schema(),
        ),
        Built::form(
            Form::<Post>::new()
                .components((Select::relationship(Post::author_id, Staff::name)
                    .label("Author")
                    .option_image_with(|_: &Staff| Some("/storage/avatars/ada.png".to_owned()))
                    .search_debounce(Duration::from_millis(500))
                    .create_option_form()
                    .edit_option_form(),))
                .to_schema(),
        ),
    ]
}

fn choice_defaults() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                Select::new(Post::author_id)
                    .label("Author")
                    .options([(1, "Ada"), (2, "Grace")])
                    .default(2),
                Radio::new(Post::reading_time)
                    .options([(5, "Five minutes"), (10, "Ten minutes")])
                    .default(5),
            ))
            .to_schema(),
    )]
}

fn zero_limits() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                TagsInput::new(Post::tags).max_items(0),
                Repeater::new(Post::credits)
                    .max_items(0)
                    .schema(|item: Form<Credit>| item.components((TextInput::new(Credit::name).required(),))),
            ))
            .to_schema(),
    )]
}

fn repeated_setters() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((
                TextInput::new(Post::category)
                    .max_length(40)
                    .max_length(20)
                    .datalist(["Rust"])
                    .datalist(["Laravel"]),
                DatePicker::new(Post::embargo_on)
                    .min_date(civil::date(2026, 1, 1))
                    .min_date(civil::date(2025, 1, 1))
                    .max_date(civil::date(2026, 12, 31))
                    .max_date(civil::date(2027, 6, 30)),
                TagsInput::new(Post::tags)
                    .suggestions(["rust"])
                    .suggestions(["ops"])
                    .default(["rust"]),
            ))
            .to_schema(),
    )]
}

fn select_search_results() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((Select::new(Post::category)
                .search_results_with(|search: String| async move { Ok([(search.clone(), search)]) })
                .option_label_with(|category: String| async move { Ok(Some(category)) }),))
            .to_schema(),
    )]
}

fn codes() -> Vec<Built> {
    vec![
        Built::form(
            Form::<Post>::new()
                .components((
                    Select::country(Post::category)
                        .label("Country")
                        .only(["SG", "TH", "VN"])
                        .preferred(["VN"]),
                    Select::time_zone(Post::slug)
                        .label("Time zone")
                        .only(["Asia/Ho_Chi_Minh", "UTC"]),
                    Select::currency(Post::status).label("Currency").only(["VND", "USD"]),
                    Select::language(Post::tags)
                        .label("Languages")
                        .multiple()
                        .only(["en", "vi"]),
                ))
                .to_schema(),
        ),
        Built::table(
            Table::<Post>::new()
                .columns((
                    TextColumn::new(Post::title),
                    TextColumn::new(Post::category).label("Country").country_name(),
                    TextColumn::new(Post::slug).label("Time zone").time_zone_name(),
                    TextColumn::new(Post::status).label("Currency").currency_name(),
                    TextColumn::new(Post::tags).label("Languages").language_name(),
                ))
                .to_schema(),
        ),
        Built::infolist(
            Infolist::<Post>::new()
                .components((
                    TextEntry::new(Post::keywords).label("Country").country_name(),
                    TextEntry::new(Post::slug).label("Time zone").time_zone_name(),
                    TextEntry::new(Post::status).label("Currency").currency_name(),
                    TextEntry::new(Post::tags).label("Languages").language_name(),
                ))
                .to_schema(),
        ),
    ]
}

mod morphs {
    use laravel::model::{MorphTo, MorphType, model, morph};

    #[model]
    pub struct Article {
        pub id: i64,
        pub title: String,
    }

    #[model]
    pub struct Meetup {
        pub id: i64,
        pub title: String,
    }

    #[morph]
    pub enum Leadable {
        Article(Article),
        Meetup(Meetup),
    }

    #[model]
    pub struct Newsletter {
        pub id: i64,
        pub lead_type: Option<MorphType<Leadable>>,
        pub lead_id: Option<i64>,

        #[morph_to]
        pub lead: MorphTo<Option<Leadable>>,
    }

    #[model]
    pub struct Banner {
        pub id: i64,
        pub target_type: MorphType<Leadable>,
        pub target_id: i64,

        #[morph_to]
        pub target: MorphTo<Leadable>,
    }
}

fn morph_to_select() -> Vec<Built> {
    use morphs::{Article, Banner, Meetup, Newsletter};

    vec![
        Built::form(
            Form::<Newsletter>::new()
                .components((MorphToSelect::new(
                    Newsletter::lead_type,
                    Newsletter::lead_id,
                    (
                        MorphToSelectType::new(Article::title),
                        MorphToSelectType::new(Meetup::title).label("Event"),
                    ),
                ),))
                .to_schema(),
        ),
        Built::form(
            Form::<Banner>::new()
                .components((MorphToSelect::new(
                    Banner::target_type,
                    Banner::target_id,
                    (MorphToSelectType::new(Article::title),),
                )
                .label("Opens")
                .placeholder("Search the archive")
                .hint("Articles alone")
                .helper_text(Text::markdown(
                    "Readers land on [the archive](https://theforge.test/archive) from the banner.",
                )),))
                .to_schema(),
        ),
    ]
}

fn tree_select() -> Vec<Built> {
    vec![Built::form(
        Form::<Post>::new()
            .components((Select::tree(Post::author_id, Staff::name, Staff::id)
                .label("Mentor")
                .expanded(),))
            .to_schema(),
    )]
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
    fn label(&self) -> halogen::i18n::Label {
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
    let start = civil::date(2026, 11, day)
        .to_zoned_datetime(TimeZone::UTC)
        .expect("a day in UTC");
    let mut value = TrendValue::new(start, Interval::Week, aggregate);
    value.partial = partial;
    value
}

fn chart_widgets() -> Vec<Built> {
    let news = [week(23, 3.0, false), week(30, 5.0, true)];
    vec![
        Built::data([(
            "posts-per-week",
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
        )]),
        Built::data([
            (
                "posts-by-section",
                serde_json::to_value(
                    ChartWidget::polar_area()
                        .labels(["News", "Tutorials"])
                        .dataset(Dataset::new("Posts", [8.0, 3.0])),
                )
                .unwrap(),
            ),
            (
                "reading",
                serde_json::to_value(
                    ChartWidget::radar()
                        .labels(["News", "Tutorials", "Opinion"])
                        .dataset(Dataset::new("Views", [120.0, 80.0, 40.0])),
                )
                .unwrap(),
            ),
            (
                "talks",
                serde_json::to_value(
                    ChartWidget::bubble().dataset(Dataset::bubbles("Talks", [(20.0, 40.0, 3.0), (45.0, 90.0, 5.0)])),
                )
                .unwrap(),
            ),
        ]),
        Built::data([(
            "audience-growth",
            serde_json::to_value(
                ChartWidget::line().empty_state(
                    WidgetEmptyState::new("No subscribers yet")
                        .description("Readers who subscribe show here.")
                        .action("Add a subscriber", "/admin/subscribers/create"),
                ),
            )
            .unwrap(),
        )]),
        Built::data([(
            "posts-overview",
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
        )]),
    ]
}

fn stat_values() -> Vec<Built> {
    let at = |text: &str| text.parse::<Timestamp>().unwrap();
    vec![Built::data([(
        "backups-overview",
        json!({
            "stats": [
                Stat::new("Archives", Formatted::bytes(1_250_000_000))
                    .description("Newest on :newest, after :took")
                    .description_value("newest", Formatted::date(at("2026-12-17T09:30:00Z")))
                    .description_value("took", Formatted::duration(std::time::Duration::from_secs(125))),
                Stat::new("Ends at", Formatted::time(at("2026-12-17T21:00:00Z"))),
            ],
        }),
    )])]
}

fn stat_progress() -> Vec<Built> {
    vec![Built::data([(
        "audience-overview",
        json!({
            "stats": [
                Stat::new("Seats reserved", 52).color(Color::Info).target(80),
                Stat::new("Costs", "1800.50")
                    .money("eur")
                    .target("2000")
                    .lower_is_better(),
                Stat::new("Refunds", 1999).minor_units().money("USD").target(2500),
                Stat::new("Delivered", 0).target(0),
            ],
        }),
    )])]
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

    fn title() -> halogen::i18n::Label {
        "Newsroom".into()
    }
}

impl Dashboard for Newsroom {
    type Filters = NewsroomFilters;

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

    fn title() -> halogen::i18n::Label {
        "Desk".into()
    }
}

impl Dashboard for Desk {
    type Filters = NewsroomFilters;

    const SHOULD_PERSIST_FILTERS: bool = true;
    const HAS_FILTERS_IN_MODAL: bool = true;

    fn filters(form: Form<NewsroomFilters>) -> Form<NewsroomFilters> {
        form.components((section(),))
    }

    fn widgets(widgets: Widgets<Editor, NewsroomFilters>) -> Widgets<Editor, NewsroomFilters> {
        widgets
    }
}

fn dashboards() -> Vec<Built> {
    vec![
        Built::dashboard(
            dashboard_schema::<Newsroom>(),
            [("posts-overview", json!({ "stats": [Stat::new("Published", 112)] }))],
        ),
        Built::dashboard(
            dashboard_schema::<Desk>(),
            [("pending-comments", json!({ "stats": [Stat::new("Pending", 4)] }))],
        ),
    ]
}

support::model!(HttpLogEntry { id: i64, path: String });

/// A resource whose model's name has several words and an acronym, which Rust spells as one word (`HttpLogEntry`, the
/// API Guidelines' C-CASE) and Go in one case (`HTTPLogEntry`): its slug and labels derive from the name as
/// `#[halogen::resource]` derives them, which the contract's naming rule makes the same in every language.
fn http_log_entries() -> schema::Resource {
    let labels = Labels::new("HttpLogEntry");
    schema::Resource {
        slug: labels.slug,
        model_label: labels.model_label.text(),
        plural_model_label: labels.plural_model_label.text(),
        navigation_label: labels.navigation_label.text(),
        record_route_key_name: "id".into(),
        table: Table::<HttpLogEntry>::new()
            .columns((TextColumn::new(HttpLogEntry::path),))
            .to_schema(),
        ..schema::Resource::default()
    }
}

fn resource_names() -> Vec<Built> {
    vec![Built::resource(http_log_entries())]
}

fn record_navigation() -> Vec<Built> {
    vec![Built::resource(schema::Resource {
        without_record_navigation: true,
        ..http_log_entries()
    })]
}

fn open_to_ai() -> Vec<Built> {
    vec![Built::resource(schema::Resource {
        open_to_ai: true,
        ..http_log_entries()
    })]
}

/// A declaration: the name of the corpus file whose cases it builds, without `.json`, and what Rust's builders give
/// for each of them.
pub type Declaration = (&'static str, fn() -> Vec<Built>);

/// Rust's declaration of each corpus file that it builds.
pub fn declarations() -> Vec<Declaration> {
    vec![
        ("text-input", text_input),
        ("textarea", textarea),
        ("select", select),
        ("toggle", toggle),
        ("date-time-picker", date_time_picker),
        ("date-time-picker-wall-time", wall_time_picker),
        ("checkbox", checkbox),
        ("live-fields", live_fields),
        ("save-buttons", save_buttons),
        ("conditions", conditions),
        ("select-parents", select_parents),
        ("choice-parents", choice_parents),
        ("checkbox-list", checkbox_list),
        ("radio", radio),
        ("hidden", hidden),
        ("toggle-buttons", toggle_buttons),
        ("tags-input", tags_input),
        ("key-value", key_value),
        ("color-picker", color_picker),
        ("icon-picker", icon_picker),
        ("phone-input", phone_input),
        ("text-details", text_details),
        ("money-input", money_input),
        ("choice-details", choice_details),
        ("time-picker", time_picker),
        ("date-time-picker-calendar", date_time_picker_calendar),
        ("time-picker-steps", time_picker_steps),
        ("date-range-picker", date_range_picker),
        ("slider", slider),
        ("code-editor", code_editor),
        ("file-upload", file_upload),
        ("file-upload-handling", file_upload_handling),
        ("rich-editor", rich_editor),
        ("rich-editor-tools", rich_editor_tools),
        ("rich-editor-content", rich_editor_content),
        ("rich-editor-collaborative", rich_editor_collaborative),
        ("markdown-editor", markdown_editor),
        ("markdown-editor-attachments", markdown_editor_attachments),
        ("repeater", repeater),
        ("builder", builder),
        ("list-items", list_items),
        ("list-modes", list_modes),
        ("form-layouts", layouts),
        ("related-records", related_records),
        ("layout-options", layout_options),
        ("section-actions", section_actions),
        ("form-actions", form_actions),
        ("field-state", field_state),
        ("field-presentation", field_presentation),
        ("ai-access", ai_access),
        ("text-entry", text_entry),
        ("icon-entry", icon_entry),
        ("image-entry", image_entry),
        ("file-entry", file_entry),
        ("openable-images", openable_images),
        ("progress-entry", progress_entry),
        ("sparkline-entry", sparkline_entry),
        ("key-value-entry", key_value_entry),
        ("repeatable-entry", repeatable_entry),
        ("infolist-layouts", infolist_layouts),
        ("infolist-section-actions", infolist_section_actions),
        ("entry-presentation", entry_presentation),
        ("text-column", text_column),
        ("text-column-icons", text_column_icons),
        ("icon-column", icon_column),
        ("icon-column-labels", icon_column_labels),
        ("progress-column", progress_column),
        ("record-currency", record_currency),
        ("minor-units", minor_units),
        ("sparkline-column", sparkline_column),
        ("column-details", column_details),
        ("image-column", image_column),
        ("column-presentation", column_presentation),
        ("filters", filters),
        ("filter-layouts", filter_layouts),
        ("filter-forms", filter_forms),
        ("date-ranges", date_ranges),
        ("tables", tables),
        ("record-actions", record_actions),
        ("action-presentation", action_presentation),
        ("toolbar-actions", toolbar_actions),
        ("table-layout", table_layout),
        ("table-pagination", table_pagination),
        ("table-lazy-loaded", table_lazy_loaded),
        ("saved-views", saved_views),
        ("table-chrome", table_chrome),
        ("table-cards", table_cards),
        ("table-query", table_query),
        ("summaries", summaries),
        ("icon-counts", icon_counts),
        ("lazy-column-state", lazy_column_state),
        ("table-options", table_options),
        ("relation-manager-actions", relation_manager_actions),
        ("select-choices", select_choices),
        ("choice-defaults", choice_defaults),
        ("zero-limits", zero_limits),
        ("repeated-setters", repeated_setters),
        ("select-search-results", select_search_results),
        ("codes", codes),
        ("morph-to-select", morph_to_select),
        ("tree-select", tree_select),
        ("chart-widgets", chart_widgets),
        ("stat-values", stat_values),
        ("stat-progress", stat_progress),
        ("dashboards", dashboards),
        ("table-counts", table_counts),
        ("editable-columns", editable_columns),
        ("one-time-code-input", one_time_code_input),
        ("soft-deletes", soft_deletes),
        ("resource-names", resource_names),
        ("record-navigation", record_navigation),
        ("open-to-ai", open_to_ai),
        ("optimistic-actions", optimistic_actions),
        ("reordering", reordering),
        ("tree", tree),
        ("board", board),
        ("calendar", calendar),
        ("custom-colors", custom_colors),
        ("select-column-relationship", select_column_relationship),
        ("cell-links", cell_links),
        ("record-peek", record_peek),
    ]
}
