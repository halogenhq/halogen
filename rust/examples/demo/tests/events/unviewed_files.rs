//! The private files of a meetup that its reader lists but may not view. The Forge shows the calendar no such file, so
//! the resource and its policy are these tests'.

use app::models::{Meetup, Role, Speaker, User};
use halogen::action::Actions;
use halogen::entries::{ImageEntry, Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::{Access, policy};
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::staff;

struct PressPolicy;

/// The viewers list a meetup, edit it and run its actions, and never view it.
#[policy]
impl PressPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, _meetup: &Meetup) -> bool {
        user.role != Role::Viewer
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }
}

fn press_kit() -> Infolist<Meetup> {
    Infolist::new().components((
        TextEntry::new(Meetup::title),
        ImageEntry::new(Meetup::stream_url).alt("Poster").disk("public"),
        ImageEntry::new(Meetup::cancellation_reason)
            .alt("Contract")
            .disk("local"),
        ImageEntry::new(Meetup::slides).alt("Slide").disk("local"),
        TextEntry::new(Meetup::keywords).html().file_attachments_disk("local"),
        RepeatableEntry::new(Meetup::speakers).schema((
            TextEntry::new(Speaker::name),
            ImageEntry::new(Speaker::headshot).alt("Headshot").disk("local"),
        )),
    ))
}

#[halogen::resource(model = Meetup, policy = PressPolicy, without_tenant_scope, user = User, slug = "press-kits")]
impl halogen::ResourceHooks for PressKitResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),)).expand(press_kit())
    }

    fn infolist(_infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        press_kit()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Announce>()
    }
}

#[derive(Action)]
struct Announce;

impl Action<PressKitResource> for Announce {
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition.content(press_kit())
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Announced."))
    }
}

fn with_press_kits() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<PressKitResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_press_kits)]
async fn a_row_and_a_modal_show_private_files_to_whom_the_policy_lets_view_the_record(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let speaker = Speaker {
        name: "Lan Phan".into(),
        topic: "Shipping Rust".into(),
        minutes: 30,
        email: None,
        keynote: true,
        github: None,
        headshot: Some("press/lan.png".into()),
    };
    let meetup = create!(Meetup::factory() {
        title: "Rust Hanoi",
        stream_url: "press/poster.png",
        cancellation_reason: "press/contract.png",
        slides: vec!["press/slide.png".to_owned()],
        keywords: r#"<p>The stage:</p><img alt="Stage" data-id="press/stage.png">"#,
        speakers: vec![speaker],
    })
    .await?;
    let page = format!("/admin/forge/press-kits/{}", meetup.id);

    for (role, views) in [(Role::Editor, true), (Role::Viewer, false)] {
        let user = staff(role).await?;
        let read = async |path: &str| {
            app.get(format!("{page}/{path}"))
                .header("Accept", "application/json")
                .acting_as_past_challenge(&user)
                .await
        };
        let view = read("record-view").await;
        if views {
            view.assert_ok();
        } else {
            view.assert_forbidden();
        }
        let (row, modal) = (read("expansion").await, read("action-modal?action=announce").await);
        row.assert_ok();
        modal.assert_ok();
        let (row, modal): (Value, Value) = (row.json(), modal.json());

        for (place, values) in [("row", &row["values"]), ("modal", &modal["content"]["values"])] {
            let place = format!("{role:?}'s {place}: {values}");
            assert_eq!(values["title"], "Rust Hanoi", "{place}");
            let speaker = &values["speakers"][0]["values"];
            assert_eq!(speaker["name"], "Lan Phan", "{place}");
            let poster = values["stream_url"].as_str().expect("a public image");
            assert!(poster.ends_with("press/poster.png"), "{place}");
            let article = values["keywords"].as_str().expect("the text around a private image");
            assert!(article.contains("The stage:") && article.contains("Stage"), "{place}");
            assert_eq!(article.contains("src="), views, "{place}");
            for image in [&values["cancellation_reason"], &values["slides"], &speaker["headshot"]] {
                assert_eq!(image.is_null(), !views, "{place}");
            }
            // Each of the four has a URL of its own.
            let signed = values.to_string().matches("signature=").count();
            assert_eq!(signed, if views { 4 } else { 0 }, "{place}");
        }
    }
    Ok(())
}
