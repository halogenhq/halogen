//! A record whose title column holds a value for each content locale is named by the value that a translated column of
//! the list shows, wherever the panel names it. The Forge names no record by such a column.

use halogen::entries::{Infolist, TextEntry};
use halogen::events::RecordDeleted;
use halogen::export::ExportAction;
use halogen::form::{Form, FormData, Select, TextInput};
use halogen::relation_manager::{AssociateAction, HeaderActions, RelationManagers};
use halogen::table::{Group, SelectFilter, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{FakeTranslations, FixtureNotification, assert_panel_boots};
use halogen::{Panel, any_user};
use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, create, model};
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use laravel::{event, queue, storage};
use serde::de::{Deserialize, Deserializer, Error as _};
use serde_json::{Value, json};

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/translated_titles");

#[model]
pub struct Track {
    pub id: i64,
    #[default]
    pub title: Json<Value>,
    #[default]
    pub notes: Option<Json<Value>>,
    #[has_many]
    pub talks: HasMany<Talk>,
}

#[model]
pub struct Talk {
    pub id: i64,
    #[default]
    pub track_id: i64,
    #[default]
    pub title: Json<Value>,
    #[default]
    pub room: String,
    #[belongs_to]
    pub track: BelongsTo<Track>,
}

macro_rules! open_policy {
    ($policy:ident, $model:ty) => {
        // The fake driver writes a translation through it, which nothing here does.
        impl<'de> Deserialize<'de> for $model {
            fn deserialize<D: Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
                Err(D::Error::custom("no translation is written"))
            }
        }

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

open_policy!(TrackPolicy, Track);
open_policy!(TalkPolicy, Talk);

impl TalkPolicy {
    pub fn nobody(_user: &User) -> bool {
        false
    }
}

#[halogen::resource(model = Track, policy = TrackPolicy, user = User, record_title_attribute = Track::title)]
impl halogen::ResourceHooks for TrackResource {
    fn form(form: Form<Track>) -> Form<Track> {
        form.components((TextInput::new(Track::title).translatable(),))
    }

    fn table(table: Table<Track>) -> Table<Track> {
        table.columns((TextColumn::new(Track::title).translatable(),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<TalksRelationManager>()
    }
}

#[halogen::relation_manager(
    relationship = Track::talks,
    foreign_key = Talk::track_id,
    record_title_attribute = Talk::title,
    user = User
)]
impl halogen::RelationManagerHooks for TalksRelationManager {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).translatable(), TextInput::new(Talk::room)))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::room),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AssociateAction>()
    }
}

#[halogen::resource(
    model = Talk,
    policy = TalkPolicy,
    user = User,
    record_title_attribute = Talk::title,
    globally_searchable_attributes = [Talk::room, Talk::title]
)]
impl halogen::ResourceHooks for TalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((
            TextInput::new(Talk::title).translatable(),
            TextInput::new(Talk::room),
            Select::relationship(Talk::track_id, Track::title),
        ))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table
            .columns((TextColumn::new(Talk::room),))
            .filters((SelectFilter::relationship(Talk::track, Track::title),))
            .groups([Group::relationship(Talk::track, Track::title)])
    }
}

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User, record_title_attribute = Talk::title)]
impl halogen::ResourceHooks for UntitledTalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((
            TextInput::new(Talk::title)
                .translatable()
                .visible_for(TalkPolicy::nobody),
            TextInput::new(Talk::room),
        ))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::room),))
    }
}

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User, record_title_attribute = Talk::title)]
impl halogen::ResourceHooks for RetitledTalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).translatable(), TextInput::new(Talk::room)))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::room),))
    }

    async fn mutate_before_fill(data: &mut FormData<Talk>, _record: &Talk, _user: &User) -> laravel::Result<()> {
        data.insert(Talk::title, json!({ "en": "Changed" }));
        Ok(())
    }
}

fn translated(panel: Panel<User>) -> Panel<User> {
    panel
        .renderer::<Fixture>()
        .content_locale("en", "English")
        .content_locale("vi", "Tiếng Việt")
        .translation_driver(
            FakeTranslations::new()
                .translates(Track::title)
                .translates(Talk::title)
                .fallback("en"),
        )
}

fn app_of(panel: Panel<User>) -> Application {
    support::configure(translated(panel))
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn conference() -> Application {
    app_of(
        Panel::new(any_user::<User>)
            .resource::<TrackResource>()
            .resource::<TalkResource>(),
    )
}

async fn talk(title: Value) -> laravel::Result<Talk> {
    let track = create!(Track {
        title: Json(json!({ "en": "Backend", "vi": "Máy chủ" }))
    })
    .await?;
    create!(Talk {
        track_id: track.id,
        title: Json(title),
        room: "Lotus"
    })
    .await
}

#[laravel::test(app = conference)]
async fn a_record_is_named_by_its_title_in_the_shown_locale(app: Application) -> laravel::Result<()> {
    for (title, named) in [
        (json!({ "en": "Queues", "vi": "Hàng đợi" }), "Hàng đợi"),
        (json!({ "en": "Queues" }), "Queues"),
        (json!({ "fr": "Files" }), ""),
    ] {
        let talk = talk(title).await?;
        for page in ["", "/edit"] {
            app.get(format!("/admin/talks/{}{page}?locale=vi", talk.id))
                .acting_as(&EDITOR)
                .await
                .assert_ok()
                .assert_halogen()
                .equals("record.$title", named);
        }
        app.get(format!(
            "/admin/tracks/{}/relations/talks/{}?locale=vi",
            talk.track_id, talk.id
        ))
        .header("accept", "application/json")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_json_path("record.$title", named);
        app.get(format!("/admin/tracks/{}/edit?locale=vi", talk.track_id))
            .acting_as(&EDITOR)
            .await
            .assert_ok()
            .assert_halogen()
            .equals("record.$title", "Máy chủ");
        app.get("/admin/talks?locale=vi")
            .acting_as(&EDITOR)
            .await
            .assert_ok()
            .assert_halogen()
            .equals("records.data.0.$title", named);
        <TalkResource as halogen::ModelResource>::delete(&EDITOR, &talk).await?;
    }
    Ok(())
}

#[laravel::test(app = conference)]
async fn the_rest_of_the_panel_names_a_record_by_the_same_title(app: Application) -> laravel::Result<()> {
    let talk = talk(json!({ "en": "Queues", "vi": "Hàng đợi" })).await?;

    app.get("/admin/global-search?search=Lotus&locale=vi")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_json_path("0.results.0.title", "Hàng đợi");
    app.get(format!("/admin/talks/{}/edit?locale=vi", talk.id))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("optionLabels.track_id", "Máy chủ");
    app.get("/admin/talks/fields/track_id/options?locale=vi")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_json_path("0.label", "Máy chủ");

    let events = event::fake().only::<RecordDeleted>();
    app.post(format!("/admin/talks/{}/actions/delete?locale=vi", talk.id))
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(
        events.dispatched::<RecordDeleted>()[0].title.as_deref(),
        Some("Hàng đợi")
    );
    Ok(())
}

fn untitled() -> Application {
    app_of(Panel::new(any_user::<User>).resource::<UntitledTalkResource>())
}

#[laravel::test(app = untitled)]
async fn a_title_that_the_user_may_not_see_stays_out(app: Application) -> laravel::Result<()> {
    let talk = talk(json!({ "en": "Queues" })).await?;
    app.get(format!("/admin/talks/{}/edit", talk.id))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .missing("record.title")
        .missing("record.$title");
    Ok(())
}

fn retitled() -> Application {
    app_of(Panel::new(any_user::<User>).resource::<RetitledTalkResource>())
}

#[laravel::test(app = retitled)]
async fn a_hook_that_changes_the_title_names_the_record(app: Application) -> laravel::Result<()> {
    let talk = talk(json!({ "en": "Queues", "vi": "Hàng đợi" })).await?;
    app.get(format!("/admin/talks/{}/edit?locale=vi", talk.id))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.$title", "Changed");
    Ok(())
}

#[laravel::test(app = conference)]
async fn a_translated_title_sorts_and_searches_as_a_translated_column_of_the_list(
    app: Application,
) -> laravel::Result<()> {
    let mut first = None;
    for title in [
        json!({ "en": "Alpha", "vi": "Zebra" }),
        json!({ "en": "Zulu", "vi": "bộ", "fr": "Trait" }),
        json!({ "en": "Beta" }),
    ] {
        let track = create!(Track {
            title: Json(title.clone())
        })
        .await?;
        create!(Talk {
            track_id: track.id,
            title: Json(title),
            room: "Lotus"
        })
        .await?;
        first.get_or_insert(track);
    }
    let labels = async |url: &str| {
        let response = app.get(url).acting_as(&EDITOR).await;
        response.assert_ok();
        let options = response.json().as_array().cloned().unwrap_or_default();
        options.iter().map(|option| option["label"].clone()).collect::<Vec<_>>()
    };

    let options = "/admin/talks/fields/track_id/options?locale=vi";
    assert_eq!(labels(options).await, ["bộ", "Zebra", "Beta"]);
    for (search, found) in [
        ("ZEB", vec!["Zebra"]),
        ("b%E1%BB%99", vec!["bộ"]),
        ("beta", vec!["Beta"]),
        ("trait", vec![]),
    ] {
        assert_eq!(labels(&format!("{options}&search={search}")).await, found, "{search}");
    }
    let associated = format!(
        "/admin/tracks/{}/relations/talks/actions/associate/fields/records/options?locale=vi",
        first.expect("a track").id
    );
    assert_eq!(labels(&associated).await, ["bộ", "Beta"]);
    assert_eq!(labels(&format!("{associated}&search=zulu")).await, ["bộ"]);

    app.get("/admin/global-search?locale=vi&search=beta")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_json_path("0.results.0.title", "Beta");
    assert!(labels("/admin/global-search?locale=vi&search=trait").await.is_empty());

    let grouped = app
        .get("/admin/talks?group=track__title&locale=vi")
        .acting_as(&EDITOR)
        .await;
    grouped.assert_ok();
    let page = grouped.assert_halogen();
    for (at, title) in ["bộ", "Zebra", "Beta"].into_iter().enumerate() {
        page.equals(&format!("groups.{at}.title"), title);
    }
    Ok(())
}

#[halogen::resource(
    model = Talk,
    policy = TalkPolicy,
    user = User,
    slug = "talks",
    globally_searchable_attributes = [(Talk::track, Track::title)]
)]
impl halogen::ResourceHooks for TrackedTalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::room),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((
            TextColumn::new(Talk::room),
            TextColumn::relationship(Talk::track, Track::title)
                .sortable()
                .searchable()
                .searchable_individually(),
        ))
    }

    fn infolist(infolist: Infolist<Talk>) -> Infolist<Talk> {
        infolist.components((TextEntry::relationship(Talk::track, Track::title),))
    }
}

#[halogen::resource(model = Track, policy = TrackPolicy, user = User, slug = "tracks")]
impl halogen::ResourceHooks for ProgrammeResource {
    fn form(form: Form<Track>) -> Form<Track> {
        form.components((TextInput::new(Track::title).translatable(),))
    }

    fn table(table: Table<Track>) -> Table<Track> {
        table.columns((TextColumn::relationship(Track::talks, Talk::title).searchable(),))
    }

    fn infolist(infolist: Infolist<Track>) -> Infolist<Track> {
        infolist.components((TextEntry::relationship(Track::talks, Talk::title),))
    }
}

fn programme() -> Application {
    app_of(
        Panel::new(any_user::<User>)
            .resource::<TrackedTalkResource>()
            .resource::<ProgrammeResource>(),
    )
}

#[laravel::test(app = programme)]
async fn a_translated_column_of_a_related_record_shows_sorts_and_searches_in_the_shown_locale(
    app: Application,
) -> laravel::Result<()> {
    let (mut last, mut track) = (0, 0);
    for title in [
        json!({ "en": "Alpha", "vi": "Zebra" }),
        json!({ "en": "Zulu", "vi": "bộ", "fr": "Trait" }),
        json!({ "en": "Beta" }),
    ] {
        let talk = talk_on(title).await?;
        (last, track) = (talk.id, talk.track_id);
    }
    for (query, titles) in [
        ("&sort=track__title", vec!["bộ", "Zebra", "Beta"]),
        ("&sort=-track__title", vec!["Zebra", "bộ", "Beta"]),
        ("&search=ZEB", vec!["Zebra"]),
        ("&search=beta", vec!["Beta"]),
        ("&search=trait", vec![]),
        ("&search_columns[track__title]=b%E1%BB%99", vec!["bộ"]),
    ] {
        let list = app
            .get(format!("/admin/talks?locale=vi{query}"))
            .acting_as(&EDITOR)
            .await;
        list.assert_ok();
        let page = list.assert_halogen();
        page.has_count("records.data", titles.len());
        for (at, title) in titles.into_iter().enumerate() {
            page.equals(&format!("records.data.{at}.track__title"), title);
        }
    }
    app.get(format!("/admin/talks/{last}?locale=vi"))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.track__title", "Beta");
    app.get("/admin/global-search?locale=vi&search=zebra")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_json_path_where("0.results", |found: Vec<Value>| found.len() == 1);

    let tracks = app.get("/admin/tracks?locale=vi&search=talk").acting_as(&EDITOR).await;
    tracks.assert_ok();
    tracks
        .assert_halogen()
        .equals("records.data.0.talks__title", json!(["Talk"]));
    app.get(format!("/admin/tracks/{track}?locale=vi"))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.talks__title", json!(["Talk"]));
    Ok(())
}

async fn talk_on(track: Value) -> laravel::Result<Talk> {
    let track = create!(Track { title: Json(track) }).await?;
    create!(Talk {
        track_id: track.id,
        title: Json(json!({ "en": "Talk" })),
        room: "Lotus"
    })
    .await
}

#[model(table = "talks")]
pub struct Keynote {
    pub id: i64,
    pub track_id: i64,
    #[belongs_to]
    pub track: BelongsTo<Track>,
}

open_policy!(KeynotePolicy, Keynote);

#[halogen::resource(model = Keynote, policy = KeynotePolicy, user = User)]
impl halogen::ResourceHooks for KeynoteResource {
    fn form(form: Form<Keynote>) -> Form<Keynote> {
        form.components((Select::relationship(Keynote::track_id, Track::title),))
    }

    fn table(table: Table<Keynote>) -> Table<Keynote> {
        table
            .columns((TextColumn::relationship(Keynote::track, Track::title).sortable(),))
            .cursor_paginate()
    }
}

#[test]
#[should_panic(
    expected = "`keynotes` can't sort by `track__title`: a cursor-paginated table can't sort by a translated column"
)]
fn a_cursor_never_pages_by_a_translated_column_of_a_related_record() {
    assert_panel_boots(&translated(Panel::new(any_user::<User>).resource::<KeynoteResource>()));
}

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User)]
impl halogen::ResourceHooks for PagedTalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).translatable(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table
            .columns((TextColumn::new(Talk::title).translatable().sortable(),))
            .cursor_paginate()
    }
}

#[test]
#[should_panic(expected = "can't sort by `title`: a cursor-paginated table can't sort by a translated column")]
fn a_cursor_never_pages_by_a_translated_column_of_its_records() {
    assert_panel_boots(&translated(
        Panel::new(any_user::<User>).resource::<PagedTalkResource>(),
    ));
}

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User)]
impl halogen::ResourceHooks for AnnotatedTalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::room),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::relationship(Talk::track, Track::notes).searchable(),))
    }
}

#[test]
#[should_panic(
    expected = "`talks` searches the JSON column `track__notes`, which the panel's translation driver doesn't translate"
)]
fn a_list_never_searches_a_related_json_column_that_no_driver_translates() {
    assert_panel_boots(&translated(
        Panel::new(any_user::<User>).resource::<AnnotatedTalkResource>(),
    ));
}

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User)]
impl halogen::ResourceHooks for AnnotatedSearchResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::room),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table
            .columns((TextColumn::new(Talk::room),))
            .searchable(((Talk::track, Track::notes),))
    }
}

#[test]
#[should_panic(
    expected = "`talks` searches the JSON column `track__notes`, which the panel's translation driver doesn't translate"
)]
fn a_table_never_searches_an_unshown_related_json_column_that_no_driver_translates() {
    assert_panel_boots(&translated(
        Panel::new(any_user::<User>).resource::<AnnotatedSearchResource>(),
    ));
}

#[halogen::resource(
    model = Talk,
    policy = TalkPolicy,
    user = User,
    globally_searchable_attributes = [(Talk::track, Track::notes)]
)]
impl halogen::ResourceHooks for AnnotatedPaletteResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::room),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::room),))
    }
}

#[test]
#[should_panic(
    expected = "`talks` searches the JSON column `track__notes`, which the panel's translation driver doesn't translate"
)]
fn a_global_search_never_looks_in_a_related_json_column_that_no_driver_translates() {
    assert_panel_boots(&translated(
        Panel::new(any_user::<User>).resource::<AnnotatedPaletteResource>(),
    ));
}

macro_rules! exported_talks {
    ($resource:ident $(, $queued:ident)?) => {
        #[halogen::resource(model = Talk, policy = TalkPolicy, user = User, slug = "talks")]
        impl halogen::ResourceHooks for $resource {
            fn form(form: Form<Talk>) -> Form<Talk> {
                form.components((TextInput::new(Talk::room),))
            }

            fn table(table: Table<Talk>) -> Table<Talk> {
                table.columns((
                    TextColumn::new(Talk::room),
                    TextColumn::relationship(Talk::track, Track::title).sortable(),
                ))
            }

            fn export(action: ExportAction<Talk>) -> ExportAction<Talk> {
                action$(.$queued())?
            }
        }
    };
}

exported_talks!(StreamedTalkResource);
exported_talks!(QueuedTalkResource, queued);

fn related_only() -> Application {
    app_of(
        Panel::new(any_user::<User>)
            .resource::<StreamedTalkResource>()
            .resource::<ProgrammeResource>(),
    )
}

#[laravel::test(app = related_only)]
async fn a_list_and_an_infolist_of_related_translations_offer_the_content_locales(
    app: Application,
) -> laravel::Result<()> {
    let talk = talk_on(json!({ "en": "Alpha", "vi": "Zebra" })).await?;
    let list = app.get("/admin/talks?locale=vi").acting_as(&EDITOR).await;
    list.assert_ok();
    list.assert_halogen()
        .equals("resource.table.locales.available.1.code", "vi")
        .equals("query.locale", "vi");
    app.get(format!("/admin/tracks/{}?locale=vi", talk.track_id))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("resource.infolist.locales.available.1.code", "vi");
    Ok(())
}

#[laravel::test(app = related_only)]
async fn a_list_of_related_texts_leaves_out_a_record_without_one(app: Application) -> laravel::Result<()> {
    let talk = talk_on(json!({ "en": "Alpha" })).await?;
    create!(Talk {
        track_id: talk.track_id,
        title: Json(json!({ "fr": "Exposé" })),
        room: "Orchid"
    })
    .await?;
    app.get("/admin/tracks?locale=vi")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.talks__title", json!(["Talk"]));
    Ok(())
}

async fn two_tracked_talks() -> laravel::Result<()> {
    for (room, title) in [
        ("Orchid", json!({ "en": "Alpha", "vi": "Zebra" })),
        ("Lotus", json!({ "en": "Zulu", "vi": "anh" })),
    ] {
        let track = create!(Track { title: Json(title) }).await?;
        create!(Talk {
            track_id: track.id,
            title: Json(json!({ "en": "Talk" })),
            room
        })
        .await?;
    }
    Ok(())
}

fn export_in_vietnamese() -> Value {
    json!({ "query": "locale=vi&sort=track__title", "columns": ["room", "track__title"] })
}

#[laravel::test(app = related_only)]
async fn an_export_writes_the_texts_of_related_records_in_the_locale_of_the_list(
    app: Application,
) -> laravel::Result<()> {
    two_tracked_talks().await?;
    let started = app
        .post("/admin/talks/exports")
        .json(export_in_vietnamese())
        .header("x-inertia", "true")
        .acting_as(&EDITOR)
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link to the file");
    let file = app.get(link).acting_as(&EDITOR).await;
    file.assert_ok();
    let file = file.text();
    assert_eq!(file.lines().skip(1).collect::<Vec<_>>(), ["Lotus,anh", "Orchid,Zebra"]);
    Ok(())
}

fn queued() -> Application {
    app_of(
        Panel::new(any_user::<User>)
            .database_notifications::<FixtureNotification>()
            .resource::<QueuedTalkResource>()
            .resource::<ProgrammeResource>(),
    )
}

#[laravel::test(app = queued)]
async fn a_queued_export_writes_the_texts_of_related_records_in_the_locale_of_the_list(
    app: Application,
) -> laravel::Result<()> {
    two_tracked_talks().await?;
    let local = storage::fake("local")?;
    let queue = queue::fake();
    app.post("/admin/talks/exports")
        .json(export_in_vietnamese())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.job(queue.queued_export_plan::<QueuedTalkResource, _>())
        .await
        .assert_succeeded();
    let (jobs, _) = queue.queued_export::<QueuedTalkResource, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    let part = files
        .iter()
        .find(|file| file.ends_with(".part"))
        .expect("the job's rows");
    assert_eq!(
        String::from_utf8_lossy(&local.get(part).await?),
        "[\"Lotus\",\"anh\"]\n[\"Orchid\",\"Zebra\"]\n"
    );
    Ok(())
}
