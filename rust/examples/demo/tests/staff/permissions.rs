//! The Permissions plugin's roles: one for each persona, which each member holds in every title, and the
//! editor-in-chief's, who narrows a persona's role on the Roles page of the Administration desk and gives and takes
//! roles with the Roles actions of the Staff list. A role starts with every ability that the panel checks, and the
//! policies still read the persona, so the Access page answers as the policies do until the editor-in-chief narrows it.

use std::collections::BTreeMap;

use app::admin::pages::AccessPage;
use app::admin::permissions::{self, EDITOR_IN_CHIEF};
use app::admin::resources::StaffResource;
use app::models::{ActivityEntry, Role, User};
use halogen::testing::prelude::*;
use halogen_permissions::spatie_permission::{GrantModel, Registrar, RoleModel, Subject, TeamRole};
use halogen_permissions::{AssignRoles, AssignRolesInBulk};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{Masthead, anvil, forge, staff};

/// An admin who holds the editor-in-chief's role in every title.
async fn editor_in_chief() -> laravel::Result<User> {
    let admin = staff(Role::Admin).await?;
    permissions::appoint_editor_in_chief(&admin).await?;
    Ok(admin)
}

async fn role(name: &str) -> laravel::Result<TeamRole> {
    TeamRole::query().filter(TeamRole::name.eq(name)).first_or_fail().await
}

/// The names of the roles that `member` holds in the title whose key is `title`.
async fn roles_of(member: &User, title: i64) -> laravel::Result<Vec<String>> {
    let mut names = laravel::resolve::<Registrar<TeamRole>>()
        .await?
        .user(Subject::for_model(member, "admin").for_team(title))?
        .get_role_names()
        .await?;
    names.sort();
    Ok(names)
}

async fn granted(role: &TeamRole) -> laravel::Result<Vec<String>> {
    let abilities = laravel::resolve::<Registrar<TeamRole>>()
        .await?
        .role(role)
        .await?
        .permissions()
        .await?;
    Ok(abilities
        .iter()
        .map(|ability| ability.grant_name().to_owned())
        .collect())
}

#[laravel::test]
async fn each_member_holds_their_personas_role_in_every_title(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let writer = staff(Role::Author).await?;
    // A title that opens later gives the staff their roles in it, whichever titles they work for.
    let anvil = anvil().await?;
    assert_eq!(roles_of(&writer, forge.id).await?, ["author"]);
    assert_eq!(roles_of(&writer, anvil.id).await?, ["author"]);

    // An editor-in-chief's role follows them to a title that opens after their appointment.
    let chief = editor_in_chief().await?;
    let hammer = app::models::Publication::factory().create().await?;
    assert_eq!(roles_of(&chief, hammer.id).await?, ["admin", EDITOR_IN_CHIEF]);

    // A new persona takes the place of the old one, and a role given on the Roles page stays.
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    registrar
        .user(Subject::for_model(&writer, "admin").for_team(forge.id))?
        .assign_role(role("moderator").await?.identifier())
        .await?;
    let mut writer = writer;
    update!(writer { role: Role::Editor }).await?;
    assert_eq!(roles_of(&writer, forge.id).await?, ["editor", "moderator"]);
    assert_eq!(roles_of(&writer, anvil.id).await?, ["editor"]);

    // A member who leaves holds no role.
    writer.clone().delete().await?;
    assert!(roles_of(&writer, forge.id).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn a_personas_role_starts_with_every_ability_but_the_plugins_own(_app: Application) -> laravel::Result<()> {
    forge().await?;
    staff(Role::Viewer).await?;
    let abilities = granted(&role("viewer").await?).await?;
    assert!(abilities.contains(&"PostPolicy::create".to_owned()), "{abilities:?}");
    assert!(
        abilities.contains(&"AdminPolicy::view_activity".to_owned()),
        "{abilities:?}"
    );
    assert!(
        !abilities
            .iter()
            .any(|name| name.starts_with("RolePolicy::") || name.starts_with("AssignRoles")),
        "{abilities:?}"
    );
    Ok(())
}

#[laravel::test]
async fn a_role_only_narrows_what_each_personas_policies_allow(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let chief = editor_in_chief().await?;
    let masthead = Masthead::hire().await?;
    let answers = async |member: &User| -> laravel::Result<BTreeMap<String, Value>> {
        let page = app
            .halogen()
            .tenant(&forge)
            .record_page::<AccessPage>(member.id)
            .acting_as_past_challenge(&chief)
            .await
            .assert_halogen();
        let abilities = page.prop("record.abilities").cloned().unwrap_or_default();
        Ok(serde_json::from_value::<BTreeMap<String, Value>>(abilities)?
            .into_iter()
            .filter(|(ability, _)| !ability.contains("RolePolicy::") && !ability.contains("AssignRoles"))
            .collect())
    };

    for (persona, member) in masthead.members() {
        let theirs = answers(member).await?;
        // The editor-in-chief's role holds every ability, so the policies alone answer for its holder.
        permissions::appoint_editor_in_chief(member).await?;
        assert_eq!(theirs, answers(member).await?, "{persona:?}");
    }
    Ok(())
}

#[laravel::test]
async fn the_editor_in_chief_takes_the_activity_log_from_the_viewers_for_their_next_request(
    app: Application,
) -> laravel::Result<()> {
    forge().await?;
    let chief = editor_in_chief().await?;
    let viewer = staff(Role::Viewer).await?;
    let viewers = role("viewer").await?;
    app.get("/admin/forge/activity")
        .acting_as_past_challenge(&viewer)
        .await
        .assert_ok();

    app.get("/admin/forge/roles")
        .acting_as_past_challenge(&chief)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_can_see_table_records([viewers.id]);
    app.get(format!("/admin/forge/roles/{}/edit", viewers.id))
        .acting_as_past_challenge(&chief)
        .await
        .assert_ok();
    let narrowed: Vec<String> = granted(&viewers)
        .await?
        .into_iter()
        .filter(|ability| ability != "AdminPolicy::view_activity")
        .collect();
    app.patch(format!("/admin/forge/roles/{}", viewers.id))
        .json(json!({ "name": "viewer", "abilities": narrowed }))
        .acting_as_past_challenge(&chief)
        .await
        .assert_redirect();
    assert!(
        !granted(&viewers)
            .await?
            .contains(&"AdminPolicy::view_activity".to_owned())
    );

    app.get("/admin/forge/activity")
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn only_the_editor_in_chief_opens_the_roles(app: Application) -> laravel::Result<()> {
    forge().await?;
    for persona in [Role::Admin, Role::Editor, Role::Viewer] {
        app.get("/admin/forge/roles")
            .acting_as_past_challenge(&staff(persona).await?)
            .await
            .assert_forbidden();
    }
    app.get("/admin/forge/roles")
        .acting_as_past_challenge(&editor_in_chief().await?)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_roles_actions_give_and_take_a_role_and_the_editor_in_chiefs_keeps_its_holder(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let chief = editor_in_chief().await?;
    let writer = staff(Role::Author).await?;
    let (authors, editors, editors_in_chief) = (
        role("author").await?,
        role("editor").await?,
        role(EDITOR_IN_CHIEF).await?,
    );

    app.post(format!("/admin/forge/staff/{}/actions/assign-roles", writer.id))
        .json(json!({ "give": [editors.id], "take": [authors.id] }))
        .acting_as_past_challenge(&chief)
        .await
        .assert_redirect();
    assert_eq!(roles_of(&writer, forge.id).await?, ["editor"]);
    // The activity log says who gave whom which role.
    let given = ActivityEntry::query()
        .filter(ActivityEntry::event.eq("assign-roles") & ActivityEntry::record_key.eq(writer.id.to_string()))
        .first_or_fail()
        .await?;
    assert_eq!(given.user_id, Some(chief.id));
    assert!(
        given.changes.0.iter().any(|change| change.field == "roles"),
        "{:?}",
        given.changes.0
    );

    // The Staff list shows each member's roles in the title, a filter by them, and the Roles actions.
    app.get("/admin/forge/staff")
        .acting_as_past_challenge(&chief)
        .await
        .assert_halogen()
        .resource::<StaffResource>()
        .assert_computed_column_exists("roles")
        .assert_table_filter_exists("roles")
        .assert_record_action_visible::<AssignRoles<TeamRole>>(writer.id)
        .assert_bulk_action_visible::<AssignRolesInBulk<TeamRole>>();

    // The editor-in-chief's role keeps its last holder in the title.
    app.post(format!("/admin/forge/staff/{}/actions/assign-roles", chief.id))
        .json(json!({ "give": [], "take": [editors_in_chief.id] }))
        .acting_as_past_challenge(&chief)
        .await
        .assert_invalid(&["take"]);
    assert_eq!(roles_of(&chief, forge.id).await?, ["admin", EDITOR_IN_CHIEF]);

    // Another admin gives a persona's role, whose abilities they hold, and never the editor-in-chief's.
    let admin = staff(Role::Admin).await?;
    app.post(format!("/admin/forge/staff/{}/actions/assign-roles", writer.id))
        .json(json!({ "give": [editors_in_chief.id], "take": [] }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_invalid(&["give"]);
    app.post(format!("/admin/forge/staff/{}/actions/assign-roles", writer.id))
        .json(json!({ "give": [authors.id], "take": [] }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    assert_eq!(roles_of(&writer, forge.id).await?, ["author", "editor"]);
    Ok(())
}
