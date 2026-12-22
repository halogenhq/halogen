//! What a copy asks of the policy and leaves behind. The Forge's staff all read the meetups, so the resource is these
//! tests': the authors create a meetup and read none, and the topics show to the editors alone.

use app::admin::topics::topics;
use app::models::{Meetup, MeetupPolicy, Role, User};
use halogen::action::{Actions, ReplicateAction};
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Plugin, any_user};
use halogen_react::React;
use halogen_tags::TagsPlugin;
use halogen_tags::spatie_tags::{HasTags, Tags};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::meetup;
use crate::support::staff;

pub struct RerunPolicy;

impl RerunPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, _meetup: &Meetup) -> bool {
        user.role != Role::Author
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }

    pub fn replicate(_user: &User, meetup: &Meetup) -> bool {
        meetup.cancelled_at.is_none()
    }
}

#[halogen::resource(model = Meetup, policy = RerunPolicy, user = User, slug = "reruns")]
impl halogen::ResourceHooks for RerunResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            DateTimePicker::new(Meetup::starts_at).required(),
            topics().input("topics").visible_for(MeetupPolicy::create_topics),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ReplicateAction>()
    }
}

struct Reruns;

impl PanelId for Reruns {
    const ID: &'static str = "reruns";
}

fn with_reruns() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            let panel = Panel::new(any_user::<User>)
                .id::<Reruns>()
                .path("/reruns")
                .renderer::<React>()
                .resource::<RerunResource>();
            // The Forge's panel installs the plugin, and this one shows its field.
            providers.add(Plugin::register(&TagsPlugin::default(), panel, &()));
        })
        .create()
}

#[laravel::test(app = with_reruns)]
async fn a_copy_needs_the_policys_view_create_and_replicate(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let held = meetup("Rust Hanoi").await?;
    let called_off = create!(Meetup::factory() {
        title: "Go Hanoi",
        cancelled_at: Some(Timestamp::now()),
    })
    .await?;
    let reruns = || app.halogen::<User>().panel::<Reruns>();

    reruns()
        .index::<RerunResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_record_action_visible::<ReplicateAction>(held.id)
        .assert_record_action_hidden::<ReplicateAction>(called_off.id);
    // The author creates meetups and the policy's `replicate` allows this one, but they don't read it.
    reruns()
        .index::<RerunResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<ReplicateAction>(held.id);
    for (user, meetup) in [(&author, &held), (&editor, &called_off)] {
        reruns()
            .call_action::<RerunResource, ReplicateAction>(meetup.id, ())
            .acting_as(user)
            .await
            .assert_forbidden();
    }
    assert_eq!(Meetup::query().count().await?, 2);
    Ok(())
}

#[laravel::test(app = with_reruns)]
async fn a_copy_leaves_out_a_related_value_that_its_user_doesnt_see(app: Application) -> laravel::Result<()> {
    let rust = Tags::new("en")?
        .create(json!({ "en": "Rust", "vi": "Rust" }), Some("topic"))
        .await?;
    let source = meetup("Rust Hanoi").await?;
    source.taggable().attach(&[rust.id]).await?;
    for (role, copied) in [(Role::Moderator, 0), (Role::Editor, 1)] {
        let user = staff(role).await?;
        app.halogen::<User>()
            .panel::<Reruns>()
            .call_action::<RerunResource, ReplicateAction>(source.id, ())
            .acting_as(&user)
            .await;
        let copy = Meetup::query()
            .order_by(Meetup::id.desc())
            .first()
            .await?
            .expect("the copy");
        assert_ne!(copy.id, source.id);
        let topics = copy.taggable().tags_with_type(Some("topic")).get().await?;
        assert_eq!(topics.len(), copied, "{role:?}");
    }
    Ok(())
}
