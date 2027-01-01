//! The Permissions plugin conforms to the panel's plugin contract, and in an application of its own a newsroom's
//! members hold roles that grant the panel's abilities by their names: a super admin holds every ability and still
//! meets the policies, a member passes only what their roles grant and what the policies allow beside it, the roles form grants only what its editor
//! holds and keeps the rest, the Roles actions give only the roles whose abilities their editor holds, and each panel
//! and each publication keeps its own roles. The tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::sync::{Arc, Mutex};

use halogen::events::{ActionChange, ActionRan, BulkActionRan, RecordUpdated};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_plugin_conforms, assert_plugin_conforms_in, plugin_app};
use halogen::{HasTenants, NavigationItem, Panel, PanelId, PanelUser, Tenant, ability, any_user};
use halogen_permissions::spatie_permission::{
    GrantModel, Identifier, PermissionRegistrar, Registrar, Role, RoleModel, Subject, TeamRole,
};
use halogen_permissions::{CheckUser, Permissions};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db;
use laravel::event;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::lang;
use laravel::model::model;
use laravel::testing::prelude::*;
use serde_json::json;

laravel::db::migrations!(fn tables = "tests/migrations");

/// A member of the newsroom, who signs in to its panel.
#[model(morph = "member")]
pub struct Member {
    pub id: i64,
    pub name: String,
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

/// A post, which its author alone edits and nobody deletes once it is published, whatever a role grants.
#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub author_id: i64,
    pub published: bool,
}

pub struct PostPolicy;

impl PostPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn view(_member: &Member, _post: &Post) -> bool {
        true
    }

    pub fn create(_member: &Member) -> bool {
        true
    }

    pub fn update(member: &Member, post: &Post) -> bool {
        post.author_id == member.id
    }

    pub fn delete(_member: &Member, post: &Post) -> bool {
        !post.published
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, user = Member, without_tenant_scope)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

/// The newsroom's members, whose policy lets through whom the roles let through.
/// Who enters a publication's newsroom: every member, by a named rule, which the panel checks before it knows the
/// publication.
pub struct NewsroomPolicy;

impl NewsroomPolicy {
    pub fn enter(_member: &Member) -> bool {
        true
    }
}

pub struct MemberPolicy;

impl MemberPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn view(_member: &Member, _other: &Member) -> bool {
        true
    }

    pub fn create(_member: &Member) -> bool {
        true
    }

    pub fn update(_member: &Member, _other: &Member) -> bool {
        true
    }

    pub fn delete(_member: &Member, _other: &Member) -> bool {
        true
    }
}

#[halogen::resource(model = Member, policy = MemberPolicy, user = Member, without_tenant_scope)]
impl halogen::ResourceHooks for MemberResource {
    fn form(form: Form<Member>) -> Form<Member> {
        form.components((TextInput::new(Member::name).required(),))
    }

    fn table(table: Table<Member>) -> Table<Member> {
        table.columns((TextColumn::new(Member::name),))
    }
}

/// A publication of the newsroom, whose members keep roles of its own.
#[model(route_key = "slug")]
pub struct Publication {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Publication> for Member {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Publication::query().get().await
    }

    async fn can_access_tenant(&self, _publication: &Publication) -> laravel::Result<bool> {
        Ok(true)
    }
}

/// The members' portal, a second panel of the same members.
pub struct Portal;

impl PanelId for Portal {
    const ID: &'static str = "portal";
}

fn newsroom() -> Panel<Member> {
    Panel::new(any_user::<Member>)
        .renderer::<React>()
        .plugin::<Permissions>()
        .resource::<PostResource>()
        .resource::<MemberResource>()
}

fn configure<U: PanelUser>(panel: Panel<U>) -> ApplicationBuilder {
    on_database(panel, "")
}

/// The application of `panel` with Spatie's teams, whose migration gives the tables team columns. Its tests take copies
/// of a database of their own, since `refresh_database` reuses a copy across the tests of one database, and a copy with
/// team columns fails a test without teams, and the other way round.
fn configure_with_teams(panel: Panel<Member>) -> ApplicationBuilder {
    on_database(panel, "_teams").with_env("PERMISSION_TEAMS", "true")
}

/// The application of `panel` on SQLite in memory, or on the database that `DATABASE_URL` names, with `suffix` after
/// its name.
fn on_database<U: PanelUser>(panel: Panel<U>, suffix: &str) -> ApplicationBuilder {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(tables());
    match std::env::var("DATABASE_URL") {
        Ok(url) if url.contains(":memory:") => app,
        Ok(url) => {
            let (database, options) = url
                .split_once('?')
                .map_or((url.as_str(), None), |(database, options)| (database, Some(options)));
            let named = match options {
                Some(options) => format!("{database}{suffix}?{options}"),
                None => format!("{database}{suffix}"),
            };
            app.with_env("DATABASE_URL", named)
        }
        Err(_) => app,
    }
}

fn create() -> Application {
    configure(newsroom()).create()
}

/// The newsroom beside the members' portal, each with its own roles.
fn create_with_portal() -> Application {
    let portal = Panel::new(any_user::<Member>)
        .id::<Portal>()
        .path("/portal")
        .renderer::<React>()
        .plugin::<Permissions>()
        .resource::<PostResource>();
    configure(newsroom())
        .with_providers(|providers| {
            providers.add(portal);
        })
        .create()
}

/// Each publication's newsroom under `/admin/{publication}`, whose roles are Spatie's teams.
fn create_with_tenants() -> Application {
    let panel = Panel::new(ability!(NewsroomPolicy::enter))
        .renderer::<React>()
        .tenant::<Publication>()
        .plugin::<Permissions<TeamRole>>()
        .resource::<PostResource>()
        .resource::<MemberResource>();
    configure_with_teams(panel).create()
}

fn create_for_the_check() -> Application {
    configure(
        Panel::new(any_user::<CheckUser>)
            .renderer::<React>()
            .plugin::<Permissions>(),
    )
    .create()
}

fn create_with_wildcards() -> Application {
    configure(newsroom()).with_env("PERMISSION_WILDCARD", "true").create()
}

fn create_with_team_roles_and_no_tenants() -> Application {
    let panel = Panel::new(any_user::<Member>)
        .renderer::<React>()
        .plugin::<Permissions<TeamRole>>()
        .resource::<MemberResource>();
    configure(panel).create()
}

fn create_with_teams_and_no_tenants() -> Application {
    configure_with_teams(newsroom()).create()
}

async fn member(name: &str) -> laravel::Result<Member> {
    Member::create().name(name).await
}

async fn post(title: &str, author: &Member) -> laravel::Result<Post> {
    Post::create().title(title).author_id(author.id).published(false).await
}

/// The role `name` of the newsroom's guard, which grants `abilities`.
async fn role(name: &str, abilities: &[&str]) -> laravel::Result<Role> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let role = registrar.create_role(name, "admin", None).await?;
    for ability in abilities {
        registrar.find_or_create_permission(ability, "admin").await?;
    }
    registrar
        .role(&role)
        .await?
        .give_permissions_to(abilities.iter().map(|ability| Identifier::Name((*ability).to_owned())))
        .await?;
    Ok(role)
}

async fn give(member: &Member, role: &Role) -> laravel::Result<()> {
    laravel::resolve::<PermissionRegistrar>()
        .await?
        .user(Subject::new("member", member.id, role.grant_guard()))?
        .assign_role(role.identifier())
        .await
}

async fn roles_of(member: &Member) -> laravel::Result<Vec<String>> {
    laravel::resolve::<PermissionRegistrar>()
        .await?
        .user(Subject::new("member", member.id, "admin"))?
        .get_role_names()
        .await
}

async fn abilities_of(role: &Role) -> laravel::Result<Vec<String>> {
    let mut names: Vec<String> = laravel::resolve::<PermissionRegistrar>()
        .await?
        .role(role)
        .await?
        .permissions()
        .await?
        .iter()
        .map(|ability| ability.grant_name().to_owned())
        .collect();
    names.sort();
    Ok(names)
}

/// Ada, the newsroom's super admin.
async fn ada() -> laravel::Result<Member> {
    let ada = member("Ada").await?;
    give(&ada, &role("super-admin", &[]).await?).await?;
    Ok(ada)
}

/// Bao, an editor who manages roles and members and lists and edits posts.
async fn bao() -> laravel::Result<Member> {
    let bao = member("Bao").await?;
    let editors = role(
        "editors",
        &[
            "RolePolicy::view_any",
            "RolePolicy::view",
            "RolePolicy::create",
            "RolePolicy::update",
            "RolePolicy::delete",
            "MemberPolicy::view_any",
            "MemberPolicy::view",
            "MemberPolicy::update",
            "PostPolicy::view_any",
            "PostPolicy::view",
            "PostPolicy::update",
        ],
    )
    .await?;
    give(&bao, &editors).await?;
    Ok(bao)
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<CheckUser, React>(Permissions::new());
    assert_plugin_conforms::<CheckUser, React>(
        Permissions::new()
            .super_admin("Editor-in-chief")
            .navigation_group("Staff"),
    );
}

#[laravel::test(app = create_for_the_check)]
async fn the_check_user_opens_the_panel_without_the_roles_page(app: Application) {
    let user = CheckUser::default();
    app.get("/admin").acting_as(&user).await.assert_ok();
    app.get("/admin/roles").acting_as(&user).await.assert_forbidden();
}

#[test]
fn the_plugin_conforms_in_a_panel_with_tenants() {
    let panel = Panel::new(any_user::<Member>)
        .tenant::<Publication>()
        .plugin::<Permissions<TeamRole>>();
    assert_plugin_conforms_in::<Permissions<TeamRole>, React, _, _>(panel);
}

#[laravel::test(app = create)]
async fn a_role_editor_cannot_grant_an_ability_they_lack(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let writers = role("writers", &["PostPolicy::view_any"]).await?;

    app.patch(format!("/admin/roles/{}", writers.id))
        .header("if-match", "*")
        .json(json!({ "name": "writers", "abilities": ["PostPolicy::view_any", "PostPolicy::delete"] }))
        .acting_as(&bao)
        .await
        .assert_invalid(&["abilities"]);
    assert_eq!(abilities_of(&writers).await?, ["PostPolicy::view_any"]);

    app.patch(format!("/admin/roles/{}", writers.id))
        .header("if-match", "*")
        .json(json!({ "name": "writers", "abilities": ["PostPolicy::view_any", "PostPolicy::update"] }))
        .acting_as(&bao)
        .await
        .assert_redirect();
    assert_eq!(
        abilities_of(&writers).await?,
        ["PostPolicy::update", "PostPolicy::view_any"]
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_editor_cannot_give_a_role_that_holds_an_ability_they_lack(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let cleo = member("Cleo").await?;
    let publishers = role("publishers", &["PostPolicy::view_any", "PostPolicy::delete"]).await?;
    let readers = role("readers", &["PostPolicy::view_any"]).await?;

    app.post(format!("/admin/members/{}/actions/assign-roles", cleo.id))
        .json(json!({ "give": [publishers.id], "take": [] }))
        .acting_as(&bao)
        .await
        .assert_invalid(&["give"]);
    app.post("/admin/members/bulk-actions/assign-roles-in-bulk")
        .json(json!({ "keys": [cleo.id.to_string()], "input": { "give": [publishers.id], "take": [] } }))
        .acting_as(&bao)
        .await
        .assert_redirect();
    assert!(roles_of(&cleo).await?.is_empty());

    app.post(format!("/admin/members/{}/actions/assign-roles", cleo.id))
        .json(json!({ "give": [readers.id], "take": [] }))
        .acting_as(&bao)
        .await
        .assert_redirect();
    assert_eq!(roles_of(&cleo).await?, ["readers"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_role_editor_cannot_delete_a_role_that_holds_an_ability_they_lack(app: Application) -> laravel::Result<()> {
    let (ada, bao) = (ada().await?, bao().await?);
    let publishers = role("publishers", &["PostPolicy::view_any", "PostPolicy::delete"]).await?;
    let readers = role("readers", &["PostPolicy::view_any"]).await?;
    let retired = role("retired", &["PostPolicy::archive"]).await?;
    let delete = |role: &Role, editor: &Member| {
        app.post(format!("/admin/roles/{}/actions/delete", role.id))
            .json(json!({}))
            .acting_as(editor)
    };

    delete(&publishers, &bao)
        .await
        .assert_forbidden()
        .assert_see("You can't delete the publishers role: you don't hold each of its abilities.");
    app.post("/admin/roles/bulk-actions/delete")
        .json(json!({ "keys": [publishers.id.to_string(), readers.id.to_string()] }))
        .acting_as(&bao)
        .await
        .assert_redirect();
    let left = Role::query().order_by(Role::name).pluck(Role::name).await?;
    assert_eq!(left, ["editors", "publishers", "retired", "super-admin"]);

    for role in [&publishers, &retired] {
        delete(role, &ada).await.assert_redirect();
    }
    assert_eq!(Role::query().count().await?, 2);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_super_admin_role_keeps_its_last_holder(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let super_admin = Role::query()
        .filter(Role::name.eq("super-admin"))
        .first_or_fail()
        .await?;

    app.post(format!("/admin/members/{}/actions/assign-roles", ada.id))
        .json(json!({ "give": [], "take": [super_admin.id] }))
        .acting_as(&ada)
        .await
        .assert_invalid(&["take"]);
    app.post("/admin/members/bulk-actions/assign-roles-in-bulk")
        .json(json!({ "keys": [ada.id.to_string()], "input": { "give": [], "take": [super_admin.id] } }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    assert_eq!(roles_of(&ada).await?, ["super-admin"]);

    // Once Cleo holds it too, Ada may hand it over.
    let cleo = member("Cleo").await?;
    give(&cleo, &super_admin).await?;
    app.post(format!("/admin/members/{}/actions/assign-roles", ada.id))
        .json(json!({ "give": [], "take": [super_admin.id] }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    assert!(roles_of(&ada).await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_super_admin_holds_every_ability_and_still_meets_the_policy(app: Application) -> laravel::Result<()> {
    // Ada's role stores no ability, as no role stores one that a release adds.
    let ada = ada().await?;
    for page in [
        "/admin/posts",
        "/admin/posts/create",
        "/admin/members",
        "/admin/roles",
        "/admin/roles/create",
    ] {
        app.get(page).acting_as(&ada).await.assert_ok();
    }

    let draft = post("Draft", &ada).await?;
    let published = Post::create()
        .title("Published")
        .author_id(ada.id)
        .published(true)
        .await?;
    app.post(format!("/admin/posts/{}/actions/delete", published.id))
        .json(json!({}))
        .acting_as(&ada)
        .await
        .assert_forbidden();
    app.post(format!("/admin/posts/{}/actions/delete", draft.id))
        .json(json!({}))
        .acting_as(&ada)
        .await
        .assert_redirect();
    let left: Vec<i64> = Post::query().get().await?.iter().map(|post| post.id).collect();
    assert_eq!(left, [published.id]);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_ability_that_no_role_holds_is_denied(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let cleo = member("Cleo").await?;
    app.get("/admin/posts").acting_as(&bao).await.assert_ok();
    app.get("/admin/posts/create").acting_as(&bao).await.assert_forbidden();
    // Cleo holds no role, so the panel lets her through nowhere that it names.
    app.get("/admin/posts").acting_as(&cleo).await.assert_forbidden();
    app.get("/admin/roles").acting_as(&cleo).await.assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_granted_ability_still_meets_the_policy(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let ada = ada().await?;
    let own = post("Bao's notes", &bao).await?;
    let other = post("Ada's column", &ada).await?;

    app.get(format!("/admin/posts/{}/edit", own.id))
        .acting_as(&bao)
        .await
        .assert_ok();
    app.get(format!("/admin/posts/{}/edit", other.id))
        .acting_as(&bao)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn the_grants_are_read_once_per_request(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let bao = bao().await?;
    let reads = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&reads);
    db::listen(move |query| {
        if query.sql.contains("model_has_roles") || query.sql.contains("role_has_permissions") {
            kept.lock().unwrap().push(query.sql.clone());
        }
    });
    let taken = || std::mem::take(&mut *reads.lock().unwrap());
    for title in ["One", "Two", "Three", "Four"] {
        post(title, &bao).await?;
    }
    taken();

    app.get("/admin/posts").acting_as(&bao).await.assert_ok();
    let read = taken();
    assert_eq!(
        read.len(),
        2,
        "every post's checks answer from one read of the roles and one of what they hold: {read:#?}"
    );
    app.get("/admin/posts").acting_as(&ada).await.assert_ok();
    let read = taken();
    assert_eq!(read.len(), 1, "a super admin's checks read the roles alone: {read:#?}");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_grant_takes_effect_on_the_next_request(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let bao = bao().await?;
    let editors = Role::query().filter(Role::name.eq("editors")).first_or_fail().await?;
    let mut abilities = abilities_of(&editors).await?;
    app.get("/admin/posts/create").acting_as(&bao).await.assert_forbidden();

    abilities.push("PostPolicy::create".to_owned());
    app.patch(format!("/admin/roles/{}", editors.id))
        .header("if-match", "*")
        .json(json!({ "name": "editors", "abilities": abilities }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    app.get("/admin/posts/create").acting_as(&bao).await.assert_ok();

    abilities.retain(|name| name != "PostPolicy::create");
    app.patch(format!("/admin/roles/{}", editors.id))
        .header("if-match", "*")
        .json(json!({ "name": "editors", "abilities": abilities }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    app.get("/admin/posts/create").acting_as(&bao).await.assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn the_activity_log_records_who_changed_a_roles_grants(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let writers = role("writers", &["PostPolicy::view_any"]).await?;
    let events = event::fake();
    app.patch(format!("/admin/roles/{}", writers.id))
        .header("if-match", "*")
        .json(json!({ "name": "writers", "abilities": ["PostPolicy::view_any", "PostPolicy::create"] }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    let updated = events.dispatched::<RecordUpdated>();
    assert_eq!(updated.len(), 1);
    assert_eq!(
        (updated[0].key.clone(), updated[0].actor.clone()),
        (json!(writers.id), json!(ada.id))
    );
    let change = updated[0].change("abilities").expect("the grants changed");
    assert_eq!(change.old, json!(["PostPolicy::view_any"]));
    assert_eq!(change.new, json!(["PostPolicy::create", "PostPolicy::view_any"]));
    Ok(())
}

#[laravel::test(app = create)]
async fn the_matrix_groups_the_panels_abilities_under_their_labels(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let writers = role("writers", &[]).await?;
    let options = app
        .get(format!("/admin/roles/fields/abilities/options?record={}", writers.id))
        .acting_as(&bao)
        .await
        .assert_ok()
        .json();

    let groups = options["optionGroups"].as_array().expect("the options are grouped");
    let labels: Vec<&str> = groups.iter().filter_map(|group| group["label"].as_str()).collect();
    assert_eq!(labels, ["Posts", "Members", "Roles"]);
    assert_eq!(
        groups[0]["options"][0],
        json!({ "value": "PostPolicy::view_any", "label": "List", "description": "PostPolicy::view_any" })
    );
    let posts: Vec<&str> = groups[0]["options"]
        .as_array()
        .expect("the posts' abilities")
        .iter()
        .filter_map(|option| option["value"].as_str())
        .collect();
    assert_eq!(
        posts,
        [
            "PostPolicy::view_any",
            "PostPolicy::create",
            "PostPolicy::view",
            "PostPolicy::update",
            "PostPolicy::delete"
        ]
    );
    // Bao grants only what his own role holds.
    let disabled = options["disabledOptions"]
        .as_array()
        .expect("the abilities that Bao lacks");
    assert!(disabled.contains(&json!("PostPolicy::delete")));
    assert!(!disabled.contains(&json!("PostPolicy::update")));
    Ok(())
}

/// The newsroom with a link in its sidebar for whom the posts' policy lets write.
fn create_with_a_link() -> Application {
    let link = NavigationItem::new("New post")
        .url("/admin/posts/create")
        .visible_for(ability!(PostPolicy::create));
    configure(newsroom().navigation_item(link)).create()
}

#[laravel::test(app = create_with_a_link)]
async fn an_ability_of_another_policy_names_what_it_is_about(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let options = app
        .get("/admin/roles/fields/abilities/options")
        .acting_as(&bao)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        options["optionGroups"][0]["options"],
        json!([{ "value": "PostPolicy::create", "label": "Create posts", "description": "PostPolicy::create" }])
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn names_that_the_panel_no_longer_checks_show_apart_and_can_be_removed(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let writers = role("writers", &["PostPolicy::view_any", "ArchivePolicy::restore"]).await?;
    let options = app
        .get(format!("/admin/roles/fields/abilities/options?record={}", writers.id))
        .acting_as(&bao)
        .await
        .assert_ok()
        .json();
    let groups = options["optionGroups"].as_array().expect("the options are grouped");
    let last = groups.last().expect("a group of the stale names");
    assert_eq!(last["label"], "No longer checked");
    assert_eq!(
        last["options"],
        json!([{
            "value": "ArchivePolicy::restore",
            "label": "Restore archive",
            "description": "ArchivePolicy::restore"
        }])
    );

    app.patch(format!("/admin/roles/{}", writers.id))
        .header("if-match", "*")
        .json(json!({ "name": "writers", "abilities": ["PostPolicy::view_any"] }))
        .acting_as(&bao)
        .await
        .assert_redirect();
    assert_eq!(abilities_of(&writers).await?, ["PostPolicy::view_any"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_keeps_the_grants_that_the_editor_does_not_hold(app: Application) -> laravel::Result<()> {
    let bao = bao().await?;
    let publishers = role("publishers", &["PostPolicy::view_any", "PostPolicy::delete"]).await?;

    // Bao renames the role and leaves the delete that he can't grant out of what he sends.
    app.patch(format!("/admin/roles/{}", publishers.id))
        .header("if-match", "*")
        .json(json!({ "name": "desk", "abilities": [] }))
        .acting_as(&bao)
        .await
        .assert_redirect();
    assert_eq!(abilities_of(&publishers).await?, ["PostPolicy::delete"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn only_a_super_admin_gives_or_edits_the_super_admin_role(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let bao = bao().await?;
    let cleo = member("Cleo").await?;
    let super_admin = Role::query()
        .filter(Role::name.eq("super-admin"))
        .first_or_fail()
        .await?;

    app.get(format!("/admin/roles/{}/edit", super_admin.id))
        .acting_as(&bao)
        .await
        .assert_forbidden();
    app.post(format!("/admin/members/{}/actions/assign-roles", cleo.id))
        .json(json!({ "give": [super_admin.id], "take": [] }))
        .acting_as(&bao)
        .await
        .assert_invalid(&["give"]);

    app.get(format!("/admin/roles/{}/edit", super_admin.id))
        .acting_as(&ada)
        .await
        .assert_ok();
    app.post(format!("/admin/members/{}/actions/assign-roles", cleo.id))
        .json(json!({ "give": [super_admin.id], "take": [] }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    assert_eq!(roles_of(&cleo).await?, ["super-admin"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn nobody_renames_or_deletes_the_super_admin_role(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let super_admin = Role::query()
        .filter(Role::name.eq("super-admin"))
        .first_or_fail()
        .await?;

    app.patch(format!("/admin/roles/{}", super_admin.id))
        .header("if-match", "*")
        .json(json!({ "name": "owners", "abilities": [] }))
        .acting_as(&ada)
        .await
        .assert_invalid(&["name"]);
    app.post(format!("/admin/roles/{}/actions/delete", super_admin.id))
        .json(json!({}))
        .acting_as(&ada)
        .await
        .assert_forbidden();
    // Nor does another role take its name.
    app.post("/admin/roles")
        .json(json!({ "name": "super-admin", "abilities": [] }))
        .acting_as(&ada)
        .await
        .assert_invalid(&["name"]);
    assert_eq!(Role::query().filter(Role::name.eq("super-admin")).count().await?, 1);
    Ok(())
}

#[laravel::test(app = create_with_portal)]
async fn each_panel_keeps_its_roles_under_its_own_guard(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    app.post("/admin/roles")
        .json(json!({ "name": "editors", "abilities": [] }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    let editors = Role::query().filter(Role::name.eq("editors")).first_or_fail().await?;
    assert_eq!(editors.guard_name, "admin");

    // Ada is the newsroom's super admin, not the portal's.
    app.get("/portal/roles").acting_as(&ada).await.assert_forbidden();
    let portal = laravel::resolve::<PermissionRegistrar>()
        .await?
        .create_role("super-admin", "portal", None)
        .await?;
    give(&ada, &portal).await?;
    app.get("/portal/roles")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([portal.id]);
    Ok(())
}

/// The publications `first` and `second`, with Ada the super admin of each.
async fn publications() -> laravel::Result<(Publication, Publication, Member)> {
    let first = Publication::create().slug("first").name("First").await?;
    let second = Publication::create().slug("second").name("Second").await?;
    let ada = member("Ada").await?;
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let super_admin = registrar.create_role("super-admin", "admin", None).await?;
    for publication in [&first, &second] {
        registrar
            .user(Subject::new("member", ada.id, "admin").for_team(publication.id))?
            .assign_role(super_admin.identifier())
            .await?;
    }
    Ok((first, second, ada))
}

#[laravel::test(app = create_with_tenants)]
async fn a_check_outside_a_tenant_is_the_policys_and_a_tenants_are_the_roles(app: Application) -> laravel::Result<()> {
    let (first, _, ada) = publications().await?;
    let cam = member("Cam").await?;

    app.get(format!("/admin/{}/posts", first.slug))
        .acting_as(&ada)
        .await
        .assert_ok();
    // Cam holds no role, so the newsroom lets him in by its policy, and the publication's posts refuse him.
    app.get(format!("/admin/{}/posts", first.slug))
        .acting_as(&cam)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create_with_tenants)]
async fn the_roles_page_sorts_by_an_index_under_teams(app: Application) -> laravel::Result<()> {
    let command = app.command("halogen:doctor --json").await;
    let report: serde_json::Value = serde_json::from_str(command.output())?;
    let findings = report["panels"].to_string();
    assert!(!findings.contains("roles.name"), "{findings}");
    Ok(())
}

#[laravel::test(app = create_with_tenants)]
async fn a_role_belongs_to_its_tenant(app: Application) -> laravel::Result<()> {
    let (first, second, ada) = publications().await?;
    app.post("/admin/first/roles")
        .json(json!({ "name": "editors", "abilities": [] }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    let editors = TeamRole::query()
        .filter(TeamRole::name.eq("editors"))
        .first_or_fail()
        .await?;
    assert_eq!(editors.team_id, Some(first.id));

    app.get("/admin/second/roles")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_can_not_see_table_records([editors.id]);
    app.get(format!("/admin/{}/roles/{}/edit", second.slug, editors.id))
        .acting_as(&ada)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = create_with_tenants)]
async fn a_global_role_is_read_only_to_a_tenants_admin(app: Application) -> laravel::Result<()> {
    let (first, _, ada) = publications().await?;
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let contributors = registrar.create_role("contributors", "admin", None).await?;
    let admins = registrar
        .create_role("admins", "admin", Some(&first.id.to_string()))
        .await?;
    for ability in [
        "RolePolicy::view_any",
        "RolePolicy::view",
        "RolePolicy::update",
        "RolePolicy::delete",
    ] {
        registrar.find_or_create_permission(ability, "admin").await?;
    }
    registrar
        .role(&admins)
        .await?
        .give_permissions_to(
            [
                "RolePolicy::view_any",
                "RolePolicy::view",
                "RolePolicy::update",
                "RolePolicy::delete",
            ]
            .map(|name| Identifier::Name(name.to_owned())),
        )
        .await?;
    let bao = member("Bao").await?;
    registrar
        .user(Subject::new("member", bao.id, "admin").for_team(first.id))?
        .assign_role(admins.identifier())
        .await?;

    app.get("/admin/first/roles")
        .acting_as(&bao)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_can_see_table_records([contributors.id, admins.id]);
    app.get(format!("/admin/first/roles/{}/edit", contributors.id))
        .acting_as(&bao)
        .await
        .assert_forbidden();
    app.post(format!("/admin/first/roles/{}/actions/delete", contributors.id))
        .json(json!({}))
        .acting_as(&bao)
        .await
        .assert_forbidden();
    app.get(format!("/admin/first/roles/{}/edit", contributors.id))
        .acting_as(&ada)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = create_with_wildcards)]
#[should_panic(expected = "Spatie's wildcards stay off: unset PERMISSION_WILDCARD")]
async fn the_boot_fails_with_spaties_wildcards_on(_app: Application) {
    unreachable!("the application boots before the test");
}

#[laravel::test(app = create_with_team_roles_and_no_tenants)]
#[should_panic(
    expected = "takes `Permissions::teams()` when it has tenants, and `Permissions::new()` when it has none"
)]
async fn the_boot_fails_with_a_role_model_that_the_panels_tenants_dont_match(_app: Application) {
    unreachable!("the application boots before the test");
}

#[laravel::test(app = create_with_teams_and_no_tenants)]
#[should_panic(expected = "give the panel tenants, or unset PERMISSION_TEAMS")]
async fn the_boot_fails_with_teams_in_a_panel_without_tenants(_app: Application) {
    unreachable!("the application boots before the test");
}

#[laravel::test(app = create)]
async fn the_roles_column_lists_a_users_roles(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let cleo = member("Cleo").await?;
    give(&cleo, &role("writers", &[]).await?).await?;
    give(&cleo, &role("copy desk", &[]).await?).await?;
    app.get("/admin/members")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.roles", "super-admin")
        .equals("records.data.1.roles", "copy desk, writers");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_roles_filter_keeps_the_users_of_the_chosen_roles(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let writers = role("writers", &[]).await?;
    let cleo = member("Cleo").await?;
    let dung = member("Dung").await?;
    give(&cleo, &writers).await?;
    app.get(format!("/admin/members?filter[roles][]={}", writers.id))
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([cleo.id])
        .assert_can_not_see_table_records([dung.id, ada.id]);
    app.get("/admin/members/filters/roles/options?search=writ")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_exact_json(json!([{ "value": writers.id.to_string(), "label": "writers" }]));
    Ok(())
}

#[laravel::test(app = create)]
async fn the_roles_actions_record_who_gave_whom_which_role(app: Application) -> laravel::Result<()> {
    let ada = ada().await?;
    let writers = role("writers", &[]).await?;
    let cleo = member("Cleo").await?;
    let dung = member("Dung").await?;
    let events = event::fake();

    app.post(format!("/admin/members/{}/actions/assign-roles", cleo.id))
        .json(json!({ "give": [writers.id], "take": [] }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    let ran = events.dispatched::<ActionRan>();
    assert_eq!(ran.len(), 1);
    assert_eq!(ran[0].key, json!(cleo.id));
    assert_eq!(ran[0].actor, json!(ada.id));
    assert_eq!(
        ran[0].action_changes,
        [ActionChange::new("roles", "Roles", json!([]), json!(["writers"]))]
    );

    app.post("/admin/members/bulk-actions/assign-roles-in-bulk")
        .json(json!({
            "keys": [cleo.id.to_string(), dung.id.to_string()],
            "input": { "give": [], "take": [writers.id] },
        }))
        .acting_as(&ada)
        .await
        .assert_redirect();
    let ran = events.dispatched::<BulkActionRan>();
    let changes: Vec<&[ActionChange]> = ran.iter().map(|event| event.action_changes.as_slice()).collect();
    assert_eq!(
        changes,
        [
            [ActionChange::new("roles", "Roles", json!(["writers"]), json!([]))].as_slice(),
            [].as_slice(),
        ]
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("roles"), "vai trò");
        Ok(())
    })
    .await
}
