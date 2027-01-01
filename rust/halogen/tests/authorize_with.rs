//! `Panel::authorize_with`, which no page of the reference app uses until a roles plugin does: its
//! hooks answer before the panel's policy checks and a custom page's `authorize`, a denial wins over
//! a policy that allows, and a hook that lets the policy decide changes nothing. A relation manager's
//! export and import are its related resource's policy's, listed under the manager's resource. A check
//! whose `true` restricts the user is its policy's alone, which no hook lifts.

use halogen::accounts::MultiFactorAuthentication;
use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::import::{ImportAction, ImportColumn};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::FixtureNotification;
use halogen::testing::prelude::*;
use halogen::testing::{FakeMultiFactorAuthenticationProvider, PassesMultiFactorChallenges};
use halogen::widgets::Widgets;
use halogen::{AbilitySubject, AssetModule, Dashboard, Page, Panel, PanelPage, PolicyAbility, ability, any_user};
use laravel::auth::{Access, policy};
use laravel::model::{HasMany, model};
use laravel::testing::prelude::*;

pub mod support;

use support::User;
use support::renderer::Fixture;

/// A user whom the hook denies the report.
const DENIED: User = User::new(7, "Ada");
/// A user whom the hook leaves to the policy.
const DECIDED_BY_POLICY: User = User::new(8, "Bob");

struct ReportPolicy;

#[policy]
impl ReportPolicy {
    /// Everyone opens the report.
    pub fn view(_user: &User) -> bool {
        true
    }
}

#[halogen::page(policy = ReportPolicy::view, user = User, title = "Report")]
impl halogen::Page for ReportPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// A custom page that lets everyone in, drawn by the fixture's `Reports` component.
struct DeskPage;

impl PanelPage for DeskPage {
    type User = User;
    const SLUG: &'static str = "desk";

    fn title() -> Label {
        "Desk".into()
    }
}

impl CustomPage for DeskPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const OWNER: &'static str = "DeskPage";

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}

/// Denies the user 7 the report and the desk, and lets the policy decide the rest.
async fn denies_the_report(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    let is_denied =
        ability == PolicyAbility::new("ReportPolicy", "view") || ability == PolicyAbility::new("DeskPage", "authorize");
    Ok((is_denied && user.id == DENIED.id).then_some(false))
}

/// A hook that lets the policy decide every ability.
async fn passes(_user: &User, _ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok(None)
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<ReportPage>()
        .custom_page::<DeskPage>()
        .asset_module(
            AssetModule::embedded(
                Fixture,
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
        .authorize_with(passes)
        .authorize_with(denies_the_report)
}

fn create() -> Application {
    support::create(panel())
}

#[laravel::test(app = create)]
async fn a_hook_that_denies_wins_over_a_policy_that_allows(app: Application) {
    app.halogen()
        .page::<ReportPage>()
        .acting_as(&DENIED)
        .await
        .assert_status(403);
    app.halogen()
        .page::<ReportPage>()
        .acting_as(&DECIDED_BY_POLICY)
        .await
        .assert_ok();
    app.get("/admin/desk").acting_as(&DENIED).await.assert_status(403);
    app.get("/admin/desk").acting_as(&DECIDED_BY_POLICY).await.assert_ok();
}

#[laravel::test(app = create)]
async fn the_panel_lists_the_pages_ability(_app: Application) {
    let panel = laravel::resolve::<Panel<User>>().await.unwrap();
    let abilities = panel.abilities();
    assert_eq!(abilities.len(), 2);
    assert_eq!(abilities[0].subject(), &AbilitySubject::Page("report".to_owned()));
    assert_eq!(abilities[0].ability(), PolicyAbility::new("ReportPolicy", "view"));
    assert_eq!(panel.allows(&DENIED, &abilities[0]).await.unwrap(), Some(false));
    assert_eq!(
        panel.allows(&DECIDED_BY_POLICY, &abilities[0]).await.unwrap(),
        Some(true)
    );
    assert_eq!(ReportPage::ability(), Some(PolicyAbility::new("ReportPolicy", "view")));

    // A custom page lists its own `authorize`, by the type that it names.
    assert_eq!(abilities[1].subject(), &AbilitySubject::Page("desk".to_owned()));
    assert_eq!(abilities[1].ability(), PolicyAbility::new("DeskPage", "authorize"));
    assert_eq!(panel.allows(&DENIED, &abilities[1]).await.unwrap(), Some(false));
    assert_eq!(
        panel.allows(&DECIDED_BY_POLICY, &abilities[1]).await.unwrap(),
        Some(true)
    );
}

#[model]
pub struct Venue {
    pub id: i64,
    pub name: String,
    #[has_many]
    pub meetups: HasMany<Meetup>,
}

#[model]
pub struct Meetup {
    pub id: i64,
    pub venue_id: i64,
    pub title: String,
}

pub struct VenuePolicy;

impl VenuePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _venue: &Venue) -> bool {
        true
    }

    pub fn delete(_user: &User, _venue: &Venue) -> bool {
        true
    }
}

/// A policy without `export` and `import`, which `view_any` and `create` stand for.
pub struct MeetupPolicy;

impl MeetupPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        true
    }
}

/// Restricts every user: each sets up a second factor and reads the venues alone.
pub struct SecurityPolicy;

impl SecurityPolicy {
    pub fn requires_second_factor(_user: &User) -> bool {
        true
    }

    pub fn reads_venues_only(_user: &User) -> bool {
        true
    }
}

#[halogen::resource(model = Venue, policy = VenuePolicy, user = User)]
impl halogen::ResourceHooks for VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<MeetupsRelationManager>()
    }
}

/// The meetups' own resource, which neither exports nor imports.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, user = User)]
impl halogen::ResourceHooks for MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

#[halogen::relation_manager(relationship = Venue::meetups, user = User)]
impl halogen::RelationManagerHooks for MeetupsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn export(action: ExportAction<Meetup>) -> ExportAction<Meetup> {
        action
    }

    fn import(action: ImportAction<Meetup>) -> ImportAction<Meetup> {
        action.columns([ImportColumn::new(Meetup::title).required_mapping()])
    }
}

/// Denies the user 7 the meetups' export and import, and lets the policy decide the rest.
async fn denies_the_meetups_exchange(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    let is_denied = ability == PolicyAbility::new("MeetupPolicy", "export")
        || ability == PolicyAbility::new("MeetupPolicy", "import");
    Ok((is_denied && user.id == DENIED.id).then_some(false))
}

fn with_venues() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .database_notifications::<FixtureNotification>()
            .resource::<VenueResource>()
            .resource::<MeetupResource>()
            .authorize_with(denies_the_meetups_exchange),
    )
}

#[laravel::test(app = with_venues)]
async fn a_relation_managers_export_and_import_are_listed_under_its_resource(_app: Application) {
    let panel = laravel::resolve::<Panel<User>>().await.unwrap();
    let abilities = panel.abilities();
    let listed = |slug: &str| -> Vec<String> {
        abilities
            .iter()
            .filter(|ability| ability.subject() == &AbilitySubject::Resource(slug.to_owned()))
            .map(|ability| ability.ability().name())
            .collect()
    };
    let policy = |owner: &str| ["view_any", "create", "update", "delete"].map(|method| format!("{owner}::{method}"));
    assert_eq!(listed("meetups"), policy("MeetupPolicy"));
    let mut venues = policy("VenuePolicy").to_vec();
    venues.extend(["MeetupPolicy::export".to_owned(), "MeetupPolicy::import".to_owned()]);
    assert_eq!(listed("venues"), venues);

    for method in ["export", "import"] {
        let ability = abilities
            .iter()
            .find(|ability| ability.ability() == PolicyAbility::new("MeetupPolicy", method))
            .expect("the venues list the meetups' exchange");
        assert_eq!(panel.allows(&DENIED, ability).await.unwrap(), Some(false), "{method}");
        assert_eq!(
            panel.allows(&DECIDED_BY_POLICY, ability).await.unwrap(),
            Some(true),
            "{method}"
        );
    }
}

/// The venues again, as a list that the users whom `reads_venues_only` allows only read.
#[halogen::resource(model = Venue, policy = VenuePolicy, user = User, slug = "venues")]
impl halogen::ResourceHooks for ReadOnlyVenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table
            .columns((TextColumn::new(Venue::name),))
            .read_only_for(ability!(SecurityPolicy::reads_venues_only))
            .lazy_loaded()
    }
}

/// The profile, where a user sets up a second factor.
struct Profile;

impl PanelPage for Profile {
    type User = User;
    const SLUG: &'static str = "profile";

    fn title() -> Label {
        "Profile".into()
    }
}

impl Page for Profile {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// A user who set up a second factor.
const ENROLLED: User = User::new(9, "Cam");

/// Grants the venues' list and denies every other ability, as a roles plugin does to a role that holds that alone.
async fn lists_venues_alone(_user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok(Some(ability == PolicyAbility::new("VenuePolicy", "view_any")))
}

fn with_restrictions() -> Application {
    let sms = FakeMultiFactorAuthenticationProvider::new("sms");
    sms.enable(&ENROLLED);
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .profile::<Profile>()
            .multi_factor_authentication(
                MultiFactorAuthentication::new()
                    .provider(sms)
                    .required_for(ability!(SecurityPolicy::requires_second_factor)),
            )
            .resource::<ReadOnlyVenueResource>()
            .authorize_with(lists_venues_alone),
    )
}

#[laravel::test(app = with_restrictions)]
async fn a_hook_that_denies_a_restriction_leaves_it_in_place(app: Application) {
    app.get("/admin/venues")
        .acting_as(&DENIED)
        .await
        .assert_redirect_to("/admin/multi-factor-authentication/set-up");
    app.halogen()
        .index::<ReadOnlyVenueResource>()
        .acting_as_past_challenge(&ENROLLED)
        .await
        .assert_halogen()
        .equals("resource.table.readOnly", true);

    let panel = laravel::resolve::<Panel<User>>().await.unwrap();
    let listed: Vec<String> = panel
        .abilities()
        .iter()
        .map(|ability| ability.ability().name())
        .collect();
    assert_eq!(
        listed,
        [
            "VenuePolicy::view_any",
            "VenuePolicy::create",
            "VenuePolicy::update",
            "VenuePolicy::delete"
        ]
    );
}

/// A custom page and a dashboard whose checks have no name, and a handler of the page.
struct NoticePage;

impl PanelPage for NoticePage {
    type User = User;
    const SLUG: &'static str = "notice";

    fn title() -> Label {
        "Notice".into()
    }
}

impl CustomPage for NoticePage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers.add::<PinNotice>()
    }
}

struct PinNotice;

#[laravel::input]
#[validate(authenticated)]
struct Pin {
    #[validate(required)]
    title: String,
}

impl PageHandler<NoticePage> for PinNotice {
    const NAME: &'static str = "pin";
    type Input = Pin;
    type Output = String;

    async fn handle(_user: &User, input: Pin) -> laravel::Result<String> {
        Ok(input.title)
    }
}

struct Figures;

impl PanelPage for Figures {
    type User = User;
    const SLUG: &'static str = "figures";

    fn title() -> Label {
        "Figures".into()
    }
}

impl Dashboard for Figures {
    type Filters = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}

#[laravel::test]
async fn the_doctor_names_the_checks_that_no_hook_answers() {
    let app = support::create(panel().custom_page::<NoticePage>().dashboard::<Figures>());

    // A check may mean to run alone, so none of them is a problem.
    let doctor = app.command("halogen:doctor --strict").await;
    doctor.assert_successful();

    for unnamed in [
        "the page `notice`",
        "a handler of the page `notice`",
        "the page `figures`",
    ] {
        assert!(
            doctor.output().lines().any(|line| line.trim() == unnamed),
            "{unnamed}: {}",
            doctor.output()
        );
    }
    assert!(!doctor.output().contains("the page `desk`"), "{}", doctor.output());
}

#[laravel::test]
async fn a_choice_that_the_code_states_stops_no_release() {
    let chosen = || panel().without_history_encryption().allow_public_files_disk();
    support::create(chosen())
        .command("halogen:doctor --strict")
        .await
        .assert_successful()
        .assert_error_output_contains("`without_history_encryption` lets a browser's history restore the pages")
        .assert_error_output_contains("`allow_public_files_disk` lets anyone with a link download")
        .assert_error_output_contains("No problems found.");

    support::create(chosen().locale("pt_BR"))
        .command("halogen:doctor --strict")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("1 problem found.");
}
