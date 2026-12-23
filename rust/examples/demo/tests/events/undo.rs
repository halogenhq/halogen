//! The "Undo" of an action that changes a field whose form holds another value than its column: a meetup's keywords, tags
//! in the form and one text in the column. No action of The Forge writes such a field, so the resource is this test's.

use std::sync::atomic::{AtomicBool, Ordering};

use app::models::{Meetup, MeetupPolicy, Role, User, Venue, VenuePolicy};
use halogen::action::Actions;
use halogen::ai::AiAccess;
use halogen::form::{DateTimePicker, Form, TagsInput, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::schema::{ConversationPart, MessageStatus, ToolOutput};
use halogen::table::{Table, TextColumn};
use halogen::testing::Reply;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, ModelResource, Status};
use laravel::auth::Access;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::meetup;
use crate::support::{forge, staff};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "leaflets")]
impl halogen::ResourceHooks for LeafletResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            TagsInput::separated(Meetup::keywords, ","),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Retag>().add::<Shorten>().add::<Lengthen>()
    }

    async fn after_save(meetup: &Meetup, _input: &(), _user: &User) -> laravel::Result<()> {
        if meetup.title == "Rust Saigon" && !HAS_FAILED.swap(true, Ordering::Relaxed) {
            return Err(laravel::Error::msg("the calendar's service is down"));
        }
        Ok(())
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().action::<Shorten>()
    }
}

#[halogen::relation_manager(relationship = Venue::meetups, record_title_attribute = Meetup::title, user = User)]
impl halogen::RelationManagerHooks for LeafletsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            DateTimePicker::new(Meetup::starts_at).required(),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Shorten>().add::<Lengthen>().add::<Unbook>()
    }
}

#[halogen::resource(model = Venue, policy = VenuePolicy, without_tenant_scope, user = User, slug = "halls")]
impl halogen::ResourceHooks for HallResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<LeafletsRelationManager>()
    }
}

// Whether the calendar of the meetup titled "Rust Saigon" failed a save already.
static HAS_FAILED: AtomicBool = AtomicBool::new(false);

#[derive(Action)]
struct Retag;

impl Action<LeafletResource> for Retag {
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition.undoable()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        meetup.update().keywords(Some("go".to_owned())).await?;
        Ok(ActionResult::success("Retagged."))
    }
}

#[derive(Action)]
struct Shorten;

impl<R: ModelResource<Model = Meetup, User = User>> Action<R> for Shorten {
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition.undoable()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        meetup.update().keywords(Some("go".to_owned())).await?;
        Ok(ActionResult::success("Shortened.").undo::<Lengthen>())
    }
}

#[derive(Action)]
struct Lengthen;

impl<R: ModelResource<Model = Meetup, User = User>> Action<R> for Lengthen {
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Lengthened."))
    }
}

#[derive(Action)]
struct Unbook;

impl<R: ModelResource<Model = Meetup, User = User>> Action<R> for Unbook {
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        meetup.update().venue_id(None::<i64>).await?;
        Ok(ActionResult::success("Unbooked.").undo::<Lengthen>())
    }
}

fn with_leaflets() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<LeafletResource>()
                    .resource::<HallResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_leaflets)]
async fn an_undo_puts_back_the_tags_that_one_column_holds(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut meetup = meetup("Rust Hanoi").await?;
    meetup.update().keywords(Some("rust,hanoi".to_owned())).await?;

    let undo = app
        .halogen()
        .tenant(&forge)
        .call_action::<LeafletResource, Retag>(meetup.id, ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/leaflets")
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    assert_eq!(Meetup::find_or_fail(meetup.id).await?.keywords.as_deref(), Some("go"));

    app.halogen::<User>()
        .undo(&undo)
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/leaflets")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Change undone");
    let keywords = Meetup::find_or_fail(meetup.id).await?.keywords;
    assert_eq!(keywords.as_deref(), Some("rust,hanoi"));
    Ok(())
}

#[laravel::test(app = with_leaflets)]
async fn an_undo_that_an_error_rolled_back_can_be_tried_again(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut meetup = meetup("Rust Saigon").await?;
    meetup.update().keywords(Some("rust,saigon".to_owned())).await?;
    let undo = app
        .halogen()
        .tenant(&forge)
        .call_action::<LeafletResource, Retag>(meetup.id, ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/leaflets")
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    let keywords = async || Ok::<_, laravel::Error>(Meetup::find_or_fail(meetup.id).await?.keywords);
    let request = async || {
        app.halogen::<User>()
            .undo(&undo)
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/leaflets")
            .header("x-inertia", "true")
            .await
    };

    request().await.assert_status(500).assert_header("halogen-undo", "kept");
    assert_eq!(keywords().await?.as_deref(), Some("go"));
    request().await.assert_redirect();
    assert_eq!(keywords().await?.as_deref(), Some("rust,saigon"));
    request().await.assert_not_found();
    Ok(())
}

#[laravel::test(app = with_leaflets)]
async fn a_runs_own_undo_takes_the_place_of_the_automatic_one(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = meetup("Rust Hanoi").await?;

    let undo = app
        .halogen()
        .tenant(&forge)
        .call_action::<LeafletResource, Shorten>(meetup.id, ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/leaflets")
        .follow_redirects()
        .await
        .assert_halogen()
        .toast_action_url("lengthen");
    assert!(
        undo.ends_with(&format!("/leaflets/{}/actions/lengthen", meetup.id)),
        "{undo}"
    );
    Ok(())
}

#[laravel::test(app = with_leaflets)]
async fn a_relation_managers_run_offers_its_own_undo_on_the_owners_record(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let venue = Venue::factory().create().await?;
    let mut meetup = meetup("Rust Hanoi").await?;
    meetup.update().venue_id(Some(venue.id)).await?;
    let leaflets = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<HallResource, LeafletsRelationManager>(venue.id);
    let from = leaflets.page_url();

    let undo = leaflets
        .call_action::<Shorten>(meetup.id, ())
        .acting_as_past_challenge(&moderator)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .toast_action_url("lengthen");
    let path = format!("/halls/{}/relations/meetups/{}/actions/lengthen", venue.id, meetup.id);
    assert!(undo.ends_with(&path), "{undo}");

    app.post(&undo)
        .json(json!({}))
        .acting_as_past_challenge(&moderator)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Lengthened.");

    // A run that takes the meetup from the venue has no row left to undo it on.
    leaflets
        .call_action::<Unbook>(meetup.id, ())
        .acting_as_past_challenge(&moderator)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Unbooked.");
    Ok(())
}

#[laravel::test(app = with_leaflets)]
async fn the_assistants_run_offers_its_own_undo_too(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = meetup("Rust Hanoi").await?;
    let _provider = app.fake_assistant().script([
        Reply::call(
            "run-action",
            json!({ "resource": "leaflets", "action": "shorten", "keys": [meetup.id] }),
        ),
        Reply::text("Shortened."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    let asked = assistant.send("Shorten the leaflet").await;
    asked.assert_status(MessageStatus::AwaitingApproval);
    let answered = assistant.approve(&asked).await;
    answered.assert_status(MessageStatus::Completed);
    let toast = answered.parts().iter().find_map(|part| match part {
        ConversationPart::Tool(tool) => match &tool.output {
            Some(ToolOutput::Summary(summary)) => summary.notification.clone(),
            _ => None,
        },
        _ => None,
    });
    let actions = toast.expect("the run's toast").actions;
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0].name, "lengthen");

    // The run of that action undoes the call, for its own record alone.
    let undo = actions[0].run_url.clone().expect("the undo's URL");
    let other = crate::meetup("Rust Saigon").await?;
    let undone = async |url: String| {
        app.post(&url)
            .json(json!({}))
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/leaflets")
            .await
            .assert_redirect();
        let shown = assistant.show().await.json();
        let parts = shown["messages"][1]["parts"].as_array().cloned().unwrap_or_default();
        let run = parts.into_iter().find(|part| part["toolName"] == "run-action");
        run.expect("the run")["output"]["undone"].clone()
    };
    let elsewhere = undo.replace(
        &format!("/leaflets/{}/", meetup.id),
        &format!("/leaflets/{}/", other.id),
    );
    assert_ne!(elsewhere, undo);
    assert_eq!(undone(elsewhere).await, json!(null));
    assert_eq!(undone(undo).await, json!({ "restored": 1, "kept": 0, "refused": 0 }));
    Ok(())
}
