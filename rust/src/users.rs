use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::marker::PhantomData;

use halogen::action::{PanelBulkAction, PanelRecordAction, Skip};
use halogen::events::ActionChange;
use halogen::form::Select;
use halogen::i18n::Catalog;
use halogen::json::Value;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, ResourceIdentity};
use laravel::db::{self, Builder, col};
use serde::{Deserialize, Serialize};
use serde_json::json;
use spatie_permission::{GrantModel, Identifier, RoleModel};

use crate::grants::{self, Grants, is_super_admin};
use crate::roles::{in_scope, matching, name_of, registrar, super_admin_name};
use crate::scope::Scope;
use crate::{PanelRole, PermissionsText, PermissionsUser};

/// The roles that the Roles actions give and take, by their keys.
#[derive(Input, Serialize, Deserialize)]
pub struct AssignRolesInput {
    pub give: Vec<i64>,
    pub take: Vec<i64>,
}

/// Gives a user roles and takes others, on each row of the application's users resource: only the roles whose
/// abilities the editor holds each, and the super-admin role for a super admin alone, whose last holder keeps it. The
/// activity log says who gave whom which role.
#[derive(Action)]
pub struct AssignRoles<R>(PhantomData<fn() -> R>);

/// Gives the selected users roles and takes others, as [`AssignRoles`] does for each.
#[derive(Action)]
pub struct AssignRolesInBulk<R>(PhantomData<fn() -> R>);

impl<U: PermissionsUser, R: PanelRole> PanelRecordAction<U> for AssignRoles<R> {
    type Input = AssignRolesInput;

    fn definition(definition: ActionDefinition<(), AssignRolesInput>) -> ActionDefinition<(), AssignRolesInput> {
        modal::<U, R>(definition)
    }

    async fn handle(
        user: &U,
        resource: &dyn ResourceIdentity<U>,
        key: &str,
        input: AssignRolesInput,
    ) -> laravel::Result<ActionResult> {
        match heap(|| assign::<U, R>(user, resource, key, &input)).await? {
            Ok(()) => Ok(ActionResult::success(PermissionsText::Saved.message())),
            Err(refusal) => Err(laravel::validation::InvalidInput::new()
                .with(refusal.field, refusal.message)
                .into()),
        }
    }
}

impl<U: PermissionsUser, R: PanelRole> PanelBulkAction<U> for AssignRolesInBulk<R> {
    type Input = AssignRolesInput;

    fn definition(definition: ActionDefinition<(), AssignRolesInput>) -> ActionDefinition<(), AssignRolesInput> {
        modal::<U, R>(definition)
    }

    async fn handle(
        user: &U,
        resource: &dyn ResourceIdentity<U>,
        key: &str,
        input: &AssignRolesInput,
    ) -> laravel::Result<bool> {
        match heap(|| assign::<U, R>(user, resource, key, input)).await? {
            Ok(()) => Ok(true),
            Err(refusal) => Err(Skip(refusal.message).into()),
        }
    }
}

fn modal<U: PermissionsUser, R: PanelRole>(
    definition: ActionDefinition<(), AssignRolesInput>,
) -> ActionDefinition<(), AssignRolesInput> {
    definition
        .label(PermissionsText::Assign)
        .icon(Icon::ShieldCheck)
        .modal_heading(PermissionsText::AssignHeading)
        .modal_description(PermissionsText::AssignDescription)
        .schema((
            Select::new(AssignRolesInput::give)
                .label(PermissionsText::Give)
                .multiple()
                .search_results_with(matching::<U, R>)
                .option_label_with(name_of::<U, R>),
            Select::new(AssignRolesInput::take)
                .label(PermissionsText::Take)
                .multiple()
                .search_results_with(matching::<U, R>)
                .option_label_with(name_of::<U, R>),
        ))
}

struct Refusal {
    field: &'static str,
    message: String,
}

/// Gives the user of `resource` whose route key is `key` the roles that `input` gives, and takes those that it takes,
/// as `editor` may, and reports the change for the activity log.
async fn assign<U: PermissionsUser, R: PanelRole>(
    editor: &U,
    resource: &dyn ResourceIdentity<U>,
    key: &str,
    input: &AssignRolesInput,
) -> laravel::Result<Result<(), Refusal>> {
    let scope = Scope::current::<U>().await?;
    let registrar = registrar::<R>().await?;
    let super_admin = super_admin_name::<R>().await?;
    let grants = grants::of::<U, R>(editor).await?;
    let chosen: Vec<R> = in_scope::<R>(R::query(), &scope)
        .filter(
            R::META
                .key
                .is_in(input.give.iter().chain(&input.take).copied().collect::<Vec<_>>()),
        )
        .get()
        .await?;
    for (field, keys) in [("give", &input.give), ("take", &input.take)] {
        for key in keys {
            let Some(role) = chosen.iter().find(|role| role.grant_key() == *key) else {
                return Ok(Err(Refusal {
                    field,
                    message: PermissionsText::UnknownRole.message(),
                }));
            };
            if let Some(message) = refusal::<R>(role, &grants, &super_admin).await? {
                return Ok(Err(Refusal { field, message }));
            }
        }
    }
    let id = user_key(resource, key).await?;
    let user = registrar.user(scope.subject_of(U::META.morph, &id))?;
    let before: BTreeSet<String> = user.get_role_names().await?.into_iter().collect();
    let given: Vec<Identifier> = chosen
        .iter()
        .filter(|role| input.give.contains(&role.grant_key()))
        .map(RoleModel::identifier)
        .collect();
    let taken: Vec<&R> = chosen
        .iter()
        .filter(|role| input.take.contains(&role.grant_key()) && !input.give.contains(&role.grant_key()))
        .collect();
    // The super-admin role's row stays locked from the count of its holders to the take, so that two editors can't each
    // take it from one of its last two holders.
    let kept = heap(|| {
        db::transaction(async |_| {
            for role in &taken {
                if !is_super_admin(*role, &super_admin) || !before.contains(role.grant_name()) {
                    continue;
                }
                R::query()
                    .filter(R::META.key.eq(role.grant_key()))
                    .lock_for_update()
                    .first()
                    .await?;
                let holders = registrar
                    .role(role)
                    .await?
                    .models(U::META.morph, scope.team().as_deref())
                    .await?;
                if holders.len() <= 1 {
                    return Ok(true);
                }
            }
            // Spatie's assignments open transactions of their own, nested in this one, whose futures go on the heap.
            heap(|| user.assign_roles(given.clone())).await?;
            for role in &taken {
                heap(|| user.remove_role(role.identifier())).await?;
            }
            Ok(false)
        })
    })
    .await?;
    if kept {
        return Ok(Err(Refusal {
            field: "take",
            message: PermissionsText::LastSuperAdmin.message_with(&[("role", &super_admin)]),
        }));
    }
    let after: BTreeSet<String> = user.get_role_names().await?.into_iter().collect();
    if before != after {
        halogen::action::changed(ActionChange::new(
            "roles",
            PermissionsText::RolesChange,
            json!(before),
            json!(after),
        ))?;
    }
    Ok(Ok(()))
}

/// Why the editor whose grants are `grants` can't give or take `role`: only a super admin gives the super-admin role,
/// and only a role whose abilities the editor holds each.
async fn refusal<R: PanelRole>(role: &R, grants: &Grants, super_admin: &str) -> laravel::Result<Option<String>> {
    if grants.super_admin {
        return Ok(None);
    }
    if is_super_admin(role, super_admin) {
        return Ok(Some(
            PermissionsText::SuperAdminOnly.message_with(&[("role", &super_admin)]),
        ));
    }
    let abilities = registrar::<R>().await?.role(role).await?.permissions().await?;
    Ok(abilities
        .iter()
        .any(|ability| !grants.holds(ability.grant_name()))
        .then(|| PermissionsText::LacksRole.message_with(&[("role", &role.grant_name())])))
}

/// The key that Spatie's assignments hold of the user whose route key is `key`.
async fn user_key<U: PermissionsUser>(resource: &dyn ResourceIdentity<U>, key: &str) -> laravel::Result<String> {
    let route = resource.record_route_key_name();
    let primary = U::META.key.name();
    if route == primary {
        return Ok(key.to_owned());
    }
    let keys: Vec<i64> = db::table(U::META.table)
        .filter(col(route).eq(key))
        .pluck(primary)
        .await?;
    keys.first()
        .map(ToString::to_string)
        .ok_or_else(|| laravel::abort_with(404, "the user isn't there"))
}

/// The names of the roles of each user on a page of the users list, by route key, in the request's scope.
pub(crate) async fn roles_of<U: PermissionsUser, R: PanelRole>(
    slug: &str,
    keys: &[String],
    _user: Option<&U>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let panel = halogen::panel::<U>().await?;
    let scope = Scope::of(panel.id());
    let route = panel
        .resources()
        .find(|resource| resource.slug() == slug)
        .map_or(U::META.key.name(), |resource| resource.record_route_key_name());
    let primary = U::META.key.name();
    let ids: HashMap<i64, String> = if route == primary {
        keys.iter()
            .filter_map(|key| Some((key.parse().ok()?, key.clone())))
            .collect()
    } else {
        let rows: Vec<(i64, String)> = db::table(U::META.table)
            .select([primary, route])
            .filter(col(route).is_in(keys.to_vec()))
            .get()
            .await?;
        rows.into_iter().collect()
    };
    let mut assignments = db::table(R::MODEL_ROLES)
        .select([R::MODEL_MORPH_KEY, R::ROLE_PIVOT_KEY])
        .filter(
            col("model_type").eq(U::META.morph)
                & col(R::MODEL_MORPH_KEY).is_in(ids.keys().copied().collect::<Vec<_>>()),
        );
    if let Some(team) = scope.team {
        assignments = assignments.filter(col(R::TEAM_FOREIGN_KEY).eq(team));
    }
    let assignments: Vec<(i64, i64)> = assignments.get().await?;
    let roles: HashMap<i64, String> = in_scope::<R>(R::query(), &scope)
        .filter(
            R::META
                .key
                .is_in(assignments.iter().map(|(_, role)| *role).collect::<Vec<_>>()),
        )
        .get()
        .await?
        .into_iter()
        .map(|role| (role.grant_key(), role.grant_name().to_owned()))
        .collect();
    let mut names: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for (user, role) in &assignments {
        if let (Some(key), Some(name)) = (ids.get(user), roles.get(role)) {
            names.entry(key.clone()).or_default().insert(name);
        }
    }
    Ok(names
        .into_iter()
        .map(|(key, names)| (key, Value::from(names.into_iter().collect::<Vec<_>>().join(", "))))
        .collect())
}

/// The users of the chosen roles of the guard `guard`, under the request's tenant, as the roles filter keeps them.
pub(crate) fn holders<U: PermissionsUser, R: PanelRole>(
    guard: &'static str,
) -> impl Fn(&str, &[String], Option<&U>) -> Builder + Send + Sync + 'static {
    move |_slug: &str, roles: &[String], _user: Option<&U>| {
        let scope = Scope::of(guard);
        let chosen: Vec<i64> = roles.iter().filter_map(|role| role.parse().ok()).collect();
        let visible = in_scope::<R>(R::query(), &scope)
            .filter(R::META.key.is_in(chosen))
            .select_column(R::META.key);
        let query = db::table(R::MODEL_ROLES)
            .select([R::MODEL_MORPH_KEY])
            .filter(col("model_type").eq(U::META.morph) & col(R::ROLE_PIVOT_KEY).is_in(visible));
        match scope.team {
            Some(team) => query.filter(col(R::TEAM_FOREIGN_KEY).eq(team)),
            None => query,
        }
    }
}

// Builds `make`'s future in a call of its own and keeps it on the heap, since an unoptimized build keeps room in each
// poll for every future that it builds.
#[inline(never)]
pub(crate) fn heap<F: Future>(make: impl FnOnce() -> F) -> std::pin::Pin<Box<F>> {
    Box::pin(make())
}
