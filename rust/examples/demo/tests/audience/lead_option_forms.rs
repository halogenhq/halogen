//! The option forms of a polymorphic relation's type, which The Forge places nowhere: the issue's lead picks a post
//! from the posts' table, and a meetup is planned on its own pages before an issue announces it. A leads panel of this
//! test's own lets an issue's lead, each block of an issue's sections and the modals of the issues' actions create a
//! meetup and edit the one they chose, through the meetups' resource.

use app::models::{Issue, Meetup, Post, User};
use halogen::action::{ActionResult, Actions, BulkActions, ResourceAction};
use halogen::form::{Builder, DateTimePicker, Form, MorphToSelect, MorphToSelectType, Select, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, BulkAction, Input, Panel, PanelId, any_user};
use halogen_react::React;
use laravel::auth::Access;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::lead_picks::{Lineup, LineupPolicy, PickBlock, Rundown, RundownPolicy, RundownSection};
use crate::support::forge;

/// Whoever signs in sets an issue's lead.
pub struct LeadPolicy;

impl LeadPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _issue: &Issue) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _issue: &Issue) -> bool {
        true
    }

    pub fn delete(_user: &User, _issue: &Issue) -> bool {
        false
    }
}

/// Whoever signs in plans meetups.
pub struct PlannedMeetupPolicy;

impl PlannedMeetupPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _meetup: &Meetup) -> bool {
        true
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
}

/// The posts, which anyone who signs in may list, so that an issue leads with one.
pub struct LeadPostPolicy;

impl LeadPostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _post: &Post) -> bool {
        false
    }

    pub fn delete(_user: &User, _post: &Post) -> bool {
        false
    }
}

fn leads() -> (MorphToSelectType<Post>, MorphToSelectType<Meetup>) {
    (
        MorphToSelectType::new(Post::title),
        MorphToSelectType::new(Meetup::title)
            .create_option_form()
            .edit_option_form(),
    )
}

#[halogen::resource(model = Issue, policy = LeadPolicy, user = User, slug = "issues", without_tenant_scope)]
impl halogen::ResourceHooks for LeadResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((MorphToSelect::new(Issue::lead_type, Issue::lead_id, leads()),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject),))
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add_resource_action::<AnnounceNext>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Announce>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<AnnounceSelected>()
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct Announced {
    pub meetup_id: i64,
}

fn announced(definition: ActionDefinition<Issue, Announced>) -> ActionDefinition<Issue, Announced> {
    definition.schema([Select::relationship(Announced::meetup_id, Meetup::title).create_option_form()])
}

/// Announces a meetup in an issue.
#[derive(Action)]
pub struct Announce;

impl Action for Announce {
    type Model = Issue;
    type User = User;
    type Input = Announced;

    fn definition(definition: ActionDefinition<Issue, Announced>) -> ActionDefinition<Issue, Announced> {
        announced(definition)
    }

    async fn authorize(_user: &User, _issue: &Issue) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_issue: &mut Issue, _user: &User, _input: Announced) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

/// Announces a meetup in each selected issue.
#[derive(Action)]
pub struct AnnounceSelected;

impl BulkAction for AnnounceSelected {
    type Model = Issue;
    type User = User;
    type Input = Announced;

    fn definition(definition: ActionDefinition<Issue, Announced>) -> ActionDefinition<Issue, Announced> {
        announced(definition)
    }

    async fn authorize(_user: &User, _issue: &Issue) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_issue: &mut Issue, _user: &User, _input: &Announced) -> laravel::Result<()> {
        Ok(())
    }
}

/// Announces a meetup in the next issue.
#[derive(Action)]
pub struct AnnounceNext;

impl ResourceAction<LeadResource> for AnnounceNext {
    type Input = Announced;

    fn definition(definition: ActionDefinition<(), Announced>) -> ActionDefinition<(), Announced> {
        definition.schema([Select::relationship(Announced::meetup_id, Meetup::title).create_option_form()])
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: Announced) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[halogen::resource(model = Lineup, policy = LineupPolicy, user = User, slug = "lineups")]
impl halogen::ResourceHooks for PlannedLineupResource {
    fn form(form: Form<Lineup>) -> Form<Lineup> {
        form.components((TextInput::new(Lineup::name).required(),))
    }

    fn table(table: Table<Lineup>) -> Table<Lineup> {
        table.columns((TextColumn::new(Lineup::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<PlannedIssuesRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Lineup::issues, user = User)]
impl halogen::RelationManagerHooks for PlannedIssuesRelationManager {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((MorphToSelect::new(Issue::lead_type, Issue::lead_id, leads()),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Announce>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<AnnounceSelected>()
    }
}

#[halogen::resource(model = Rundown, policy = RundownPolicy, user = User, slug = "rundowns")]
impl halogen::ResourceHooks for PlannedRundownResource {
    fn form(form: Form<Rundown>) -> Form<Rundown> {
        form.components((Builder::new(Rundown::sections).block(RundownSection::pick, |pick| {
            pick.components((MorphToSelect::new(PickBlock::lead_type, PickBlock::lead_id, leads()),))
        }),))
    }

    fn table(table: Table<Rundown>) -> Table<Rundown> {
        table.columns((TextColumn::new(Rundown::subject),))
    }
}

#[halogen::resource(model = Meetup, policy = PlannedMeetupPolicy, user = User, slug = "meetups")]
impl halogen::ResourceHooks for PlannedMeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            DateTimePicker::new(Meetup::starts_at).required(),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

#[halogen::resource(model = Post, policy = LeadPostPolicy, user = User, slug = "posts", without_tenant_scope)]
impl halogen::ResourceHooks for LeadPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

/// The leads' panel, beside the staff's and the contributors'.
pub struct Leads;

impl PanelId for Leads {
    const ID: &'static str = "leads";
}

fn with_leads() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Leads>()
                    .path("/leads")
                    .renderer::<React>()
                    .resource::<LeadResource>()
                    .resource::<PlannedRundownResource>()
                    .resource::<PlannedLineupResource>()
                    .resource::<PlannedMeetupResource>()
                    .resource::<LeadPostResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_leads)]
async fn a_lead_creates_and_edits_a_meetup_through_the_meetups_resource(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = create!(User::factory() { name: "Lan Pham" }).await?;
    let issue = create!(Issue::factory() { subject: "Next week" })
        .recycle(&forge)
        .await?;
    let edit = format!("/leads/issues/{}/edit", issue.id);
    let leads = || app.halogen::<User>().panel::<Leads>();
    let meetup = [("parent", "meetup")];

    // The record select opens the meetups' forms while its type is a meetup, and none for a post.
    leads()
        .edit::<LeadResource>(issue.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("resource.form.components.0.children.1.name", "lead_id")
        .equals(
            "resource.form.components.0.children.1.typeModals",
            json!({ "meetup": { "createOptionForm": true, "editOptionForm": true } }),
        );
    let modal = leads()
        .query(meetup)
        .option_form::<LeadResource>(Issue::lead_id)
        .acting_as(&editor)
        .await
        .assert_option_form();
    assert_eq!(
        (modal.heading.as_str(), modal.resource_url.as_str()),
        ("Create meetup", "/leads/meetups")
    );
    leads()
        .query([("parent", "post")])
        .option_form::<LeadResource>(Issue::lead_id)
        .acting_as(&editor)
        .await
        .assert_forbidden();

    // The meetup saves through its resource, and the select chooses it by its title.
    let starts_at: Timestamp = "2027-04-08T11:30:00Z".parse()?;
    leads()
        .query(meetup)
        .create_option::<LeadResource, Meetup>(
            Issue::lead_id,
            FormData::new()
                .set(Meetup::title, "Rust Hanoi #12")
                .set(Meetup::starts_at, starts_at),
        )
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.label", "Rust Hanoi #12");
    let planned = Meetup::first_where(Meetup::title.eq("Rust Hanoi #12"))
        .await?
        .expect("the meetup that the modal created");
    assert_eq!(planned.starts_at, starts_at);

    let modal = leads()
        .query(meetup)
        .edit_option_form::<LeadResource>(Issue::lead_id, planned.id)
        .acting_as(&editor)
        .await;
    modal.assert_status(200);
    let modal = modal.json();
    assert_eq!(
        (&modal["heading"], &modal["record"]["title"]),
        (&json!("Edit meetup"), &json!("Rust Hanoi #12"))
    );
    leads()
        .query(meetup)
        .update_option::<LeadResource, Meetup>(
            Issue::lead_id,
            planned.id,
            FormData::new()
                .set(Meetup::title, "Rust Hanoi #13")
                .set(Meetup::starts_at, starts_at),
        )
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.value", planned.id.to_string())
        .flash("option.label", "Rust Hanoi #13");
    assert_eq!(Meetup::find_or_fail(planned.id).await?.title, "Rust Hanoi #13");
    leads()
        .query([("parent", "post")])
        .edit_option_form::<LeadResource>(Issue::lead_id, planned.id)
        .acting_as(&editor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = with_leads)]
async fn a_block_creates_and_edits_a_meetup_through_the_meetups_resource(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = create!(User::factory() { name: "Lan Pham" }).await?;
    let issue = create!(Issue::factory() { subject: "Next week" })
        .recycle(&forge)
        .await?;
    let edit = format!("/leads/rundowns/{}/edit", issue.id);
    let lead = || FieldPath::block(Rundown::sections, RundownSection::pick, PickBlock::lead_id);
    let leads = || app.halogen::<User>().panel::<Leads>().query([("parent", "meetup")]);

    let page = app
        .halogen::<User>()
        .panel::<Leads>()
        .edit::<PlannedRundownResource>(issue.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .resource::<PlannedRundownResource>();
    assert_eq!(
        page.form_field(lead())["typeModals"],
        json!({ "meetup": { "createOptionForm": true, "editOptionForm": true } })
    );
    let modal = leads()
        .option_form::<PlannedRundownResource>(lead())
        .acting_as(&editor)
        .await
        .assert_option_form();
    assert_eq!(modal.heading, "Create meetup");

    let starts_at: Timestamp = "2027-04-08T11:30:00Z".parse()?;
    let planned = |title: &str| {
        FormData::new()
            .set(Meetup::title, title)
            .set(Meetup::starts_at, starts_at)
    };
    leads()
        .create_option::<PlannedRundownResource, Meetup>(lead(), planned("Rust Hanoi #12"))
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.label", "Rust Hanoi #12");
    let meetup = Meetup::first_where(Meetup::title.eq("Rust Hanoi #12"))
        .await?
        .expect("the meetup that the modal created");
    leads()
        .update_option::<PlannedRundownResource, Meetup>(lead(), meetup.id, planned("Rust Hanoi #13"))
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.value", meetup.id.to_string())
        .flash("option.label", "Rust Hanoi #13");

    app.halogen::<User>()
        .panel::<Leads>()
        .query([("parent", "post")])
        .option_form::<PlannedRundownResource>(lead())
        .acting_as(&editor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = with_leads)]
async fn the_modal_of_every_action_creates_a_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = create!(User::factory() { name: "Lan Pham" }).await?;
    let issue = create!(Issue::factory() { subject: "Next week" })
        .recycle(&forge)
        .await?;
    let issues = format!("/leads/lineups/{}/relations/issues", forge.id);
    for (edit, field) in [
        (
            "/leads/issues".to_owned(),
            format!("/leads/issues/{}/actions/announce/fields/meetup_id", issue.id),
        ),
        (
            "/leads/issues".to_owned(),
            "/leads/issues/actions/announce-next/fields/meetup_id".to_owned(),
        ),
        (
            "/leads/issues".to_owned(),
            "/leads/issues/bulk-actions/announce-selected/fields/meetup_id".to_owned(),
        ),
        (
            format!("/leads/lineups/{}/edit", forge.id),
            format!("{issues}/{}/actions/announce/fields/meetup_id", issue.id),
        ),
        (
            format!("/leads/lineups/{}/edit", forge.id),
            format!("{issues}/bulk-actions/announce-selected/fields/meetup_id"),
        ),
    ] {
        let modal = app
            .get(format!("{field}/option-form"))
            .acting_as(&editor)
            .await
            .assert_option_form();
        assert_eq!(modal.heading, "Create meetup", "{field}");
        app.post(format!("{field}/option-form"))
            .json(json!({ "title": field, "starts_at": "2027-04-08T11:30:00Z" }))
            .acting_as(&editor)
            .from(&edit)
            .follow_redirects()
            .await
            .assert_halogen()
            .flash("option.label", field);
    }
    Ok(())
}
