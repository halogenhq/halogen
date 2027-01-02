//! A nested resource's records on the pages of others: in hand-written relation managers, on its parent's pages and on
//! another model's, and in the fields, filters, columns and entries that relate them. The Forge shows its nested lists
//! through `RelationManagers::resource`, and relates them from their parent alone.

use std::collections::HashMap;

use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, FormData, Select, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::testing::EntryName;
use halogen::testing::prelude::*;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, TableWidget, Widget, Widgets};
use halogen::{Dashboard, Panel, PanelPage, any_user};
use laravel::db::Builder;
use laravel::model::{BelongsTo, HasMany, create, model};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/nested_managers");

#[model]
pub struct Programme {
    pub id: i64,
    pub name: String,
    pub is_embargoed: bool,
    #[has_many]
    pub talks: HasMany<Talk>,
}

#[model]
pub struct Speaker {
    pub id: i64,
    pub name: String,
    #[has_many]
    pub talks: HasMany<Talk>,
}

#[model]
pub struct Talk {
    pub id: i64,
    pub programme_id: i64,
    pub speaker_id: i64,
    pub title: String,
    #[belongs_to]
    pub programme: BelongsTo<Programme>,
}

#[model]
pub struct Recording {
    pub id: i64,
    pub talk_id: i64,
    #[belongs_to]
    pub talk: BelongsTo<Talk>,
}

// Each talk's value is how many talks the call reads.
async fn read_together(ids: Vec<i64>) -> laravel::Result<HashMap<i64, usize>> {
    let count = ids.len();
    Ok(ids.into_iter().map(|id| (id, count)).collect())
}

macro_rules! open_policy {
    ($policy:ident, $model:ty) => {
        pub struct $policy;

        impl $policy {
            pub fn view_any(_user: &User) -> bool {
                true
            }
            pub fn view(_user: &User, _record: &$model) -> bool {
                true
            }
            pub fn create(_user: &User) -> bool {
                true
            }
            pub fn update(_user: &User, _record: &$model) -> bool {
                true
            }
            pub fn delete(_user: &User, _record: &$model) -> bool {
                true
            }
        }
    };
}

open_policy!(ProgrammePolicy, Programme);
open_policy!(SpeakerPolicy, Speaker);
open_policy!(TalkPolicy, Talk);
open_policy!(RecordingPolicy, Recording);

#[halogen::resource(model = Programme, policy = ProgrammePolicy, user = User)]
impl halogen::ResourceHooks for ProgrammeResource {
    fn query(query: Builder<Programme>, _user: Option<&User>, _: &()) -> Builder<Programme> {
        query.filter(Programme::is_embargoed.eq(false))
    }

    fn form(form: Form<Programme>) -> Form<Programme> {
        form.components((TextInput::new(Programme::name).required(),))
    }

    fn table(table: Table<Programme>) -> Table<Programme> {
        table.columns((TextColumn::new(Programme::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ProgrammeTalksRelationManager>()
    }
}

#[halogen::resource(model = Speaker, policy = SpeakerPolicy, user = User)]
impl halogen::ResourceHooks for SpeakerResource {
    fn form(form: Form<Speaker>) -> Form<Speaker> {
        form.components((TextInput::new(Speaker::name).required(),))
    }

    fn table(table: Table<Speaker>) -> Table<Speaker> {
        table.columns((TextColumn::new(Speaker::name),))
    }

    fn infolist(infolist: Infolist<Speaker>) -> Infolist<Speaker> {
        infolist.components((
            TextEntry::count(Speaker::talks),
            TextEntry::relationship(Speaker::talks, Talk::title),
        ))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<SpeakerTalksRelationManager>()
    }
}

#[halogen::resource(
    model = Talk,
    policy = TalkPolicy,
    user = User,
    parent = ProgrammeResource,
    parent_relationship = Talk::programme
)]
impl halogen::ResourceHooks for TalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((
            TextColumn::new(Talk::title),
            TextColumn::loaded("read_together", |talk: &Talk| talk.id, read_together),
        ))
    }
}

#[halogen::resource(model = Recording, policy = RecordingPolicy, user = User)]
impl halogen::ResourceHooks for RecordingResource {
    fn form(form: Form<Recording>) -> Form<Recording> {
        form.components((Select::relationship(Recording::talk_id, Talk::title)
            .required()
            .edit_option_form()
            .table_select::<TalkResource>(),))
    }

    fn table(table: Table<Recording>) -> Table<Recording> {
        table
            .columns((TextColumn::relationship(Recording::talk, Talk::title),))
            .filters((SelectFilter::relationship(Recording::talk, Talk::title),))
    }

    fn infolist(infolist: Infolist<Recording>) -> Infolist<Recording> {
        infolist.components((TextEntry::relationship(Recording::talk, Talk::title),))
    }
}

#[halogen::relation_manager(relationship = Programme::talks, user = User)]
impl halogen::RelationManagerHooks for ProgrammeTalksRelationManager {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((
            TextColumn::new(Talk::title),
            TextColumn::loaded("read_together", |talk: &Talk| talk.id, read_together),
        ))
    }
}

#[halogen::relation_manager(relationship = Speaker::talks, user = User)]
impl halogen::RelationManagerHooks for SpeakerTalksRelationManager {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::title),))
    }
}

#[derive(Widget)]
struct TalkCount;

impl Widget for TalkCount {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let talks = context.scope::<Talk>(Talk::query()).count().await?;
        Ok(StatsOverviewWidget::new([Stat::new("Talks", talks)]))
    }
}

#[derive(Widget)]
struct TalkTable;

impl Widget for TalkTable {
    type User = User;
    type Filters = ();
    type Content = TableWidget<TalkResource>;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<TableWidget<TalkResource>> {
        Ok(TableWidget::new())
    }
}

struct Home;

impl PanelPage for Home {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<TalkCount>().add::<TalkTable>()
    }
}

fn desk() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ProgrammeResource>()
            .resource::<SpeakerResource>()
            .resource::<TalkResource>()
            .resource::<RecordingResource>()
            .dashboard::<Home>(),
    )
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

fn titles(records: Option<&Value>) -> Vec<&str> {
    records
        .and_then(Value::as_array)
        .expect("the manager's records")
        .iter()
        .filter_map(|record| record["title"].as_str())
        .collect()
}

fn read_with(records: Option<&Value>) -> Vec<&Value> {
    records
        .and_then(Value::as_array)
        .expect("the records")
        .iter()
        .map(|record| &record["read_together"])
        .collect()
}

fn labels(options: &TestResponse) -> Vec<String> {
    options
        .assert_options()
        .into_iter()
        .map(|option| option.label)
        .collect()
}

struct Season {
    spring: Programme,
    ann: Speaker,
    borrowing: Talk,
    unannounced: Talk,
}

// Ann's talks are one of each programme, and the user reaches the spring's alone.
async fn season() -> laravel::Result<Season> {
    let spring = create!(Programme {
        name: "Spring",
        is_embargoed: false
    })
    .await?;
    let autumn = create!(Programme {
        name: "Autumn",
        is_embargoed: true
    })
    .await?;
    let ann = create!(Speaker { name: "Ann" }).await?;
    let bao = create!(Speaker { name: "Bao" }).await?;
    let talk = async |programme: &Programme, speaker: &Speaker, title: &str| {
        create!(Talk {
            programme_id: programme.id,
            speaker_id: speaker.id,
            title
        })
        .await
    };
    let borrowing = talk(&spring, &ann, "Borrowing").await?;
    talk(&spring, &bao, "Channels").await?;
    let unannounced = talk(&autumn, &ann, "Unannounced").await?;
    Ok(Season {
        spring,
        ann,
        borrowing,
        unannounced,
    })
}

#[laravel::test(app = desk)]
async fn a_manager_over_a_nested_resource_lists_its_owners_records(app: Application) -> laravel::Result<()> {
    let Season { spring, ann, .. } = season().await?;

    let of_programme = app
        .halogen::<User>()
        .relation_manager::<ProgrammeResource, ProgrammeTalksRelationManager>(spring.id);
    let page = of_programme.page().acting_as(&EDITOR).await.assert_halogen();
    let mut listed = titles(page.prop(&format!("{}.records.data", of_programme.prop())));
    listed.sort_unstable();
    assert_eq!(listed, ["Borrowing", "Channels"]);

    // A talk opens under its programme alone, so the speaker's page leaves out the one of a programme that the user
    // doesn't reach.
    let of_speaker = app
        .halogen::<User>()
        .relation_manager::<SpeakerResource, SpeakerTalksRelationManager>(ann.id);
    let page = of_speaker.page().acting_as(&EDITOR).await.assert_halogen();
    let listed = titles(page.prop(&format!("{}.records.data", of_speaker.prop())));
    assert_eq!(listed, ["Borrowing"]);
    Ok(())
}

#[laravel::test(app = desk)]
async fn an_entry_shows_a_nested_resources_records(app: Application) -> laravel::Result<()> {
    let season = season().await?;
    let recording = create!(Recording {
        talk_id: season.borrowing.id
    })
    .await?;
    let panel = app.halogen::<User>();

    panel
        .show::<RecordingResource>(recording.id)
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .resource::<RecordingResource>()
        .assert_infolist_entry_state(EntryName::relationship(Recording::talk, Talk::title), "Borrowing");
    panel
        .show::<SpeakerResource>(season.ann.id)
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .resource::<SpeakerResource>()
        .assert_infolist_entry_state(EntryName::relationship(Speaker::talks, Talk::title), ["Borrowing"])
        .assert_infolist_entry_state(EntryName::computed("talks_count"), 1);
    Ok(())
}

#[laravel::test(app = desk)]
async fn an_entry_leaves_blank_a_record_whose_parent_is_out_of_reach(app: Application) -> laravel::Result<()> {
    let recording = create!(Recording {
        talk_id: season().await?.unannounced.id
    })
    .await?;
    app.halogen::<User>()
        .show::<RecordingResource>(recording.id)
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .resource::<RecordingResource>()
        .assert_infolist_entry_state(EntryName::relationship(Recording::talk, Talk::title), Value::Null);
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_select_offers_a_nested_resources_records(app: Application) -> laravel::Result<()> {
    let season = season().await?;
    let panel = app.halogen::<User>();

    let options = panel
        .options::<RecordingResource>(Recording::talk_id)
        .acting_as(&EDITOR)
        .await;
    assert_eq!(labels(&options), ["Borrowing", "Channels"]);
    let refused = FormData::new().set(Recording::talk_id, season.unannounced.id);
    panel
        .store::<RecordingResource>(refused)
        .acting_as(&EDITOR)
        .await
        .assert_invalid(&["talk_id"]);
    let offered = FormData::new().set(Recording::talk_id, season.borrowing.id);
    panel.store::<RecordingResource>(offered).acting_as(&EDITOR).await;
    assert_eq!(Recording::query().count().await?, 1);
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_selects_table_lists_a_nested_resources_records(app: Application) -> laravel::Result<()> {
    season().await?;
    let table: Value = app
        .halogen::<User>()
        .select_table::<RecordingResource>(Recording::talk_id)
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .json();
    let mut listed = titles(table.pointer("/records/data"));
    listed.sort_unstable();
    assert_eq!(listed, ["Borrowing", "Channels"]);
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_list_filters_by_a_nested_resources_records(app: Application) -> laravel::Result<()> {
    let season = season().await?;
    let recording = create!(Recording {
        talk_id: season.borrowing.id
    })
    .await?;
    let panel = app.halogen::<User>();

    let options = panel
        .filter_options::<RecordingResource>("talk")
        .acting_as(&EDITOR)
        .await;
    assert_eq!(labels(&options), ["Borrowing", "Channels"]);
    let list = panel
        .filter_relationship(Recording::talk, season.borrowing.id)
        .index::<RecordingResource>()
        .acting_as(&EDITOR)
        .await
        .assert_halogen();
    assert_eq!(list.prop("records.data.0.id"), Some(&Value::from(recording.id)));
    assert_eq!(list.prop("records.data.0.talk__title"), Some(&Value::from("Borrowing")));
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_dashboards_widgets_read_a_nested_resources_records(app: Application) -> laravel::Result<()> {
    season().await?;
    let page = app.get("/admin").acting_as(&EDITOR).await.assert_halogen();
    let counted = page.widget_data::<TalkCount>().await;
    assert_eq!(counted.stats[0].value, 2);
    let table = page
        .assert_widget_visible::<TalkTable>()
        .reload_only(&["widget:talk-table"])
        .await;
    let mut listed = titles(table.prop("widget:talk-table.records.data"));
    listed.sort_unstable();
    assert_eq!(listed, ["Borrowing", "Channels"]);
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_loaded_column_comes_with_the_rows_of_a_manager_and_of_a_widget(app: Application) -> laravel::Result<()> {
    let Season { spring, .. } = season().await?;
    let of_programme = app
        .halogen::<User>()
        .relation_manager::<ProgrammeResource, ProgrammeTalksRelationManager>(spring.id);
    let page = of_programme.page().acting_as(&EDITOR).await.assert_halogen();
    let records = page.prop(&format!("{}.records.data", of_programme.prop()));
    assert_eq!(read_with(records), [2, 2], "one call reads the page");

    let dashboard = app.get("/admin").acting_as(&EDITOR).await.assert_halogen();
    let table = dashboard.reload_only(&["widget:talk-table"]).await;
    assert_eq!(read_with(table.prop("widget:talk-table.records.data")), [2, 2]);
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_nested_resources_record_opens_and_changes_under_its_parent_alone(app: Application) -> laravel::Result<()> {
    let season = season().await?;
    let panel = app.halogen::<User>();

    for page in ["", &format!("/{}", season.borrowing.id)] {
        app.get(format!("/admin/talks{page}"))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
    for talk in [&season.borrowing, &season.unannounced] {
        panel
            .edit_option_form::<RecordingResource>(Recording::talk_id, talk.id)
            .acting_as(&EDITOR)
            .await
            .assert_forbidden();
        panel
            .update_option::<RecordingResource, Talk>(
                Recording::talk_id,
                talk.id,
                FormData::new().set(Talk::title, "Taken"),
            )
            .from("/admin/recordings")
            .acting_as(&EDITOR)
            .await
            .assert_redirect_to("/admin/recordings");
    }
    assert!(!Talk::query().filter(Talk::title.eq("Taken")).exists().await?);
    Ok(())
}
