//! A schema page's saves in the panel's activity log, which an in-memory store keeps. Each reader of the Activity page
//! sees what the page itself would show them: no page that they can't open, no field that it hides, no password, and
//! nothing of another user's profile.

use std::sync::Mutex;

use halogen::action::{PageAction, PageActions};
use halogen::activity_log::{ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity};
use halogen::events::PageSaved;
use halogen::form::{Form, TextInput};
use halogen::store::ActivityLogStore;
use halogen::testing::prelude::*;
use halogen::testing::{assert_panel_boots, assert_write_event};
use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, any_user};
use laravel::auth::{Access, policy};
use laravel::event;
use laravel::inertia::ScrollMetadata;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER};

pub struct DeskPolicy;

#[policy]
impl DeskPolicy {
    pub fn view(_user: &User) -> bool {
        true
    }

    pub fn view_budget(user: &User) -> bool {
        user.is_editor
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct Desk {
    name: String,
    budget: i64,
    api_key: Option<String>,
}

fn desk(form: Form<Desk>) -> Form<Desk> {
    form.components((
        TextInput::new(Desk::name),
        TextInput::new(Desk::budget).visible_for(DeskPolicy::view_budget),
        TextInput::new(Desk::api_key).password(),
    ))
}

fn mounted() -> Desk {
    Desk {
        name: "The Forge".to_owned(),
        budget: 100,
        api_key: None,
    }
}

/// A page that everyone opens and whose form hides the budget from all but the editors.
#[halogen::page(policy = DeskPolicy::view, user = User)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<Desk>) -> Form<Desk> {
        desk(form)
    }

    async fn mount(_user: &User) -> laravel::Result<Option<Desk>> {
        Ok(Some(mounted()))
    }

    async fn submit(_user: &User, _desk: Desk) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

/// A page that only the editors open, which recounts its budget from its header.
#[halogen::page(policy = DeskPolicy::view_budget, user = User)]
impl halogen::Page for BudgetPage {
    fn components(form: Form<Desk>) -> Form<Desk> {
        desk(form)
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Recount>()
    }

    async fn submit(_user: &User, _desk: Desk) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[derive(Action)]
pub struct Recount;

impl PageAction<BudgetPage> for Recount {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Recount the budget")
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Recounted."))
    }
}

#[halogen::page(policy = DeskPolicy::view, user = User, without_activity_log)]
impl halogen::Page for SurveyPage {
    fn components(form: Form<Desk>) -> Form<Desk> {
        desk(form)
    }

    async fn submit(_user: &User, _desk: Desk) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[halogen::page(policy = DeskPolicy::view, user = User)]
impl halogen::Page for AccountPage {
    fn components(form: Form<Desk>) -> Form<Desk> {
        desk(form)
    }

    async fn mount(_user: &User) -> laravel::Result<Option<Desk>> {
        Ok(Some(mounted()))
    }

    async fn submit(_user: &User, _desk: Desk) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

/// The entries of every test of the file, each of which saves a page of its own.
static ENTRIES: Mutex<Vec<(String, NewActivity)>> = Mutex::new(Vec::new());

#[laravel::model::model(table = "activity_log")]
struct Log {
    id: i64,
}

impl ActivityLogStore<User> for Log {
    async fn record(activity: NewActivity) -> laravel::Result<()> {
        let mut entries = ENTRIES.lock().unwrap();
        let id = format!("{:026}", entries.len() + 1);
        entries.push((id, activity));
        Ok(())
    }

    async fn timeline(
        _record: ActivityRecord<'_>,
        _per_page: u64,
        cursor_name: &str,
    ) -> laravel::Result<ActivityTimelinePage<User>> {
        Ok(ActivityTimelinePage::new(
            Vec::new(),
            ScrollMetadata {
                page_name: cursor_name.to_owned(),
                previous_page: None,
                next_page: None,
                current_page: None,
            },
        ))
    }

    async fn list(query: &ActivityQuery) -> laravel::Result<Vec<StoredActivity<User>>> {
        let entries = ENTRIES.lock().unwrap();
        Ok(entries
            .iter()
            .rev()
            .filter(|(id, entry)| {
                entry
                    .resource
                    .as_ref()
                    .is_some_and(|resource| query.resources.contains(resource))
                    && query.before.as_ref().is_none_or(|before| id < before)
            })
            .map(|(id, entry)| {
                let mut stored = StoredActivity::new(id.as_str(), entry.event.as_str(), "2026-12-17T09:00:00Z");
                stored.actor = [EDITOR, WRITER].into_iter().find(|user| entry.user == user.id);
                stored.origin = entry.origin.clone();
                stored.resource = entry.resource.clone();
                stored.record_key = entry.record_key.clone();
                stored.record_title = entry.record_title.clone();
                stored.tenant = entry.tenant.clone();
                stored.changes = entry.changes.clone();
                stored.restored_from = entry.restored_from.clone();
                stored
            })
            .collect())
    }

    async fn find(_panel: &str, _ids: &[String]) -> laravel::Result<Vec<StoredActivity<User>>> {
        Ok(Vec::new())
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

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<SettingsPage>()
        .page::<BudgetPage>()
        .page::<SurveyPage>()
        .profile::<AccountPage>()
        .activity_log::<Log>()
        .activity_log_page(DeskPolicy::view)
        .activity_log_export(DeskPolicy::view_budget)
}

fn create() -> Application {
    support::create(panel())
}

/// The changes of the entry of `page` that `reader` sees on the Activity page, or `None` without the entry.
async fn changes(app: &Application, reader: &User, page: &str) -> Option<Vec<(String, Value, Value, bool)>> {
    let activity = app.get("/admin/activity").acting_as(reader).await.assert_halogen();
    let rows = activity
        .prop("records.data")
        .and_then(Value::as_array)
        .expect("the rows");
    let row = rows.iter().find(|row| row["resource"] == page)?;
    assert_eq!(row["label"], "Saved");
    let changes = row["entry"]["changes"].as_array().expect("the entry's changes");
    Some(
        changes
            .iter()
            .map(|change| {
                (
                    change["field"].as_str().unwrap_or_default().to_owned(),
                    change["old"].clone(),
                    change["new"].clone(),
                    change["masked"] == true,
                )
            })
            .collect(),
    )
}

async fn save(app: &Application, page: &str) {
    app.patch(format!("/admin/{page}"))
        .json(json!({ "name": "The Anvil", "budget": 250, "api_key": "sk-live-1" }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
}

#[laravel::test(app = create)]
async fn a_reader_of_the_log_sees_what_the_page_shows_them(app: Application) {
    save(&app, "settings").await;
    save(&app, "budget").await;

    let name = ("name".to_owned(), json!("The Forge"), json!("The Anvil"), false);
    let budget = ("budget".to_owned(), json!(100), json!(250), false);
    let key = ("api_key".to_owned(), Value::Null, Value::Null, true);
    assert_eq!(
        changes(&app, &EDITOR, "settings").await,
        Some(vec![name.clone(), budget, key.clone()])
    );
    assert_eq!(changes(&app, &WRITER, "settings").await, Some(vec![name, key]));
    // A page without a mount changes each field from nothing.
    assert_eq!(
        changes(&app, &EDITOR, "budget")
            .await
            .expect("the editors open the page")[1],
        ("budget".to_owned(), Value::Null, json!(250), false)
    );
    assert_eq!(changes(&app, &WRITER, "budget").await, None);
    assert!(!format!("{:?}", ENTRIES.lock().unwrap()).contains("sk-live-1"));
}

#[laravel::test(app = create)]
async fn a_run_of_a_pages_action_shows_to_whom_the_page_opens(app: Application) {
    app.post("/admin/budget/actions/recount")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    let runs = |reader: &User| {
        let app = &app;
        let reader = reader.clone();
        async move {
            let activity = app.get("/admin/activity").acting_as(&reader).await.assert_halogen();
            let rows = activity
                .prop("records.data")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            rows.into_iter()
                .filter(|row| row["entry"]["event"] == "recount")
                .map(|row| {
                    (
                        row["label"].clone(),
                        row["resource"].clone(),
                        row["entry"]["kind"].clone(),
                    )
                })
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(
        runs(&EDITOR).await,
        [(json!("Ran Recount the budget"), json!("budget"), json!("action"))]
    );
    assert!(runs(&WRITER).await.is_empty());
}

#[laravel::test(app = create)]
async fn a_users_profile_keeps_its_changes_from_the_others(app: Application) {
    save(&app, "account").await;
    assert_eq!(
        changes(&app, &EDITOR, "account").await.map(|changes| changes.len()),
        Some(3)
    );
    assert_eq!(changes(&app, &WRITER, "account").await, Some(Vec::new()));
}

#[laravel::test(app = create)]
async fn a_page_without_activity_log_dispatches_its_event_and_records_nothing(app: Application) {
    save(&app, "survey").await;
    assert_eq!(changes(&app, &EDITOR, "survey").await, None);

    let events = event::fake();
    save(&app, "survey").await;
    assert_write_event::<PageSaved>(&events, |saved| {
        saved.page == "survey"
            && saved.change("name").is_some_and(|change| change.new == "The Anvil")
            && saved.change("api_key").is_some_and(|change| change.new == "[redacted]")
    });
}

#[laravel::test(app = create)]
async fn the_log_exports_what_its_page_shows_to_those_whom_the_panel_lets(app: Application) {
    save(&app, "settings").await;
    let page = app.get("/admin/activity").acting_as(&EDITOR).await.assert_halogen();
    let columns = page.prop("resource.table.exporter.columns").and_then(Value::as_array);
    assert_eq!(columns.map(Vec::len), Some(9));

    let asked = json!({ "query": "filter[resource][]=settings&page=2", "columns": ["after", "resource", "field", "before"], "format": "csv" });
    let start = || {
        app.post("/admin/activity/exports")
            .header("X-Inertia", "true")
            .json(&asked)
    };
    let started = start().acting_as(&EDITOR).await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    let file = app.get(&link).acting_as(&EDITOR).await;
    let file = file
        .assert_ok()
        .assert_header("content-type", "text/csv; charset=utf-8")
        .text();
    let lines: Vec<&str> = file.split("\r\n").take(4).collect();
    assert_eq!(
        lines,
        [
            "\u{feff}Resource,Field,Before,After",
            "Settings,Name,The Forge,The Anvil",
            "Settings,Budget,100,250",
            "Settings,Api key,,changed",
        ]
    );
    let logged = ENTRIES.lock().unwrap().iter().any(|(_, entry)| {
        entry.event == "export_downloaded" && entry.resource.as_deref() == Some("activity") && entry.user == EDITOR.id
    });
    assert!(logged);

    app.get(format!("{link}0")).acting_as(&EDITOR).await.assert_forbidden();
    app.get(&link).acting_as(&WRITER).await.assert_forbidden();
    start().acting_as(&WRITER).await.assert_forbidden();
    let page = app.get("/admin/activity").acting_as(&WRITER).await.assert_halogen();
    assert_eq!(page.prop("resource.table.exporter"), None);
}

#[test]
#[should_panic(expected = "`activity_log_export` exports the Activity page")]
fn an_export_without_the_page_fails_the_boot() {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>().activity_log::<Log>();
    assert_panel_boots(&panel.activity_log_export(DeskPolicy::view));
}
