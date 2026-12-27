//! The Feature flags plugin conforms to the panel's plugin contract, and in an application of its own it shows whom each
//! flag is on for without checking one, turns it on and off for the record that a user picks, for all that is stored
//! and for the whole application, names only the records that the user may view, and leaves alone what it can't change.
//! The tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use halogen::events::{ActionChange, ActionRan};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{StoreFixtures, assert_plugin_conforms, assert_store_conforms, assert_write_event, plugin_app};
use halogen::{AbilitySubject, Cluster, HasTenants, Panel, Tenant, any_user};
use halogen_feature_flags::{
    CheckUser, FeatureFlags, FeatureFlagsUser, FlagResource, Flags, Forget, ForgetStored, ForgetValue, PickedInput,
    StoredValue, StoredValueResource, StoredValues, TurnOff, TurnOffFor, TurnOffStored, TurnOn, TurnOnFor,
    TurnOnStored, TurnValueOff, TurnValueOn,
};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, FromRow, col};
use laravel::event;
use laravel::feature::{self, FeatureStore, Global, HasFeatures, ScopeKey, flag};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::lang;
use laravel::model::model;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

laravel::db::migrations!(fn migrations = "tests/database/migrations");

/// Whom the flags are for. The staff changes the flags, the board sees them alone, and the readers see none.
#[model(morph = "member")]
pub struct Member {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub team_id: i64,
}

impl Authenticatable for Member {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl FeatureFlagsUser for Member {
    fn can_view_feature_flags(&self) -> bool {
        !self.email.ends_with("@reader.example")
    }

    fn can_manage_feature_flags(&self) -> bool {
        !self.email.ends_with("@board.example")
    }
}

#[model]
pub struct Team {
    pub id: i64,
    pub name: String,
}

impl HasFeatures for Team {
    fn feature_key(&self) -> ScopeKey {
        ScopeKey::new("Team", self.id)
    }
}

impl Tenant for Team {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Team> for Member {
    async fn tenants(&self) -> laravel::Result<Vec<Team>> {
        Team::query().order_by(Team::id.asc()).get().await
    }

    async fn can_access_tenant(&self, _team: &Team) -> laravel::Result<bool> {
        Ok(true)
    }
}

#[flag]
fn new_editor(_member: &Member) -> bool {
    true
}

#[flag]
fn beta(_member: Option<&Member>) -> bool {
    false
}

#[flag]
fn layout(_member: &Member) -> Option<String> {
    Some("compact".to_owned())
}

#[flag]
fn read_only() -> bool {
    false
}

#[flag(name = "team/billing")]
fn billing(_team: &Team) -> bool {
    false
}

pub struct MemberPolicy;

impl MemberPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn view(_member: &Member, other: &Member) -> bool {
        !other.email.ends_with("@private.example")
    }

    pub fn create(_member: &Member) -> bool {
        true
    }

    pub fn update(_member: &Member, _other: &Member) -> bool {
        false
    }

    pub fn delete(_member: &Member, _other: &Member) -> bool {
        true
    }
}

#[halogen::resource(
    model = Member,
    policy = MemberPolicy,
    user = Member,
    record_title_attribute = Member::name,
    without_tenant_scope
)]
impl halogen::ResourceHooks for MemberResource {
    fn form(form: Form<Member>) -> Form<Member> {
        form.components((TextInput::new(Member::name).required(),))
    }

    fn table(table: Table<Member>) -> Table<Member> {
        table.columns((TextColumn::new(Member::name),))
    }
}

/// The members of the panel's team.
#[halogen::resource(
    model = Member,
    policy = MemberPolicy,
    user = Member,
    record_title_attribute = Member::name,
    tenant = Team,
    tenant_ownership_relationship = Member::team_id
)]
impl halogen::ResourceHooks for TeammateResource {
    fn form(form: Form<Member>) -> Form<Member> {
        form.components((TextInput::new(Member::name).required(),))
    }

    fn table(table: Table<Member>) -> Table<Member> {
        table.columns((TextColumn::new(Member::name),))
    }
}

pub struct TeamPolicy;

impl TeamPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn create(_member: &Member) -> bool {
        true
    }

    pub fn update(_member: &Member, _team: &Team) -> bool {
        true
    }

    pub fn delete(_member: &Member, _team: &Team) -> bool {
        true
    }
}

#[halogen::resource(
    model = Team,
    policy = TeamPolicy,
    user = Member,
    record_title_attribute = Team::name,
    without_tenant_scope
)]
impl halogen::ResourceHooks for TeamResource {
    fn form(form: Form<Team>) -> Form<Team> {
        form.components((TextInput::new(Team::name).required(),))
    }

    fn table(table: Table<Team>) -> Table<Team> {
        table.columns((TextColumn::new(Team::name),))
    }
}

type FlagPage = FlagResource<Member>;
type ValueTable = StoredValueResource<Member>;

fn plugin() -> FeatureFlags<Member> {
    FeatureFlags::default().feature_scope(Member::email)
}

fn panel(plugin: FeatureFlags<Member>) -> Panel<Member> {
    Panel::new(any_user::<Member>)
        .renderer::<React>()
        .resource::<MemberResource>()
        .plugin_with(plugin)
}

fn configure(panel: Panel<Member>) -> ApplicationBuilder {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
        .with_migrations(migrations())
        // An application's tests keep the values in memory.
        .with_env("FEATURE_STORE", "database");
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

fn create() -> Application {
    configure(panel(plugin())).create()
}

/// The application whose flags are for its members and for its teams.
fn create_with_teams() -> Application {
    configure(panel(plugin().feature_scope(Team::name)).resource::<TeamResource>()).create()
}

/// Each team's panel under `/admin/{team}`.
fn create_with_tenants() -> Application {
    configure(
        Panel::new(any_user::<Member>)
            .renderer::<React>()
            .tenant::<Team>()
            .resource::<TeammateResource>()
            .plugin_with(plugin()),
    )
    .create()
}

fn create_with_a_scope_that_no_resource_lists() -> Application {
    configure(panel(plugin().feature_scope(Team::name))).create()
}

fn create_in_memory() -> Application {
    configure(panel(plugin())).with_env("FEATURE_STORE", "memory").create()
}

fn create_without_the_table() -> Application {
    configure(panel(plugin()))
        .with_env("DB_FEATURE_TABLE", "flags")
        .create()
}

fn create_in_vietnamese() -> Application {
    configure(panel(plugin()).locale("vi".to_owned())).create()
}

async fn member(name: &str, email: &str) -> laravel::Result<Member> {
    Member::create().name(name).email(email).team_id(0).await
}

/// Who changes the flags.
async fn grace() -> laravel::Result<Member> {
    member("Grace Staff", "grace@staff.example").await
}

async fn ada() -> laravel::Result<Member> {
    member("Ada Lovelace", "ada@reader.example").await
}

async fn linus() -> laravel::Result<Member> {
    member("Linus Reader", "linus@reader.example").await
}

fn key(record: &impl HasFeatures) -> String {
    record.feature_key().to_string()
}

fn picked(holder: impl Into<String>) -> PickedInput {
    PickedInput { holder: holder.into() }
}

#[derive(FromRow)]
struct Kept {
    id: i64,
    scope: String,
    value: String,
}

async fn kept(flag: &str) -> laravel::Result<Vec<Kept>> {
    db::table("features").filter(col("name").eq(flag)).get().await
}

/// What is stored of the flag, by whom it is for.
async fn stored(flag: &str) -> laravel::Result<BTreeMap<String, String>> {
    let kept = kept(flag).await?;
    Ok(kept.into_iter().map(|kept| (kept.scope, kept.value)).collect())
}

fn values<const N: usize>(values: [(String, &str); N]) -> BTreeMap<String, String> {
    values
        .map(|(scope, value)| (scope, value.to_owned()))
        .into_iter()
        .collect()
}

async fn id_of(flag: &str, scope: &str) -> laravel::Result<i64> {
    let kept = kept(flag).await?;
    Ok(kept.iter().find(|kept| kept.scope == scope).expect("a stored value").id)
}

/// Whom the rows of a flag's page are for.
async fn holders(app: &Application, url: &str, user: &Member) -> Vec<String> {
    let page = app.get(url).acting_as(user).await.assert_ok().assert_halogen();
    let values = page.reload_only(&["widget:values-of-flag"]).await;
    let rows = values
        .prop("widget:values-of-flag.records.data")
        .and_then(Value::as_array);
    rows.expect("rows")
        .iter()
        .filter_map(|row| row["holder"].as_str().map(str::to_owned))
        .collect()
}

/// What the picker finds, by its value.
fn options(response: &TestResponse) -> BTreeMap<String, String> {
    let found = response.assert_ok().json();
    let options = found.as_array().expect("options").iter();
    options
        .map(|option| {
            let text = |name: &str| option[name].as_str().expect("a text").to_owned();
            (text("value"), text("label"))
        })
        .collect()
}

struct Support;

impl Cluster for Support {
    const SLUG: &'static str = "support";

    fn title() -> halogen::i18n::Label {
        "Support".into()
    }
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Member, React>(FeatureFlags::default());
    assert_plugin_conforms::<Member, React>(FeatureFlags::default().navigation_group("Administration"));
    assert_plugin_conforms::<Member, React>(FeatureFlags::default().cluster::<Support>());
    assert_plugin_conforms::<CheckUser, React>(FeatureFlags::default());
}

/// The abilities that a roles plugin grants, with the Go module's names and answers.
#[laravel::test(app = create)]
async fn the_panel_lists_the_plugins_abilities_under_the_names_of_both_languages(
    _app: Application,
) -> laravel::Result<()> {
    let board = member("Board Member", "board@board.example").await?;
    let panel = laravel::resolve::<Panel<Member>>().await?;
    let mut listed = Vec::new();
    for ability in panel.abilities() {
        let AbilitySubject::Resource(slug) = ability.subject() else {
            continue;
        };
        if !slug.starts_with("feature-flag") {
            continue;
        }
        let answer = match panel.allows(&board, &ability).await? {
            Some(true) => "allowed",
            Some(false) => "denied",
            None => "depends on the record",
        };
        listed.push(format!("{slug} · {}: {answer}", ability.ability().name()));
    }
    listed.sort();
    assert_eq!(
        listed,
        [
            "feature-flag-values · FeatureFlagsPolicy::create: denied",
            "feature-flag-values · FeatureFlagsPolicy::delete: depends on the record",
            "feature-flag-values · FeatureFlagsPolicy::update: depends on the record",
            "feature-flag-values · FeatureFlagsPolicy::view: depends on the record",
            "feature-flag-values · FeatureFlagsPolicy::view_any: allowed",
            "feature-flag-values · ForgetValue::authorize: depends on the record",
            "feature-flag-values · TurnValueOff::authorize: depends on the record",
            "feature-flag-values · TurnValueOn::authorize: depends on the record",
            "feature-flags · FeatureFlagsPolicy::create: denied",
            "feature-flags · FeatureFlagsPolicy::delete: depends on the record",
            "feature-flags · FeatureFlagsPolicy::update: depends on the record",
            "feature-flags · FeatureFlagsPolicy::view: depends on the record",
            "feature-flags · FeatureFlagsPolicy::view_any: allowed",
            "feature-flags · Forget::authorize: depends on the record",
            "feature-flags · ForgetStored::authorize: depends on the record",
            "feature-flags · TurnOff::authorize: depends on the record",
            "feature-flags · TurnOffFor::authorize: depends on the record",
            "feature-flags · TurnOffStored::authorize: depends on the record",
            "feature-flags · TurnOn::authorize: depends on the record",
            "feature-flags · TurnOnFor::authorize: depends on the record",
            "feature-flags · TurnOnStored::authorize: depends on the record",
        ]
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_stores_conform(app: Application) -> laravel::Result<()> {
    let (grace, ada, linus) = (grace().await?, ada().await?, linus().await?);
    app.freeze_second();
    ada.features().activate(beta).await?;
    linus.features().activate(beta).await?;
    app.travel(1.hours());
    grace.features().activate(beta).await?;
    let mut ids: Vec<i64> = kept("beta").await?.iter().map(|kept| kept.id).collect();
    ids.sort_unstable();
    let ada = id_of("beta", &key(&ada)).await?;

    let flags = StoreFixtures::new(&grace, ["beta", "layout", "new_editor", "read_only", "team~2Fbilling"])
        .search("LAY", ["layout"])
        .outside("purged");
    assert_store_conforms::<Flags, _>(&app, flags).await?;
    let values = StoreFixtures::new(&grace, ids)
        .search("ada@reader", [ada])
        .sort(StoredValue::updated_at)
        .outside("999999");
    assert_store_conforms::<StoredValues, _>(&app, values).await
}

#[laravel::test(app = create)]
async fn the_list_tells_whom_each_flag_is_on_for_and_checks_none(app: Application) -> laravel::Result<()> {
    let (grace, ada, linus) = (grace().await?, ada().await?, linus().await?);
    ada.features().activate(new_editor).await?;
    linus.features().deactivate(new_editor).await?;
    Global.features().activate(read_only).await?;

    let page = app
        .halogen()
        .index::<FlagPage>()
        .acting_as(&grace)
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("records.total", 5);
    for (at, (id, state, scopes, on)) in [
        ("beta", "unchecked", json!(["Member"]), json!(0)),
        ("layout", "other", json!(["Member"]), json!(null)),
        ("new_editor", "mixed", json!(["Member"]), json!(1)),
        ("read_only", "on", json!(["The whole application"]), json!(1)),
        ("team~2Fbilling", "unchecked", json!([]), json!(0)),
    ]
    .into_iter()
    .enumerate()
    {
        page.equals(&format!("records.data.{at}.id"), id)
            .equals(&format!("records.data.{at}.state"), state)
            .equals(&format!("records.data.{at}.scopes"), scopes)
            .equals(&format!("records.data.{at}.on"), on);
    }
    let show = |id: &str| app.halogen().show::<FlagPage>(id).acting_as(&grace);
    show("new_editor").await.assert_ok();
    show("purged").await.assert_not_found();

    // A check would have stored what the rule says.
    assert_eq!(db::table("features").count().await?, 3);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_page_of_a_flag_lists_its_values_newest_first(app: Application) -> laravel::Result<()> {
    let (grace, ada, linus) = (grace().await?, ada().await?, linus().await?);
    let secret = member("Secret Agent", "secret@private.example").await?;
    for member in [&ada, &linus, &secret] {
        member.features().activate(beta).await?;
        app.travel(1.minutes());
    }
    feature::guest::<Member>().activate(beta).await?;
    ada.features().activate(new_editor).await?;

    assert_eq!(
        holders(&app, "/admin/feature-flags/beta", &grace).await,
        ["Guests", &key(&secret), "Linus Reader", "Ada Lovelace"]
    );
    let (known, hidden) = (id_of("beta", &key(&ada)).await?, id_of("beta", &key(&secret)).await?);
    app.halogen()
        .index::<ValueTable>()
        .acting_as(&grace)
        .await
        .assert_halogen()
        .resource::<ValueTable>()
        .assert_record_action_visible::<TurnValueOff<Member>>(known)
        .assert_record_action_hidden::<TurnValueOn<Member>>(known)
        .assert_record_action_hidden::<TurnValueOff<Member>>(hidden)
        .assert_record_action_hidden::<ForgetValue<Member>>(hidden);
    for (query, total) in [
        ("search=ada@reader", 2),
        ("search=secret@private", 0),
        ("filter[flag]=beta&filter[state]=on", 4),
        ("filter[flag]=beta&filter[state]=off", 0),
    ] {
        app.get(format!("/admin/feature-flag-values?{query}"))
            .acting_as(&grace)
            .await
            .assert_halogen()
            .equals("records.total", total);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn a_flag_is_turned_on_and_off_for_the_one_picked(app: Application) -> laravel::Result<()> {
    let (grace, _, linus) = (grace().await?, ada().await?, linus().await?);
    let found = app
        .halogen::<Member>()
        .search("linus@")
        .action_options::<FlagPage, TurnOnFor<Member>>("beta", PickedInput::holder)
        .acting_as(&grace)
        .await;
    let option = format!("0|{}", linus.id);
    assert_eq!(options(&found), values([(option.clone(), "Linus Reader")]));

    app.halogen()
        .call_action::<FlagPage, TurnOnFor<Member>>("beta", picked(&option))
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("beta").await?, values([(key(&linus), "true")]));
    let events = event::fake().only::<ActionRan>();
    app.halogen()
        .call_action::<FlagPage, TurnOffFor<Member>>("beta", picked(&option))
        .acting_as(&grace)
        .await
        .assert_redirect();

    assert_eq!(stored("beta").await?, values([(key(&linus), "false")]));
    assert_write_event::<ActionRan>(&events, |event| {
        event.resource == "feature-flags"
            && event.action == "turn-off-for"
            && event.key == "beta"
            && event.action_changes == [ActionChange::new("value", "Linus Reader", "On", "Off")]
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn the_picker_offers_only_whom_the_user_may_view(app: Application) -> laravel::Result<()> {
    let grace = grace().await?;
    let secret = member("Secret Agent", "secret@private.example").await?;

    let found = app
        .halogen::<Member>()
        .search("secret@")
        .action_options::<FlagPage, TurnOnFor<Member>>("beta", PickedInput::holder)
        .acting_as(&grace)
        .await;
    assert!(options(&found).is_empty());
    let hidden = format!("0|{}", secret.id);
    for forged in [hidden.as_str(), "0|abc", "7|1", "-1|1", "nobody", "0|999999"] {
        app.halogen()
            .call_action::<FlagPage, TurnOnFor<Member>>("beta", picked(forged))
            .from("/admin/feature-flags/beta")
            .acting_as(&grace)
            .await
            .assert_invalid(&["holder"]);
    }
    assert_eq!(db::table("features").count().await?, 0);
    Ok(())
}

#[laravel::test(app = create_with_teams)]
async fn a_flag_takes_the_records_of_its_own_model_alone(app: Application) -> laravel::Result<()> {
    let grace = grace().await?;
    ada().await?;
    let team = Team::create().name("ada's team").await?;
    let option = format!("1|{}", team.id);

    let found = app
        .halogen::<Member>()
        .search("ada")
        .action_options::<FlagPage, TurnOnFor<Member>>("beta", PickedInput::holder)
        .acting_as(&grace)
        .await;
    let found = options(&found);
    assert_eq!(found.len(), 2);
    assert_eq!(found[&option], "ada's team (team)");
    app.halogen()
        .call_action::<FlagPage, TurnOnFor<Member>>("beta", picked(&option))
        .from("/admin/feature-flags/beta")
        .acting_as(&grace)
        .await
        .assert_invalid_messages(&[("holder", "The flag is for: Member.")]);
    app.halogen()
        .call_action::<FlagPage, TurnOnFor<Member>>("team~2Fbilling", picked(&option))
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("team/billing").await?, values([(key(&team), "true")]));
    Ok(())
}

#[laravel::test(app = create)]
async fn all_stored_values_change_and_whoever_has_none_keeps_the_rule(app: Application) -> laravel::Result<()> {
    let (grace, ada, linus) = (grace().await?, ada().await?, linus().await?);
    ada.features().deactivate(new_editor).await?;
    ada.features().activate(beta).await?;

    app.halogen()
        .call_action::<FlagPage, TurnOnStored<Member>>("new_editor", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("new_editor").await?, values([(key(&ada), "true")]));
    let events = event::fake().only::<ActionRan>();
    app.halogen()
        .call_action::<FlagPage, TurnOffStored<Member>>("new_editor", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("new_editor").await?, values([(key(&ada), "false")]));
    assert_write_event::<ActionRan>(&events, |event| {
        event.action == "turn-off-stored"
            && event.action_changes
                == [
                    ActionChange::new("on", "On", 1, 0),
                    ActionChange::new("off", "Off", 0, 1),
                ]
    });
    assert!(linus.features().active(new_editor).await?);
    app.halogen()
        .call_action::<FlagPage, ForgetStored<Member>>("new_editor", ())
        .acting_as(&grace)
        .await
        .assert_redirect();

    assert_eq!(stored("new_editor").await?, values([]));
    assert_eq!(stored("beta").await?, values([(key(&ada), "true")]));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_flag_of_the_whole_application_needs_no_picker(app: Application) -> laravel::Result<()> {
    let grace = grace().await?;
    app.halogen()
        .show::<FlagPage>("read_only")
        .acting_as(&grace)
        .await
        .assert_halogen()
        .resource::<FlagPage>()
        .assert_header_action_visible::<TurnOn<Member>>()
        .assert_header_action_hidden::<TurnOnFor<Member>>()
        .assert_header_action_hidden::<TurnOnStored<Member>>()
        .assert_header_action_hidden::<Forget<Member>>();

    app.halogen()
        .call_action::<FlagPage, TurnOn<Member>>("read_only", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("read_only").await?, values([(key(&Global), "true")]));
    app.halogen()
        .call_action::<FlagPage, TurnOff<Member>>("read_only", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("read_only").await?, values([(key(&Global), "false")]));
    let id = id_of("read_only", &key(&Global)).await?;
    app.halogen()
        .call_action::<ValueTable, TurnValueOn<Member>>(id, ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(stored("read_only").await?, values([(key(&Global), "true")]));
    app.halogen()
        .call_action::<FlagPage, Forget<Member>>("read_only", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(db::table("features").count().await?, 0);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_stored_value_is_changed_and_forgotten_from_its_row(app: Application) -> laravel::Result<()> {
    let (grace, ada, linus) = (grace().await?, ada().await?, linus().await?);
    ada.features().activate(beta).await?;
    linus.features().activate(beta).await?;
    let id = id_of("beta", &key(&ada)).await?;

    app.halogen()
        .call_action::<ValueTable, TurnValueOff<Member>>(id, ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(
        stored("beta").await?,
        values([(key(&ada), "false"), (key(&linus), "true")])
    );
    let events = event::fake().only::<ActionRan>();
    let forget = || {
        app.halogen()
            .call_action::<ValueTable, ForgetValue<Member>>(id, ())
            .acting_as(&grace)
    };
    forget().await.assert_redirect();

    assert_eq!(stored("beta").await?, values([(key(&linus), "true")]));
    assert_write_event::<ActionRan>(&events, |event| {
        event.title.as_deref() == Some("Ada Lovelace")
            && event.action_changes == [ActionChange::new("value", "beta", "Off", Value::Null)]
    });
    forget().await.assert_not_found();
    Ok(())
}

#[laravel::test(app = create)]
async fn what_the_panel_cannot_change_is_shown_alone(app: Application) -> laravel::Result<()> {
    let (grace, ada) = (grace().await?, ada().await?);
    ada.features().activate_with(layout, "wide".to_owned()).await?;
    let team = Team::create().name("North").await?;
    team.features().activate(billing).await?;

    for (id, notice) in [("layout", "on or off, so"), ("team~2Fbilling", "told whom it")] {
        let page = app.halogen().show::<FlagPage>(id).acting_as(&grace).await;
        page.assert_ok().assert_see(notice);
        page.assert_halogen()
            .resource::<FlagPage>()
            .assert_header_action_hidden::<TurnOnFor<Member>>()
            .assert_header_action_hidden::<TurnOnStored<Member>>()
            .assert_header_action_hidden::<ForgetStored<Member>>()
            .assert_header_action_hidden::<TurnOn<Member>>();
        app.halogen()
            .call_action::<FlagPage, ForgetStored<Member>>(id, ())
            .acting_as(&grace)
            .await
            .assert_forbidden();
    }
    app.get("/admin/feature-flag-values?filter[flag]=layout&filter[state]=other")
        .acting_as(&grace)
        .await
        .assert_halogen()
        .equals("records.total", 1)
        .equals("records.data.0.$cells.state.description", r#""wide""#);
    app.halogen()
        .call_action::<ValueTable, ForgetValue<Member>>(id_of("layout", &key(&ada)).await?, ())
        .acting_as(&grace)
        .await
        .assert_forbidden();
    assert_eq!(db::table("features").count().await?, 2);
    Ok(())
}

#[laravel::test(app = create_with_tenants)]
async fn a_panel_with_tenants_names_only_the_tenants_own_and_changes_every_tenants_values(
    app: Application,
) -> laravel::Result<()> {
    let grace = grace().await?;
    let (north, south) = (Team::create().name("North").await?, Team::create().name("South").await?);
    let here = Member::create()
        .name("Mira North")
        .email("mira@reader.example")
        .team_id(north.id)
        .await?;
    let elsewhere = Member::create()
        .name("Jonas South")
        .email("jonas@reader.example")
        .team_id(south.id)
        .await?;
    here.features().activate(beta).await?;
    elsewhere.features().activate(beta).await?;
    let panel = || app.halogen::<Member>().tenant(&north);
    let url = panel().show_url::<FlagPage>("beta");

    let mut named = holders(&app, &url, &grace).await;
    named.sort();
    let mut expected = ["Mira North".to_owned(), key(&elsewhere)];
    expected.sort();
    assert_eq!(named, expected);
    let found = panel()
        .search("jonas")
        .action_options::<FlagPage, TurnOnFor<Member>>("beta", PickedInput::holder)
        .acting_as(&grace)
        .await;
    assert!(options(&found).is_empty());
    panel()
        .call_action::<FlagPage, TurnOffFor<Member>>("beta", picked(format!("0|{}", elsewhere.id)))
        .from(&url)
        .acting_as(&grace)
        .await
        .assert_invalid(&["holder"]);
    panel()
        .call_action::<FlagPage, TurnOffStored<Member>>("beta", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(
        stored("beta").await?,
        values([(key(&here), "false"), (key(&elsewhere), "false")])
    );
    Ok(())
}

#[laravel::test(app = create_with_a_scope_that_no_resource_lists)]
#[should_panic(expected = "names `Team`, which no resource of the panel `admin` lists")]
async fn the_boot_fails_with_a_scope_that_nobody_could_find(_app: Application) {
    unreachable!("the application boots before the test");
}

type Rows = feature::StoredValues;

/// A store that lists no values, which the test reads directly.
#[derive(Clone, Default)]
struct RemoteStore(Arc<Mutex<Rows>>);

impl RemoteStore {
    fn value(&self, flag: &str, scope: ScopeKey) -> Option<String> {
        self.0.lock().unwrap().get(&(flag.to_owned(), scope)).cloned()
    }
}

impl FeatureStore for RemoteStore {
    async fn get_many(&self, features: &[&str], scopes: &[ScopeKey]) -> laravel::Result<Rows> {
        let mut found = self.0.lock().unwrap().clone();
        found.retain(|(name, scope), _| features.contains(&name.as_str()) && scopes.contains(scope));
        Ok(found)
    }

    async fn add(&self, feature: &str, scope: &ScopeKey, value: &str) -> laravel::Result<Option<String>> {
        let mut rows = self.0.lock().unwrap();
        let key = (feature.to_owned(), scope.clone());
        if let Some(earlier) = rows.get(&key) {
            return Ok(Some(earlier.clone()));
        }
        rows.insert(key, value.to_owned());
        Ok(None)
    }

    async fn set(&self, feature: &str, scope: &ScopeKey, value: &str) -> laravel::Result<()> {
        let key = (feature.to_owned(), scope.clone());
        self.0.lock().unwrap().insert(key, value.to_owned());
        Ok(())
    }

    async fn update_all(&self, feature: &str, value: &str) -> laravel::Result<()> {
        for ((name, _), stored) in self.0.lock().unwrap().iter_mut() {
            if name == feature {
                value.clone_into(stored);
            }
        }
        Ok(())
    }

    async fn forget(&self, feature: &str, scope: &ScopeKey) -> laravel::Result<()> {
        self.0.lock().unwrap().remove(&(feature.to_owned(), scope.clone()));
        Ok(())
    }

    async fn purge(&self, features: &[&str]) -> laravel::Result<()> {
        self.0
            .lock()
            .unwrap()
            .retain(|(name, _), _| !features.contains(&name.as_str()));
        Ok(())
    }

    async fn stored_names(&self) -> laravel::Result<Vec<String>> {
        let rows = self.0.lock().unwrap();
        Ok(rows.keys().map(|(name, _)| name.clone()).collect())
    }
}

fn create_with_a_remote_store() -> Application {
    configure(panel(plugin()))
        .with_env("FEATURE_STORE", "remote")
        .with_services(|app| {
            let remote = RemoteStore::default();
            app.instance(remote.clone());
            app.features().extend("remote", move |_app| {
                let store = remote.clone();
                async move { Ok(store) }
            });
        })
        .create()
}

#[laravel::test(app = create_with_a_remote_store)]
async fn a_store_that_lists_no_values_still_turns_a_flag_on(app: Application) -> laravel::Result<()> {
    let remote = laravel::resolve::<RemoteStore>().await?;
    let (grace, ada) = (grace().await?, ada().await?);
    let list = app.halogen().index::<FlagPage>().acting_as(&grace).await;
    list.assert_ok().assert_see("list who has a flag");
    list.assert_halogen()
        .equals("records.data.0.state", "unknown")
        .equals("records.data.0.on", json!(null));
    assert!(holders(&app, "/admin/feature-flags/beta", &grace).await.is_empty());

    app.halogen()
        .call_action::<FlagPage, TurnOnFor<Member>>("beta", picked(format!("0|{}", ada.id)))
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(remote.value("beta", ada.feature_key()).as_deref(), Some("true"));
    app.halogen()
        .call_action::<FlagPage, TurnOffStored<Member>>("beta", ())
        .acting_as(&grace)
        .await
        .assert_redirect();
    assert_eq!(remote.value("beta", ada.feature_key()).as_deref(), Some("false"));
    Ok(())
}

#[laravel::test(app = create_in_memory)]
async fn values_in_memory_are_not_changed(app: Application) -> laravel::Result<()> {
    let grace = grace().await?;
    let page = app.halogen().show::<FlagPage>("read_only").acting_as(&grace).await;
    page.assert_ok().assert_see("are in memory");
    page.assert_halogen()
        .resource::<FlagPage>()
        .assert_header_action_hidden::<TurnOn<Member>>();
    app.halogen()
        .call_action::<FlagPage, TurnOn<Member>>("read_only", ())
        .acting_as(&grace)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create_without_the_table)]
async fn a_missing_table_is_told_of(app: Application) -> laravel::Result<()> {
    let grace = grace().await?;

    let list = app.halogen().index::<FlagPage>().acting_as(&grace).await;
    list.assert_ok().assert_see("no [flags] table");
    list.assert_halogen().equals("records.total", 5);
    assert!(holders(&app, "/admin/feature-flags/beta", &grace).await.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn seeing_the_flags_and_changing_them_are_asked_apart(app: Application) -> laravel::Result<()> {
    let (ada, linus) = (ada().await?, linus().await?);
    let board = member("Board Member", "board@board.example").await?;
    ada.features().activate(beta).await?;
    let id = id_of("beta", &key(&ada)).await?;

    app.halogen()
        .show::<FlagPage>("beta")
        .acting_as(&board)
        .await
        .assert_ok()
        .assert_halogen()
        .resource::<FlagPage>()
        .assert_header_action_hidden::<TurnOnFor<Member>>()
        .assert_header_action_hidden::<TurnOffStored<Member>>();
    for url in [
        "/admin/feature-flags",
        "/admin/feature-flags/beta",
        "/admin/feature-flag-values",
    ] {
        app.get(url).acting_as(&linus).await.assert_forbidden();
    }
    for user in [&board, &linus] {
        app.halogen()
            .call_action::<FlagPage, TurnOffStored<Member>>("beta", ())
            .acting_as(user)
            .await
            .assert_forbidden();
        app.halogen()
            .call_action::<ValueTable, ForgetValue<Member>>(id, ())
            .acting_as(user)
            .await
            .assert_forbidden();
    }
    assert_eq!(stored("beta").await?, values([(key(&ada), "true")]));
    Ok(())
}

#[laravel::test(app = create_in_vietnamese)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("Feature flags"), words()["Feature flags"]);
        Ok::<_, laravel::Error>(())
    })
    .await?;
    let grace = grace().await?;
    let list = app.halogen().index::<FlagPage>().acting_as(&grace).await;
    list.assert_ok()
        .assert_see("Chưa được kiểm tra")
        .assert_see("Toàn ứng dụng");
    Ok(())
}

fn words() -> BTreeMap<String, String> {
    serde_json::from_str(include_str!("../lang/vi.json")).expect("the words")
}
