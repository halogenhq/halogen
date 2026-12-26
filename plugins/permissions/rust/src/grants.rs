use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use halogen::PolicyAbility;
use laravel::db::{self, col};
use laravel::lang;
use laravel::model::Model;
use spatie_permission::{GrantModel, Registrar, RoleModel, Subject};

use crate::roles::{in_scope, super_admin_name};
use crate::scope::Scope;
use crate::{PanelRole, Permissions, PermissionsUser};

/// What a user's roles hold in the request's scope, read once for each request.
#[derive(Debug, Clone, Default)]
pub(crate) struct Grants {
    /// The names of the abilities that the user's roles hold, a user's own grants left out.
    pub(crate) abilities: BTreeSet<String>,
    /// Whether the user holds the super-admin role.
    pub(crate) super_admin: bool,
}

impl Grants {
    /// Whether the user's roles hold the ability `name`, as a super admin holds every one.
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.super_admin || self.abilities.contains(name)
    }
}

/// What `user`'s roles hold in the request's scope.
pub(crate) async fn of<U: PermissionsUser, R: PanelRole>(user: &U) -> laravel::Result<Arc<Grants>> {
    held::<R>(Scope::current::<U>().await?.subject(user)).await
}

async fn held<R: PanelRole>(subject: Subject) -> laravel::Result<Arc<Grants>> {
    laravel::once_for(Key(subject), |Key(subject)| async move { read::<R>(subject).await }).await
}

/// Why `editor` can't give or take `role`: only a super admin does so with the super-admin role, and any other role
/// takes an editor who holds each of its abilities.
pub(crate) async fn refusal<U: PermissionsUser, R: PanelRole>(editor: &U, role: &R) -> laravel::Result<Option<String>> {
    if of::<U, R>(editor).await?.super_admin {
        return Ok(None);
    }
    let super_admin = super_admin_name::<R>().await?;
    if is_super_admin(role, &super_admin) {
        return Ok(Some(lang::get!(
            "Only a super admin gives or changes the :role role.",
            role = super_admin
        )));
    }
    Ok((!holds_each_of(editor, role).await?).then(|| {
        lang::get!(
            "You can't give the :role role: you don't hold each of its abilities.",
            role = role.grant_name()
        )
    }))
}

/// Whether `editor` holds each ability of `role`, as a super admin does.
pub(crate) async fn holds_each_of<U: PermissionsUser, R: PanelRole>(editor: &U, role: &R) -> laravel::Result<bool> {
    Ok(!beyond::<U, R>(editor).await?.contains(&role.grant_key()))
}

/// The keys of the request's roles that hold an ability which `user` lacks, read once for each request, since the roles
/// page asks about each of its rows.
async fn beyond<U: PermissionsUser, R: PanelRole>(user: &U) -> laravel::Result<Arc<HashSet<i64>>> {
    let subject = Scope::current::<U>().await?.subject(user);
    laravel::once_for(Key(subject), |Key(subject)| async move {
        let scope = Scope::current::<U>().await?;
        let grants = held::<R>(subject).await?;
        let abilities: Vec<(i64, String)> = db::table(R::Permission::META.table)
            .select((R::Permission::META.key.name(), R::Permission::NAME.name()))
            .filter(col(R::Permission::GUARD.name()).eq(scope.guard))
            .get()
            .await?;
        let lacked: Vec<i64> = abilities
            .into_iter()
            .filter(|(_, name)| !grants.holds(name))
            .map(|(key, _)| key)
            .collect();
        let roles = in_scope::<R>(R::query(), &scope).select_column(R::META.key);
        let keys: Vec<i64> = db::table(R::ROLE_PERMISSIONS)
            .filter(col(R::PERMISSION_PIVOT_KEY).is_in(lacked) & col(R::ROLE_PIVOT_KEY).is_in(roles))
            .distinct()
            .pluck(R::ROLE_PIVOT_KEY)
            .await?;
        Ok(Arc::new(keys.into_iter().collect()))
    })
    .await
}

/// Answers each of the panel's checks for `user` before its policy: a user whose roles don't hold the ability is denied
/// it, and the policy decides the rest, for a super admin too, who holds every ability. A grant only narrows, so a
/// policy's state and owner rules hold for everyone. In a panel with tenants, every role is given under a tenant, so a
/// check outside one, such as the panel's access rule, which runs before the tenant is known, is the policy's alone.
pub(crate) async fn granted<U: PermissionsUser, R: PanelRole>(
    user: &U,
    ability: PolicyAbility,
) -> laravel::Result<Option<bool>> {
    if halogen::panel::<U>().await?.has_tenancy() && halogen::tenancy::id().is_none() {
        return Ok(None);
    }
    let grants = of::<U, R>(user).await?;
    Ok((!grants.holds(&ability.name())).then_some(false))
}

async fn read<R: PanelRole>(subject: Subject) -> laravel::Result<Arc<Grants>> {
    let super_admin = halogen::plugin::<Permissions<R>>().await?.super_admin_name().to_owned();
    let registrar = laravel::resolve::<Registrar<R>>().await?;
    let guard = subject.guard.clone();
    let roles = registrar.user(subject)?.roles().await?;
    if roles.iter().any(|role| is_super_admin(role, &super_admin)) {
        return Ok(Arc::new(Grants {
            super_admin: true,
            ..Grants::default()
        }));
    }
    Ok(Arc::new(Grants {
        abilities: held_by(&roles, guard).await?,
        super_admin: false,
    }))
}

/// The names of the abilities that `roles` hold in `guard`. Spatie's `get_permissions_via_roles` would read the user's
/// roles again.
async fn held_by<R: PanelRole>(roles: &[R], guard: String) -> laravel::Result<BTreeSet<String>> {
    if roles.is_empty() {
        return Ok(BTreeSet::new());
    }
    let keys: Vec<i64> = roles.iter().map(GrantModel::grant_key).collect();
    let held = db::table(R::ROLE_PERMISSIONS)
        .select([R::PERMISSION_PIVOT_KEY])
        .filter(col(R::ROLE_PIVOT_KEY).is_in(keys));
    let names = R::Permission::query()
        .filter(R::Permission::META.key.is_in(held) & R::Permission::GUARD.eq(guard))
        .pluck(R::Permission::NAME)
        .await?;
    Ok(names.into_iter().collect())
}

/// Whether `role` is the super-admin role that the plugin names: the application's, which no tenant owns.
pub(crate) fn is_super_admin<R: RoleModel>(role: &R, name: &str) -> bool {
    role.grant_name() == name && role.team_id().is_none()
}

// A user's grants are read once for each scope that a request checks them in.
struct Key(Subject);

impl std::hash::Hash for Key {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let Subject {
            model_type,
            id,
            guard,
            team_id,
        } = &self.0;
        (model_type, id, guard, team_id).hash(state);
    }
}
