//! A `MorphToSelect` in a list's items, which The Forge places nowhere: an issue leads with one post or meetup, and its
//! stories are posts. A picks panel of this test's own lists leads in a builder's blocks over an issue's sections, and
//! in the issues of a title as has-many items.

use app::models::{Issue, Leadable, Meetup, Post, Publication, Role, User};
use halogen::form::{Builder, Form, MorphToSelect, MorphToSelectType, Repeater, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use laravel::db::Json;
use laravel::model::{HasMany, MorphType, create, model, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::support::{forge, staff};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct PickBlock {
    #[serde(default)]
    pub lead_type: Option<MorphType<Leadable>>,
    #[serde(default)]
    pub lead_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum RundownSection {
    Pick(PickBlock),
}

/// An issue whose sections are picks.
#[model(table = "issues")]
pub struct Rundown {
    pub id: i64,
    pub publication_id: i64,
    pub subject: String,
    pub sections: Json<Vec<RundownSection>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A title with its issues.
#[model(table = "publications")]
pub struct Lineup {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "publication_id")]
    pub issues: HasMany<Issue>,
}

macro_rules! edited_by_anyone {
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
                false
            }

            pub fn update(_user: &User, _record: &$model) -> bool {
                true
            }

            pub fn delete(_user: &User, _record: &$model) -> bool {
                false
            }
        }
    };
}

edited_by_anyone!(RundownPolicy, Rundown);
edited_by_anyone!(LineupPolicy, Lineup);
edited_by_anyone!(PickedIssuePolicy, Issue);
edited_by_anyone!(PickPostPolicy, Post);

/// The authors plan no meetups, so none of them picks one.
pub struct PickMeetupPolicy;

impl PickMeetupPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role != Role::Author
    }

    pub fn view(user: &User, _meetup: &Meetup) -> bool {
        user.role != Role::Author
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        false
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }
}

fn leads() -> (MorphToSelectType<Post>, MorphToSelectType<Meetup>) {
    (
        MorphToSelectType::new(Post::title),
        MorphToSelectType::new(Meetup::title)
            .query_with(|meetups, _: &User| meetups.filter(Meetup::cancelled_at.is_null())),
    )
}

#[halogen::resource(model = Rundown, policy = RundownPolicy, user = User, slug = "rundowns")]
impl halogen::ResourceHooks for RundownResource {
    fn form(form: Form<Rundown>) -> Form<Rundown> {
        form.components((Builder::new(Rundown::sections).block(RundownSection::pick, |pick| {
            pick.components((MorphToSelect::new(PickBlock::lead_type, PickBlock::lead_id, leads()),))
        }),))
    }

    fn table(table: Table<Rundown>) -> Table<Rundown> {
        table.columns((TextColumn::new(Rundown::subject),))
    }
}

#[halogen::resource(model = Lineup, policy = LineupPolicy, user = User, slug = "lineups")]
impl halogen::ResourceHooks for LineupResource {
    fn form(form: Form<Lineup>) -> Form<Lineup> {
        form.components((Repeater::has_many(Lineup::issues).schema(|issue: Form<Issue>| {
            issue.components((
                TextInput::new(Issue::number).required(),
                TextInput::new(Issue::subject).required(),
                MorphToSelect::new(Issue::lead_type, Issue::lead_id, leads()),
            ))
        }),))
    }

    fn table(table: Table<Lineup>) -> Table<Lineup> {
        table.columns((TextColumn::new(Lineup::name),))
    }
}

#[halogen::resource(model = Issue, policy = PickedIssuePolicy, user = User, slug = "issues", without_tenant_scope)]
impl halogen::ResourceHooks for PickedIssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((TextInput::new(Issue::subject).required(),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject),))
    }
}

#[halogen::resource(model = Post, policy = PickPostPolicy, user = User, slug = "posts", without_tenant_scope)]
impl halogen::ResourceHooks for PickPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

#[halogen::resource(model = Meetup, policy = PickMeetupPolicy, user = User, slug = "meetups")]
impl halogen::ResourceHooks for PickMeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

/// The picks' panel, beside the staff's and the contributors'.
pub struct Picks;

impl PanelId for Picks {
    const ID: &'static str = "picks";
}

fn with_picks() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Picks>()
                    .path("/picks")
                    .renderer::<React>()
                    .resource::<RundownResource>()
                    .resource::<LineupResource>()
                    .resource::<PickedIssueResource>()
                    .resource::<PickPostResource>()
                    .resource::<PickMeetupResource>(),
            );
        })
        .create()
}

fn pick(lead_type: MorphType<Leadable>, lead_id: i64) -> RundownSection {
    RundownSection::Pick(PickBlock {
        lead_type: Some(lead_type),
        lead_id: Some(lead_id),
    })
}

fn picked(lead_type: &str, lead_id: i64) -> Value {
    json!({ "type": "pick", "data": { "lead_type": lead_type, "lead_id": lead_id } })
}

fn option(lead_type: &str, lead_id: i64, label: &str) -> Value {
    json!({ "value": lead_id.to_string(), "label": label, "parent": lead_type })
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

#[laravel::test(app = with_picks)]
async fn each_block_picks_its_lead_among_the_records_of_its_own_type(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { title: "Ownership in practice" })
        .recycle(&forge)
        .await?;
    let starts_at: Timestamp = "2027-04-08T11:30:00Z".parse()?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi #12", starts_at: starts_at }).await?;
    let called_off = create!(Meetup::factory() {
        title: "Rust Hanoi #13",
        starts_at: starts_at,
        cancelled_at: Some(Timestamp::now()),
    })
    .await?;
    let issue = create!(Issue::factory() { subject: "Next week" })
        .recycle(&forge)
        .await?;
    let mut rundown = Rundown::find_or_fail(issue.id).await?;
    update!(rundown {
        sections: Json(vec![
            pick(MorphType::of::<Meetup>(), meetup.id),
            pick(MorphType::of::<Post>(), post.id)
        ])
    })
    .await?;
    let picks = || app.halogen::<User>().panel::<Picks>();
    let path = || FieldPath::block(Rundown::sections, RundownSection::pick, PickBlock::lead_id);

    // The edit page labels each block's lead with its type, since a post and a meetup may share a key.
    picks()
        .edit::<RundownResource>(issue.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals(
            "optionLabels",
            json!({ "sections.pick.lead_id": [
                option("meetup", meetup.id, "Rust Hanoi #12"),
                option("post", post.id, "Ownership in practice"),
            ] }),
        );

    // A block searches the records of the type that it holds, in that type's resource's scope and policy.
    let offered = picks()
        .query([("parent", "meetup")])
        .search("Rust Hanoi")
        .options::<RundownResource>(path())
        .acting_as(&editor)
        .await
        .assert_options();
    assert_eq!(
        offered.iter().map(|option| option.label.as_str()).collect::<Vec<_>>(),
        ["Rust Hanoi #12"]
    );
    let offered = picks()
        .query([("parent", "post")])
        .search("Ownership")
        .options::<RundownResource>(path())
        .acting_as(&author)
        .await
        .assert_options();
    assert_eq!(offered[0].value, post.id.to_string());
    picks()
        .query([("parent", "meetup")])
        .options::<RundownResource>(path())
        .acting_as(&author)
        .await
        .assert_forbidden();

    // A save checks each block's type and key as one choice.
    let save = |user: &User, sections: Value| {
        picks()
            .update_raw::<RundownResource>(issue.id, json!({ "sections": sections }))
            .acting_as(user)
            .header("accept", "application/json")
    };
    let refused = save(
        &editor,
        json!([picked("post", post.id), picked("meetup", called_off.id)]),
    )
    .await;
    assert_eq!(error_names(&refused), ["sections.1.data.lead_id"]);
    assert_eq!(
        refused.json()["errors"]["sections.1.data.lead_id"][0],
        "The selected lead is invalid."
    );
    let saigon = create!(Meetup::factory() { title: "Rust Saigon #3", starts_at: starts_at }).await?;
    let refused = save(&author, json!([picked("meetup", saigon.id)])).await;
    assert_eq!(error_names(&refused), ["sections.0.data.lead_id"]);
    let refused = save(&editor, json!([picked("video", meetup.id)])).await;
    assert_eq!(error_names(&refused), ["sections.0.data.lead_type"]);

    save(&editor, json!([picked("post", post.id), picked("meetup", meetup.id)]))
        .await
        .assert_redirect();
    assert_eq!(
        Rundown::find_or_fail(issue.id).await?.sections.0,
        [
            pick(MorphType::of::<Post>(), post.id),
            pick(MorphType::of::<Meetup>(), meetup.id)
        ]
    );

    // A block keeps the lead that the issue holds, which its type no longer offers.
    let meetup = Meetup::find_or_fail(meetup.id).await?;
    let mut meetup = meetup;
    update!(meetup {
        cancelled_at: Some(Timestamp::now())
    })
    .await?;
    save(&editor, json!([picked("meetup", meetup.id), picked("post", post.id)]))
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test(app = with_picks)]
async fn each_related_record_picks_its_lead_among_the_records_of_its_own_type(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let title = create!(Publication::factory() { name: "The Kiln", slug: "kiln" }).await?;
    let post = create!(Post::factory() { title: "Ownership in practice" })
        .recycle(&title)
        .await?;
    let starts_at: Timestamp = "2027-04-08T11:30:00Z".parse()?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi #12", starts_at: starts_at }).await?;
    let called_off = create!(Meetup::factory() {
        title: "Rust Hanoi #13",
        starts_at: starts_at,
        cancelled_at: Some(Timestamp::now()),
    })
    .await?;
    let first = create!(Issue::factory() {
        number: 1,
        subject: "Ownership",
        lead_type: Some(MorphType::of::<Post>()),
        lead_id: Some(post.id),
    })
    .recycle(&title)
    .await?;
    let second = create!(Issue::factory() { number: 2, subject: "Meetups" })
        .recycle(&title)
        .await?;
    let picks = || app.halogen::<User>().panel::<Picks>();

    picks()
        .edit::<LineupResource>(title.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals(
            "optionLabels",
            json!({ "issues.lead_id": [option("post", post.id, "Ownership in practice")] }),
        );
    let offered = app
        .get("/picks/lineups/fields/issues.lead_id/options?parent=meetup&search=Rust+Hanoi")
        .acting_as(&editor)
        .await
        .assert_options();
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].value, meetup.id.to_string());

    let issue = |issue: &Issue, lead_type: &str, lead_id: i64| {
        json!({
            "id": issue.id,
            "number": issue.number,
            "subject": issue.subject,
            "lead_type": lead_type,
            "lead_id": lead_id,
        })
    };
    let save = |issues: Value| {
        picks()
            .update_raw::<LineupResource>(title.id, json!({ "issues": issues }))
            .acting_as(&editor)
            .header("accept", "application/json")
    };
    let refused = save(json!([
        issue(&first, "post", post.id),
        issue(&second, "meetup", called_off.id),
    ]))
    .await;
    assert_eq!(error_names(&refused), ["issues.1.lead_id"]);

    save(json!([
        issue(&first, "post", post.id),
        issue(&second, "meetup", meetup.id),
    ]))
    .await
    .assert_redirect();
    let led = Issue::find_or_fail(second.id).await?;
    assert_eq!(
        (led.lead_type, led.lead_id),
        (Some(MorphType::of::<Meetup>()), Some(meetup.id))
    );
    Ok(())
}
