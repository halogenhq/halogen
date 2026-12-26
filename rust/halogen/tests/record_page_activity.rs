//! A record page's save is its record's update, one entry in the activity log. Its reader sees what the record's pages
//! show them: a field that one page hides from them stays out though another shows it, and a field that a page alone
//! has shows to whom may open that page on that record.

use std::collections::BTreeMap;
use std::sync::Mutex;

use halogen::activity_log::{ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity};
use halogen::form::{Form, TextInput};
use halogen::store::{ActivityLogStore, Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{ActionResult, Input, Panel, Row, SubNavigation, any_user};
use laravel::auth::{Access, policy};
use laravel::inertia::ScrollMetadata;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER};

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Clipping {
    #[row(key)]
    name: String,
    note: String,
}

/// The clippings, with the credit that each caption gives, which no clipping holds.
#[derive(Default)]
pub struct Clippings {
    rows: Mutex<Vec<Clipping>>,
    credits: Mutex<BTreeMap<String, String>>,
}

impl TableSource<User> for Clippings {
    type Row = Clipping;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Clipping>> {
        let rows = self.rows.lock().unwrap().clone();
        let total = rows.len() as u64;
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for Clippings {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Clipping>> {
        Ok(self.rows.lock().unwrap().iter().find(|row| row.name == key).cloned())
    }
}

pub struct ClippingPolicy;

impl ClippingPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _clipping: &Clipping) -> bool {
        true
    }

    pub fn view_activity(user: &User, clipping: &Clipping) -> bool {
        clipping.name != "saigon.png" || user.is_editor
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _clipping: &Clipping) -> bool {
        true
    }

    pub fn delete(_user: &User, _clipping: &Clipping) -> bool {
        false
    }
}

pub struct ReaderPolicy;

#[policy]
impl ReaderPolicy {
    pub fn review(user: &User) -> bool {
        user.is_editor
    }

    pub fn read_activity(_user: &User) -> bool {
        true
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct Caption {
    note: String,
    credit: String,
}

/// The caption opens to everyone on Hanoi's clipping, and to the editors alone on the others.
#[halogen::page(resource = ClippingResource, slug = "caption", title = "Caption")]
impl halogen::RecordPage for CaptionPage {
    fn components(form: Form<Caption>) -> Form<Caption> {
        form.components((TextInput::new(Caption::note), TextInput::new(Caption::credit)))
    }

    async fn authorize(user: &User, clipping: &Clipping) -> laravel::Result<Access> {
        Ok(Access::from(clipping.name == "hanoi.png" || user.is_editor))
    }

    async fn mount(_user: &User, clipping: &Clipping) -> laravel::Result<Caption> {
        let credits = laravel::resolve::<Clippings>().await?;
        let credit = credits.credits.lock().unwrap().get(&clipping.name).cloned();
        Ok(Caption {
            note: clipping.note.clone(),
            credit: credit.unwrap_or_default(),
        })
    }

    fn submit_label(_user: &User, clipping: &Clipping, _caption: &Caption) -> Option<String> {
        Some(format!("Caption {}", clipping.name))
    }

    async fn submit(_user: &User, clipping: &Clipping, caption: Caption) -> laravel::Result<ActionResult> {
        let store = laravel::resolve::<Clippings>().await?;
        for row in store.rows.lock().unwrap().iter_mut() {
            if row.name == clipping.name {
                row.note = caption.note.clone();
            }
        }
        store
            .credits
            .lock()
            .unwrap()
            .insert(clipping.name.clone(), caption.credit);
        Ok(ActionResult::none())
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct Review {
    note: String,
}

/// The review shows the note to the editors alone, which keeps it from the other readers wherever it shows.
#[halogen::page(resource = ClippingResource, slug = "review", title = "Review")]
impl halogen::RecordPage for ReviewPage {
    fn components(form: Form<Review>) -> Form<Review> {
        form.components((TextInput::new(Review::note).visible_for(ReaderPolicy::review),))
    }

    async fn mount(_user: &User, clipping: &Clipping) -> laravel::Result<Review> {
        Ok(Review {
            note: clipping.note.clone(),
        })
    }
}

#[halogen::resource(
    store = Clippings,
    policy = ClippingPolicy,
    user = User,
    slug = "clippings",
    record_title_attribute = Clipping::note,
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for ClippingResource {
    fn form(form: Form<Clipping>) -> Form<Clipping> {
        form.components((TextInput::new(Clipping::note),))
    }

    fn table(table: Table<Clipping>) -> Table<Clipping> {
        table.columns((TextColumn::new(Clipping::name),))
    }

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().page::<CaptionPage>().page::<ReviewPage>()
    }
}

/// The entries of every test of the file, which each writes of clippings of its own names.
static ENTRIES: Mutex<Vec<(String, NewActivity)>> = Mutex::new(Vec::new());

#[laravel::model::model(table = "activity_log")]
struct Log {
    id: i64,
}

impl Log {
    fn stored(id: &str, entry: &NewActivity) -> StoredActivity<User> {
        StoredActivity {
            id: id.to_owned(),
            actor: [EDITOR, WRITER].into_iter().find(|user| entry.user == user.id),
            origin: entry.origin.clone(),
            resource: entry.resource.clone(),
            record_key: entry.record_key.clone(),
            record_title: entry.record_title.clone(),
            event: entry.event.clone(),
            batch: None,
            batch_size: None,
            tenant: entry.tenant.clone(),
            changes: entry.changes.clone(),
            restored_from: entry.restored_from.clone(),
            created_at: "2026-12-17T09:00:00Z".to_owned(),
        }
    }

    fn newest(keeps: impl Fn(&NewActivity) -> bool) -> Vec<StoredActivity<User>> {
        let entries = ENTRIES.lock().unwrap();
        entries
            .iter()
            .rev()
            .filter(|(_, entry)| keeps(entry))
            .map(|(id, entry)| Self::stored(id, entry))
            .collect()
    }
}

impl ActivityLogStore<User> for Log {
    async fn record(activity: NewActivity) -> laravel::Result<()> {
        let mut entries = ENTRIES.lock().unwrap();
        let id = format!("{:026}", entries.len() + 1);
        entries.push((id, activity));
        Ok(())
    }

    async fn timeline(
        record: ActivityRecord<'_>,
        _per_page: u64,
        cursor_name: &str,
    ) -> laravel::Result<ActivityTimelinePage<User>> {
        Ok(ActivityTimelinePage {
            entries: Self::newest(|entry| {
                entry.resource.as_deref() == Some(record.resource) && entry.record_key.as_deref() == Some(record.key)
            }),
            scroll: ScrollMetadata {
                page_name: cursor_name.to_owned(),
                previous_page: None,
                next_page: None,
                current_page: None,
            },
        })
    }

    async fn list(query: &ActivityQuery) -> laravel::Result<Vec<StoredActivity<User>>> {
        let mut entries = Self::newest(|entry| {
            entry
                .resource
                .as_ref()
                .is_some_and(|resource| query.resources.contains(resource))
                && query.search.as_ref().is_none_or(|search| {
                    entry.record_key.as_ref() == Some(search)
                        || entry.record_title.as_ref().is_some_and(|title| title.contains(search))
                })
        });
        if let Some(before) = &query.before {
            entries.retain(|entry| entry.id < *before);
        }
        Ok(entries)
    }

    async fn find(_panel: &str, ids: &[String]) -> laravel::Result<Vec<StoredActivity<User>>> {
        Ok(Self::newest(|_| true)
            .into_iter()
            .filter(|entry| ids.contains(&entry.id))
            .collect())
    }

    async fn actors(_panel: &str) -> laravel::Result<Vec<User>> {
        Ok(Vec::new())
    }

    async fn has_table() -> laravel::Result<bool> {
        Ok(true)
    }

    async fn prune(_panel: &str, _before: &str) -> laravel::Result<u64> {
        Ok(0)
    }
}

fn create() -> Application {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ClippingResource>()
        .activity_log::<Log>()
        .activity_log_page(ReaderPolicy::read_activity);
    support::configure(panel)
        .with_services(|app| {
            app.instance(Clippings::default());
        })
        .create()
}

/// The fields that `reader` sees of the saves of the clipping `name`, on its timeline and on the Activity page.
async fn seen(app: &Application, reader: &User, name: &str) -> (Vec<String>, Vec<String>) {
    let fields = |entries: Vec<Value>| -> Vec<String> {
        entries
            .iter()
            .flat_map(|entry| entry["changes"].as_array().cloned().unwrap_or_default())
            .map(|change| change["field"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    let view = app
        .halogen()
        .show::<ClippingResource>(name)
        .acting_as(reader)
        .await
        .assert_halogen();
    let timeline = view.reload_only(&["activity"]).await;
    let entries = timeline
        .prop("activity.data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let activity = app.get("/admin/activity").acting_as(reader).await.assert_halogen();
    let rows = activity
        .prop("records.data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let listed = rows
        .into_iter()
        .filter(|row| row["record_key"] == name)
        .map(|row| row["entry"].clone())
        .collect();
    (fields(entries), fields(listed))
}

#[laravel::test(app = create)]
async fn a_record_pages_save_is_its_records_update_which_each_reader_sees_as_its_pages_show_it(app: Application) {
    let store = app.resolve::<Clippings>().await;
    *store.rows.lock().unwrap() = ["hanoi.png", "hue.png"]
        .map(|name| Clipping {
            name: name.to_owned(),
            note: "As it came".to_owned(),
        })
        .to_vec();
    app.get("/admin/clippings/hanoi.png/caption")
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .equals("page.submitLabel", "Caption hanoi.png");
    for name in ["hanoi.png", "hue.png"] {
        app.patch(format!("/admin/clippings/{name}/caption"))
            .json(json!({ "note": format!("{name} at dusk"), "credit": "Lan" }))
            .acting_as(&EDITOR)
            .await
            .assert_redirect();
    }
    for name in ["hanoi.png", "hue.png"] {
        let entries = ENTRIES.lock().unwrap();
        let saves: Vec<_> = entries
            .iter()
            .filter(|(_, entry)| entry.record_key.as_deref() == Some(name))
            .collect();
        let [(_, save)] = saves[..] else {
            panic!("{name} has {} entries", saves.len());
        };
        let fields: Vec<_> = save.changes.iter().map(|change| change.field.as_str()).collect();
        assert_eq!((save.event.as_str(), fields), ("updated", vec!["note", "credit"]));
    }

    let both = || {
        (
            vec!["note".to_owned(), "credit".to_owned()],
            vec!["note".to_owned(), "credit".to_owned()],
        )
    };
    let credit = || (vec!["credit".to_owned()], vec!["credit".to_owned()]);
    assert_eq!(seen(&app, &EDITOR, "hanoi.png").await, both());
    assert_eq!(seen(&app, &WRITER, "hanoi.png").await, credit());
    assert_eq!(seen(&app, &WRITER, "hue.png").await, (Vec::new(), Vec::new()));
}

#[laravel::test(app = create)]
async fn the_activity_page_leaves_out_a_record_whose_history_the_policy_withholds(app: Application) {
    let store = app.resolve::<Clippings>().await;
    *store.rows.lock().unwrap() = ["dalat.png", "saigon.png"]
        .map(|name| Clipping {
            name: name.to_owned(),
            note: "As it came".to_owned(),
        })
        .to_vec();
    for name in ["dalat.png", "saigon.png"] {
        app.patch(format!("/admin/clippings/{name}/caption"))
            .json(json!({ "note": "At dusk", "credit": "Lan" }))
            .acting_as(&EDITOR)
            .await
            .assert_redirect();
    }

    for (reader, expected) in [(&EDITOR, vec!["saigon.png", "dalat.png"]), (&WRITER, vec!["dalat.png"])] {
        app.halogen()
            .show::<ClippingResource>("saigon.png")
            .acting_as(reader)
            .await
            .assert_ok();
        let page = app.get("/admin/activity").acting_as(reader).await.assert_halogen();
        let listed: Vec<&str> = page
            .prop("records.data")
            .and_then(Value::as_array)
            .expect("the rows")
            .iter()
            .filter_map(|row| row["record_key"].as_str())
            .filter(|key| ["dalat.png", "saigon.png"].contains(key))
            .collect();
        assert_eq!(listed, expected, "{}'s page", reader.name);
    }
}

#[laravel::test(app = create)]
async fn an_entry_names_its_record_to_whoever_sees_the_title_alone(app: Application) {
    let store = app.resolve::<Clippings>().await;
    store.rows.lock().unwrap().push(Clipping {
        name: "danang.png".to_owned(),
        note: "The bridge".to_owned(),
    });
    app.patch("/admin/clippings/danang.png/caption")
        .json(json!({ "note": "The dragon at dusk", "credit": "Lan" }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();

    for (reader, search, expected) in [
        (&EDITOR, "danang.png", vec!["The dragon at dusk"]),
        (&EDITOR, "dragon", vec!["The dragon at dusk"]),
        (&WRITER, "danang.png", vec!["danang.png"]),
        (&WRITER, "dragon", vec![]),
    ] {
        let page = app
            .get(format!("/admin/activity?search={search}"))
            .acting_as(reader)
            .await
            .assert_halogen();
        let named: Vec<&str> = page
            .prop("records.data")
            .and_then(Value::as_array)
            .expect("the rows")
            .iter()
            .filter_map(|row| row["record"].as_str())
            .collect();
        assert_eq!(named, expected, "{} searches {search}", reader.name);
    }
}
