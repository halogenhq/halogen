//! The magazine's side of the Permissions plugin (`halogen-permissions`, from a repository of its own): a role of the
//! plugin's for each persona, which each member of the staff holds in every title, and the editor-in-chief's, who
//! narrows what each persona's role may do on the Roles page of the Administration desk. The personas stay the `Role`
//! of each member, which the policies read, so a role only narrows what they allow.

use std::collections::BTreeSet;

use halogen::macro_support::boxed;
use halogen::{HasOptions, Panel};
use halogen_permissions::Permissions;
use halogen_permissions::spatie_permission::{
    GrantModel, Identifier, PermissionConfig, Registrar, RoleModel, Subject, TeamRole,
};
use laravel::config::Config;
use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Model, Updated};

use crate::admin::navigation::Desk;
use crate::models::{Publication, Role, User};

/// The role of the editor-in-chief, the plugin's super admin, who holds every ability and still meets the policies.
pub const EDITOR_IN_CHIEF: &str = "editor-in-chief";

/// The guard of the staff panel's roles, its ID.
const GUARD: &str = "admin";

/// The owners of the plugin's own abilities, the Roles page's and the Roles actions', which the editor-in-chief alone
/// holds.
const PLUGIN_OWNERS: [&str; 3] = ["RolePolicy", "AssignRoles", "AssignRolesInBulk"];

/// The Roles page sits in the Administration desk beside Staff, whose list gets the plugin's Roles actions, column and
/// filter. A title is a tenant, so a role belongs to a title or to the whole publisher.
pub fn permissions() -> Permissions<TeamRole> {
    Permissions::teams()
        .super_admin(EDITOR_IN_CHIEF)
        .navigation_group(Desk::Administration)
}

/// The staff panel has tenants, whose roles are Spatie's teams.
pub fn configure(config: &mut Config) {
    config.section_mut::<PermissionConfig>().teams = true;
}

/// The name of `persona`'s role: the value that `users.role` stores, as `viewer`.
pub fn role_name(persona: Role) -> String {
    match serde_json::to_value(persona) {
        Ok(serde_json::Value::String(name)) => name,
        _ => unreachable!("a role serializes as its name"),
    }
}

/// The publisher's role of each persona, which the Forge creates when one is missing: each starts with every ability
/// that the panel checks but the plugin's own, so that the editor-in-chief narrows it, and the persona's policies still
/// decide what it grants.
pub async fn persona_roles() -> laravel::Result<Vec<(Role, TeamRole)>> {
    let names: Vec<String> = Role::VALUES.iter().map(|persona| role_name(*persona)).collect();
    let existing = TeamRole::query()
        .filter(TeamRole::guard_name.eq(GUARD) & TeamRole::name.is_in(names) & TeamRole::team_id.is_null())
        .get()
        .await?;
    let mut roles = Vec::with_capacity(Role::VALUES.len());
    let mut missing = Vec::new();
    for persona in Role::VALUES {
        let name = role_name(*persona);
        match existing.iter().find(|role| role.grant_name() == name) {
            Some(role) => roles.push((*persona, role.clone())),
            None => missing.push((*persona, name)),
        }
    }
    if missing.is_empty() {
        return Ok(roles);
    }
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let abilities = abilities().await?;
    for name in &abilities {
        registrar.find_or_create_permission(name, GUARD).await?;
    }
    for (persona, name) in missing {
        let role = registrar.create_role(&name, GUARD, None).await?;
        let assignments = registrar.role(&role).await?;
        // Spatie's writes each open a transaction inside the one that runs them, so their futures are built off a debug
        // build's stack, as the others below are.
        boxed(|| assignments.give_permissions_to(abilities.iter().map(|name| Identifier::Name(name.clone())))).await?;
        roles.push((persona, role));
    }
    Ok(roles)
}

/// The names of the abilities that the staff panel checks, but the plugin's own.
async fn abilities() -> laravel::Result<BTreeSet<String>> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    Ok(panel
        .abilities()
        .iter()
        .map(|listed| listed.ability())
        .filter(|ability| !PLUGIN_OWNERS.contains(&ability.owner()))
        .map(|ability| ability.name())
        .collect())
}

/// Gives `member` their persona's role in every title, in place of the role of `previous`, the persona they leave. A
/// role given on the Roles page stays.
pub async fn follow(member: &User, previous: Option<Role>) -> laravel::Result<()> {
    let roles = boxed(persona_roles).await?;
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    for title in Publication::query().get().await? {
        let assignments = registrar.user(Subject::for_model(member, GUARD).for_team(title.id))?;
        for (persona, role) in &roles {
            if *persona == member.role {
                boxed(|| assignments.assign_role(role.identifier())).await?;
            } else if Some(*persona) == previous {
                boxed(|| assignments.remove_role(role.identifier())).await?;
            }
        }
    }
    Ok(())
}

/// Gives `member` the editor-in-chief's role in every title.
pub async fn appoint_editor_in_chief(member: &User) -> laravel::Result<()> {
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let role = registrar.find_or_create_role(EDITOR_IN_CHIEF, GUARD, None).await?;
    for title in Publication::query().get().await? {
        let assignments = registrar.user(Subject::for_model(member, GUARD).for_team(title.id))?;
        boxed(|| assignments.assign_role(role.identifier())).await?;
    }
    Ok(())
}

/// Gives the staff their persona's role in `title`, and the editor-in-chief's role to whoever holds it in another.
async fn open(title: &Publication) -> laravel::Result<()> {
    let roles = boxed(persona_roles).await?;
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    for member in User::query().get().await? {
        if let Some((_, role)) = roles.iter().find(|(persona, _)| *persona == member.role) {
            let assignments = registrar.user(Subject::for_model(&member, GUARD).for_team(title.id))?;
            boxed(|| assignments.assign_role(role.identifier())).await?;
        }
    }
    let Some(editor_in_chief) = TeamRole::query()
        .filter(TeamRole::guard_name.eq(GUARD) & TeamRole::name.eq(EDITOR_IN_CHIEF) & TeamRole::team_id.is_null())
        .first()
        .await?
    else {
        return Ok(());
    };
    let holders = registrar.role(&editor_in_chief).await?;
    let mut appointed = BTreeSet::new();
    for other in Publication::query().filter(Publication::id.ne(title.id)).get().await? {
        for holder in holders.models(User::META.morph, Some(&other.id.to_string())).await? {
            appointed.insert(holder.id);
        }
    }
    for member in appointed {
        let assignments = registrar.user(Subject::new(User::META.morph, member, GUARD).for_team(title.id))?;
        boxed(|| assignments.assign_role(editor_in_chief.identifier())).await?;
    }
    Ok(())
}

/// A new member of the staff, however they join, holds their persona's role in every title.
#[listener(at_dispatch)]
pub async fn give_persona_role(event: Event<Created<User>>) -> laravel::Result<()> {
    boxed(|| follow(&event.model, None)).await
}

/// A member whose persona changes, as an admin's Change role does, holds the new persona's role in its place.
#[listener(at_dispatch)]
pub async fn change_persona_role(event: Event<Updated<User>>) -> laravel::Result<()> {
    if event.changes.has(User::role) {
        boxed(|| follow(&event.model, Some(*event.changes.old(User::role)))).await?;
    }
    Ok(())
}

/// A member who leaves the staff holds no role.
#[listener(at_dispatch)]
pub async fn take_roles(event: Event<Deleted<User>>) -> laravel::Result<()> {
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let member = event.model.id.to_string();
    boxed(|| registrar.delete_model_assignments(User::META.morph, &member)).await
}

/// A title that an admin launches starts with the staff's roles in it.
#[listener(at_dispatch)]
pub async fn open_title(event: Event<Created<Publication>>) -> laravel::Result<()> {
    boxed(|| open(&event.model)).await
}
