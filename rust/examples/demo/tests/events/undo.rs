//! The "Undo" of an action that changes a field whose form holds another value than its column: a meetup's keywords, tags
//! in the form and one text in the column. No action of The Forge writes such a field, so the resource is this test's.

use std::sync::atomic::{AtomicBool, Ordering};

use app::models::{Meetup, MeetupPolicy, Role, User};
use halogen::action::Actions;
use halogen::form::{Form, TagsInput, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Status};
use laravel::auth::Access;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;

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

impl Action<LeafletResource> for Shorten {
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

impl Action<LeafletResource> for Lengthen {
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

fn with_leaflets() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<LeafletResource>());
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
        .assert_notified(Status::Success, "Undone.");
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
