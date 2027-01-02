//! The relations whose field always holds a record, `BelongsTo<Talk>` and `HasOne<Recording>`, where the user doesn't
//! reach that record. The Forge's models declare such a relation only where its readers reach all of its records.

use std::borrow::Cow;

use halogen::ai::{AiAccess, Mcp, Tool};
use halogen::api::{Api, ApiAccess};
use halogen::entries::{Infolist, TextEntry};
use halogen::export::ExportAction;
use halogen::form::{Form, Section, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::testing::EntryName;
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::db::Builder;
use laravel::http::Method;
use laravel::model::{BelongsTo, HasOne, create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;
use serde_json::{Value, json};

pub mod support;
use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/required_relations");

#[model]
pub struct Talk {
    pub id: i64,
    pub title: String,
    pub is_announced: bool,
    #[has_one]
    pub recording: HasOne<Recording>,
}

#[model]
pub struct Recording {
    pub id: i64,
    pub talk_id: i64,
    pub format: String,
    pub deleted_at: Option<Timestamp>,
    #[belongs_to]
    pub talk: BelongsTo<Talk>,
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
            pub fn restore(_user: &User, _record: &$model) -> bool {
                true
            }
            pub fn force_delete(_user: &User, _record: &$model) -> bool {
                true
            }
        }
    };
}

open_policy!(TalkPolicy, Talk);
open_policy!(RecordingPolicy, Recording);

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User)]
impl halogen::ResourceHooks for TalkResource {
    fn query(query: Builder<Talk>, _user: Option<&User>, _: &()) -> Builder<Talk> {
        query.filter(Talk::is_announced.eq(true))
    }

    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table
            .columns((
                TextColumn::new(Talk::title).sortable(),
                TextColumn::relationship(Talk::recording, Recording::format),
            ))
            .default_sort(Talk::title, SortDirection::Asc)
    }

    fn infolist(infolist: Infolist<Talk>) -> Infolist<Talk> {
        infolist.components((TextEntry::relationship(Talk::recording, Recording::format),))
    }

    fn export(action: ExportAction<Talk>) -> ExportAction<Talk> {
        action
    }
}

#[halogen::resource(model = Recording, policy = RecordingPolicy, user = User, soft_deletes = Recording::deleted_at)]
impl halogen::ResourceHooks for RecordingResource {
    fn form(form: Form<Recording>) -> Form<Recording> {
        form.components((TextInput::new(Recording::format).required(),))
    }

    fn table(table: Table<Recording>) -> Table<Recording> {
        table.columns((TextColumn::new(Recording::format),))
    }

    fn infolist(infolist: Infolist<Recording>) -> Infolist<Recording> {
        infolist.components((
            TextEntry::new(Recording::format).visible_with(|recording: &Recording| !recording.format.is_empty()),
            TextEntry::relationship(Recording::talk, Talk::title).peek(),
            Section::new("Talk")
                .lazy()
                .schema((TextEntry::relationship(Recording::talk, Talk::id),)),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().representation::<Tape>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

/// The recordings with their talk, which the resource's own query loads.
#[halogen::resource(model = Recording, policy = RecordingPolicy, user = User, slug = "eager-recordings")]
impl halogen::ResourceHooks for EagerRecordingResource {
    fn query(query: Builder<Recording>, _user: Option<&User>, _: &()) -> Builder<Recording> {
        query.with(Recording::talk)
    }

    fn form(form: Form<Recording>) -> Form<Recording> {
        form.components((TextInput::new(Recording::format).required(),))
    }

    fn table(table: Table<Recording>) -> Table<Recording> {
        table.columns((TextColumn::new(Recording::format),))
    }

    fn infolist(infolist: Infolist<Recording>) -> Infolist<Recording> {
        infolist.components((TextEntry::relationship(Recording::talk, Talk::title),))
    }
}

#[derive(Serialize)]
struct Tape {
    id: i64,
    format: String,
}

impl From<&Recording> for Tape {
    fn from(recording: &Recording) -> Self {
        Self {
            id: recording.id,
            format: recording.format.clone(),
        }
    }
}

impl JsonSchema for Tape {
    fn schema_name() -> Cow<'static, str> {
        "Tape".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "object" })
    }
}

fn archive() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<TalkResource>()
            .resource::<RecordingResource>()
            .resource::<EagerRecordingResource>()
            .access_tokens::<AccessTokens>()
            .api(Api::new())
            .mcp(Mcp::new()),
    )
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

async fn recorded(title: &str, is_announced: bool, deleted_at: Option<Timestamp>) -> laravel::Result<Recording> {
    let talk = create!(Talk { title, is_announced }).await?;
    create!(Recording {
        talk_id: talk.id,
        format: title.to_lowercase(),
        deleted_at
    })
    .await
}

#[laravel::test(app = archive)]
async fn a_view_page_leaves_blank_a_record_out_of_reach(app: Application) -> laravel::Result<()> {
    let hidden = recorded("Unannounced", false, None).await?;
    let shown = recorded("Borrowing", true, None).await?;
    let panel = app.halogen::<User>();
    let title = || EntryName::relationship(Recording::talk, Talk::title);

    let view = panel.show::<RecordingResource>(hidden.id).acting_as(&EDITOR).await;
    let sent = view.text();
    let view = view.assert_halogen();
    for told in ["Unannounced", "talk_exists", &format!("talks\\/{}", hidden.talk_id)] {
        assert!(!sent.contains(told), "{told} in {sent}");
    }
    view.reload_only(&["lazyEntries.talk"])
        .await
        .equals("lazyEntries.talk.values.talk__id", json!(null));
    view.resource::<RecordingResource>()
        .assert_infolist_entry_state(title(), json!(null));

    let view = panel.show::<RecordingResource>(shown.id).acting_as(&EDITOR).await;
    let sent = view.text();
    assert!(sent.contains(&format!("talks\\/{}", shown.talk_id)), "{sent}");
    let view = view.assert_halogen();
    view.reload_only(&["lazyEntries.talk"])
        .await
        .equals("lazyEntries.talk.values.talk__id", shown.talk_id);
    view.resource::<RecordingResource>()
        .assert_infolist_entry_state(title(), "Borrowing");
    Ok(())
}

#[laravel::test(app = archive)]
async fn a_view_page_leaves_blank_what_the_resources_query_loaded(app: Application) -> laravel::Result<()> {
    let hidden = recorded("Unannounced", false, None).await?;
    app.halogen::<User>()
        .show::<EagerRecordingResource>(hidden.id)
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .resource::<EagerRecordingResource>()
        .assert_infolist_entry_state(EntryName::relationship(Recording::talk, Talk::title), json!(null));
    Ok(())
}

#[laravel::test(app = archive)]
async fn a_program_reads_a_record_whose_related_one_is_out_of_reach(app: Application) -> laravel::Result<()> {
    let shown = recorded("Borrowing", true, None).await?;
    let hidden = recorded("Unannounced", false, None).await?;
    let panel = app.halogen::<User>();

    let drawn = panel
        .mcp(&EDITOR)
        .tool(Tool::GetRecord, json!({ "resource": "recordings", "key": hidden.id }))
        .await;
    drawn.assert_ok();
    let record = &drawn.structured()["attributes"];
    assert_eq!(record["format"], "unannounced", "{record}");
    assert!(record["talk__title"].is_null(), "{record}");
    assert!(!record.to_string().contains("talk_exists"), "{record}");

    // A rule of the View page's hides the format, so the API reads what the page shows of each record.
    let api = panel.api(&EDITOR);
    let read = api.get::<RecordingResource>(hidden.id).await;
    read.assert_ok();
    assert_eq!(read.json()["format"], "unannounced");
    let listed: Value = api.request(Method::GET, "/recordings").await.json();
    let mut formats: Vec<(i64, &str)> = listed["data"]
        .as_array()
        .expect("the page's recordings")
        .iter()
        .map(|tape| {
            (
                tape["id"].as_i64().unwrap_or_default(),
                tape["format"].as_str().unwrap_or("left out"),
            )
        })
        .collect();
    formats.sort_unstable();
    assert_eq!(formats, [(shown.id, "borrowing"), (hidden.id, "unannounced")]);
    Ok(())
}

#[laravel::test(app = archive)]
async fn a_has_one_relation_leaves_blank_a_record_in_the_trash(app: Application) -> laravel::Result<()> {
    recorded("Borrowing", true, None).await?;
    let gone = recorded("Channels", true, Some(Timestamp::UNIX_EPOCH)).await?;
    recorded("Drop", true, None).await?;
    let panel = app.halogen::<User>();

    let list = panel.index::<TalkResource>().acting_as(&EDITOR).await;
    assert!(!list.text().contains("recording_exists"));
    let list = list.assert_halogen();
    let rows: Vec<(&Value, &Value)> = list
        .prop("records.data")
        .and_then(Value::as_array)
        .expect("the list's talks")
        .iter()
        .map(|talk| (&talk["title"], &talk["recording__format"]))
        .collect();
    assert_eq!(
        rows,
        [
            (&json!("Borrowing"), &json!("borrowing")),
            (&json!("Channels"), &Value::Null),
            (&json!("Drop"), &json!("drop")),
        ]
    );

    let export = panel
        .export::<TalkResource>()
        .acting_as(&EDITOR)
        .follow_redirects()
        .await;
    export.assert_ok();
    let file = export.text();
    let lines: Vec<&str> = file.trim_start_matches('\u{feff}').lines().skip(1).collect();
    assert_eq!(lines, ["Borrowing,borrowing", "Channels,", "Drop,drop"]);

    panel
        .show::<TalkResource>(gone.talk_id)
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .resource::<TalkResource>()
        .assert_infolist_entry_state(EntryName::relationship(Talk::recording, Recording::format), json!(null));
    Ok(())
}
