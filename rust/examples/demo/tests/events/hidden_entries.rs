//! What a layout's `visible_for` hides of the entries in it, on each way that a form's record leaves the server: the
//! edit and View pages, the record behind a modal, a conflict, an action's modal, a schema page, the HTTP API and the
//! MCP server.

use app::models::{AgendaItem, Meetup, MeetupPolicy, PostPolicy, Role, Speaker, User};
use halogen::action::Actions;
use halogen::ai::{AiAccess, Tool};
use halogen::api::ApiAccess;
use halogen::entries::{CodeEntry, TextEntry};
use halogen::form::{Form, FormComponent, Group, IntoComponents, Repeater, Section, TextInput, TimePicker};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Input, Page, PanelPage};
use laravel::auth::Access;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

/// The admins alone see what a meetup costs, how long its slots take and how to reach its speakers.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "briefings")]
impl halogen::ResourceHooks for BriefingResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            Section::new("Costs").visible_for(PostPolicy::view_fee).schema((
                TextEntry::new(Meetup::price).url_with(|meetup: &Meetup| format!("https://example.com/{}", meetup.id)),
                Group::new().schema((
                    TextEntry::computed("margin", |_: &Meetup| "40%"),
                    CodeEntry::new(Meetup::cancellation_reason),
                )),
            )),
            TextInput::new(Meetup::stream_url).visible_for(PostPolicy::view_fee),
            TextEntry::new(Meetup::stream_url).url_with(|meetup: &Meetup| meetup.stream_url.clone()),
            Repeater::has_many(Meetup::agenda_items).schema(|slot: Form<AgendaItem>| {
                slot.components((
                    TextInput::new(AgendaItem::title).required(),
                    TimePicker::new(AgendaItem::starts_at).required(),
                    Section::new("Planning")
                        .visible_for(PostPolicy::view_fee)
                        .schema((TextEntry::new(AgendaItem::id), TextEntry::new(AgendaItem::minutes))),
                ))
            }),
            Repeater::new(Meetup::speakers).schema(|speaker: Form<Speaker>| {
                speaker.components((
                    TextInput::new(Speaker::name).required(),
                    TextInput::new(Speaker::topic).required(),
                    TextInput::new(Speaker::minutes).required(),
                    Section::new("Contact")
                        .visible_for(PostPolicy::view_fee)
                        .schema((TextEntry::new(Speaker::email),)),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Rename>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

#[derive(Input, Serialize, Deserialize)]
struct RenameInput {
    title: String,
    price: Option<i64>,
}

/// The title, with the price for the admins.
fn rename() -> impl IntoComponents<dyn FormComponent<RenameInput>> {
    (
        TextInput::new(RenameInput::title).required(),
        Section::new("Costs")
            .visible_for(PostPolicy::view_fee)
            .schema((TextEntry::new(RenameInput::price),)),
    )
}

/// Its modal shows the admins what the meetup costs.
#[derive(Action)]
struct Rename;

impl Action for Rename {
    type Model = Meetup;
    type User = User;
    type Input = RenameInput;

    fn definition(definition: ActionDefinition<Meetup, RenameInput>) -> ActionDefinition<Meetup, RenameInput> {
        definition.schema(rename()).fill_with(|meetup, _: &User| RenameInput {
            title: meetup.title.clone(),
            price: meetup.price,
        })
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_meetup: &mut Meetup, _user: &User, _input: RenameInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Renamed."))
    }
}

/// A page whose form shows the admins what the next meetup costs.
struct NextMeetup;

impl PanelPage for NextMeetup {
    type User = User;
    const SLUG: &'static str = "next-meetup";

    fn title() -> halogen::i18n::Label {
        "Next meetup".into()
    }
}

impl Page for NextMeetup {
    type Data = RenameInput;

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn mount(_user: &User) -> laravel::Result<Option<RenameInput>> {
        Ok(Some(RenameInput {
            title: "Rust Hanoi".to_owned(),
            price: Some(150_000),
        }))
    }

    fn components(form: Form<RenameInput>) -> Form<RenameInput> {
        form.components(rename())
    }
}

fn with_briefings() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<BriefingResource>().page::<NextMeetup>());
            providers.add(app::write::panel());
        })
        .create()
}

async fn briefing() -> laravel::Result<Meetup> {
    let mut meetup = meetup("Rust Hanoi").await?;
    let speaker = Speaker {
        name: "Lan Phan".to_owned(),
        topic: "Rust in production".to_owned(),
        minutes: 30,
        email: Some("lan.phan@example.net".to_owned()),
        keynote: true,
        github: None,
        headshot: None,
    };
    meetup
        .update()
        .price(Some(150_000))
        .stream_url(Some("https://stream.example.com/secret".to_owned()))
        .speakers(vec![speaker])
        .await?;
    create!(AgendaItem::factory() { meetup_id: meetup.id, title: "Doors open", minutes: 45 }).await?;
    Ok(meetup)
}

/// The values among the private ones that `record` holds.
fn private(record: &Value) -> Vec<&'static str> {
    [
        ("price", record.get("price")),
        ("margin", record.get("margin")),
        ("reason", record.get("cancellation_reason")),
        ("a slot's minutes", record["agenda_items"][0].get("minutes")),
        ("a speaker's email", record["speakers"][0].get("email")),
    ]
    .into_iter()
    .filter_map(|(name, value)| value.map(|_| name))
    .collect()
}

#[laravel::test(app = with_briefings)]
async fn a_layouts_ability_hides_its_entries_on_each_way_out_of_a_record(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let briefing = briefing().await?;
    let every = vec!["price", "margin", "reason", "a slot's minutes", "a speaker's email"];
    for (role, expected) in [(Role::Admin, every), (Role::Editor, vec![])] {
        let reader = staff(role).await?;
        let edit = app
            .halogen()
            .tenant(&forge)
            .edit::<BriefingResource>(briefing.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen();
        let view = app
            .halogen()
            .tenant(&forge)
            .show::<BriefingResource>(briefing.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen();
        let read = app
            .get(format!("/admin/forge/briefings/{}/record-view", briefing.id))
            .acting_as_past_challenge(&reader)
            .await;
        read.assert_ok();
        let (edit, view, read) = (
            serde_json::to_value(&edit.page().props)?,
            serde_json::to_value(&view.page().props)?,
            read.json(),
        );
        for (place, props) in [("edit page", &edit), ("View page", &view), ("record's modal", &read)] {
            let record = &props["record"];
            assert_eq!(record["title"], "Rust Hanoi", "{role:?}'s {place}");
            let slot = &record["agenda_items"][0];
            assert_eq!(slot["title"], "Doors open", "{role:?}'s {place}");
            assert!(slot["id"].is_number(), "a save finds the slot by its key: {slot}");
            assert_eq!(record["speakers"][0]["name"], "Lan Phan", "{role:?}'s {place}");
            assert_eq!(private(record), expected, "{role:?}'s {place}");
            assert_eq!(
                props["entryUrls"].get("price").is_some(),
                role == Role::Admin,
                "the price's link on {role:?}'s {place}"
            );
            assert_eq!(
                props["entryUrls"].get("stream_url").is_some(),
                role == Role::Admin,
                "the link of the field that {role:?} doesn't see, on the {place}"
            );
        }

        let api = app.halogen().tenant(&forge).api(&reader);
        let over_http = api.get::<BriefingResource>(briefing.id).await;
        over_http.assert_ok();
        assert_eq!(private(&over_http.json()), expected, "{role:?} over HTTP");
        let over_mcp = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(Tool::GetRecord, json!({ "resource": "briefings", "key": briefing.id }))
            .await;
        over_mcp.assert_ok();
        assert_eq!(
            private(&over_mcp.structured()["attributes"]),
            expected,
            "{role:?} over MCP"
        );

        let page = format!("/admin/forge/briefings/{}/edit", briefing.id);
        let values = json!({ "title": "Rust Hanoi at night" });
        let saved = app
            .halogen()
            .tenant(&forge)
            .versions([(briefing.id, "stale")])
            .update_raw::<BriefingResource>(briefing.id, values)
            .acting_as_past_challenge(&reader)
            .from(&page)
            .follow_redirects()
            .await
            .assert_halogen();
        let conflict = saved
            .flash("conflict.theirs.agenda_items.0.title", "Doors open")
            .missing_flash("conflict.theirs.cancellation_reason");
        match role {
            Role::Admin => conflict.flash("conflict.theirs.agenda_items.0.minutes", 45),
            _ => conflict.missing_flash("conflict.theirs.agenda_items.0.minutes"),
        };

        let modal = app
            .halogen()
            .tenant(&forge)
            .action_modal::<BriefingResource, Rename>(briefing.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_action_modal();
        let fill = json!(modal.fill);
        assert_eq!(fill["title"], "Rust Hanoi");
        assert_eq!(fill.get("price").is_some(), role == Role::Admin, "{role:?}'s modal");

        let page = app
            .get("/admin/forge/next-meetup")
            .acting_as_past_challenge(&reader)
            .await
            .assert_ok()
            .assert_halogen();
        assert_eq!(page.prop("record.title"), Some(&json!("Rust Hanoi")));
        assert_eq!(
            page.prop("record.price").is_some(),
            role == Role::Admin,
            "{role:?}'s schema page"
        );
    }
    Ok(())
}
