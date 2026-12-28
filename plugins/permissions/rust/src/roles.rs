use std::collections::HashMap;

use halogen::cluster::ClusterInfo;
use halogen::form::{CheckboxList, Form, FormData, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Panel, PanelId, Placement, ResourceConfiguration};
use laravel::auth::Access;
use laravel::db::{self, Builder, col};
use laravel::lang;
use laravel::validation::InvalidInput;
use serde::Serialize;
use spatie_permission::{GrantModel, Registrar, Role, RoleModel, TeamRole};

use crate::PermissionsUser;
use crate::abilities::Abilities;
use crate::grants::{self, is_super_admin};
use crate::scope::{self, Scope};

mod sealed {
    use halogen::{Panel, PanelId};

    use super::RoleRegistration;
    use crate::PermissionsUser;

    /// Adds the resource of the role model's roles to a panel.
    pub trait Registers {
        fn register<U: PermissionsUser, P: PanelId>(panel: Panel<U, P>, registration: RoleRegistration) -> Panel<U, P>;
    }
}

/// Spatie's role model that a panel keeps its roles in: `Role`, or `TeamRole`, whose roles belong to a tenant, in a
/// panel with tenants.
pub trait PanelRole:
    RoleModel<Key = i64, ModelKey = i64, TeamKey = i64> + Clone + Serialize + sealed::Registers
{
}

impl PanelRole for Role {}

impl PanelRole for TeamRole {}

/// Where the plugin registers its roles page: the guard named for the panel and the application's placement.
#[derive(Clone, Debug, Default)]
pub struct RoleRegistration {
    guard: &'static str,
    placement: Placement,
}

impl RoleRegistration {
    pub(crate) fn new(guard: &'static str, placement: Placement) -> Self {
        Self { guard, placement }
    }

    pub(crate) fn scope(&self) -> Scope {
        Scope::of(self.guard)
    }
}

impl ResourceConfiguration for RoleRegistration {
    fn cluster(&self) -> Option<ClusterInfo> {
        ResourceConfiguration::cluster(&self.placement)
    }

    fn navigation_group(&self) -> Option<Label> {
        ResourceConfiguration::navigation_group(&self.placement)
    }
}

/// Who manages the panel's roles: whom the panel's roles grant `RolePolicy::view_any` and the rest, which only a super
/// admin holds at first. A role that the application owns under a tenant's panel, and the super-admin role, are a super
/// admin's alone, and nobody deletes the super-admin role. An editor deletes a role only when they hold each of its
/// abilities, as they give and take one.
pub struct RolePolicy;

impl RolePolicy {
    pub fn view_any<U>(_user: &U) -> bool {
        true
    }

    pub fn view<U, R>(_user: &U, _role: &R) -> bool {
        true
    }

    pub fn create<U>(_user: &U) -> bool {
        true
    }

    pub async fn update<U: PermissionsUser, R: PanelRole>(user: &U, role: &R) -> laravel::Result<Access> {
        let super_admin = super_admin_name::<R>().await?;
        let grants = grants::of::<U, R>(user).await?;
        Ok(if grants.super_admin {
            Access::allow()
        } else if is_super_admin(role, &super_admin) {
            Access::deny(lang::get!(
                "Only a super admin gives or changes the :role role.",
                role = super_admin
            ))
        } else if is_the_applications(role) {
            Access::deny(lang::get!(
                "This role is the whole application's, which only a super admin changes."
            ))
        } else {
            Access::allow()
        })
    }

    pub async fn delete<U: PermissionsUser, R: PanelRole>(user: &U, role: &R) -> laravel::Result<Access> {
        let super_admin = super_admin_name::<R>().await?;
        if is_super_admin(role, &super_admin) {
            return Ok(Access::deny(lang::get!(
                "The :role role can't be deleted.",
                role = super_admin
            )));
        }
        if is_the_applications(role) && !grants::of::<U, R>(user).await?.super_admin {
            return Ok(Access::deny(lang::get!(
                "This role is the whole application's, which only a super admin changes."
            )));
        }
        if !grants::holds_each_of(user, role).await? {
            return Ok(Access::deny(lang::get!(
                "You can't delete the :role role: you don't hold each of its abilities.",
                role = role.grant_name()
            )));
        }
        Ok(Access::allow())
    }
}

// `#[halogen::resource]` takes one model and the host's user, so each of Spatie's two role models has a resource,
// which the plugin registers by the one that the panel takes.
macro_rules! role_resource {
    ($(#[$doc:meta])* $resource:ident, $role:ident) => {
        $(#[$doc])*
        #[halogen::resource(
            model = $role,
            slug = "roles",
            policy = RolePolicy,
            model_label = "role",
            plural_model_label = "roles",
            navigation_label = "Roles",
            without_tenant_scope,
            navigation_icon = Icon::ShieldCheck,
            configuration = RoleRegistration
        )]
        impl<U: PermissionsUser> halogen::ResourceHooks for $resource<U> {
            /// The roles of the panel's guard: under a tenant, the tenant's own and the application's.
            fn query(query: Builder<$role>, _user: Option<&U>, registration: &RoleRegistration) -> Builder<$role> {
                in_scope::<$role>(query, &registration.scope())
            }

            fn record_title(role: &$role) -> String {
                role.grant_name().to_owned()
            }

            fn form(form: Form<$role>) -> Form<$role> {
                form.components((
                    TextInput::new($role::name)
                        .label("Name")
                        .required()
                        .max_length(255),
                    CheckboxList::related("abilities", Abilities::<U, $role>::default())
                        .label("Abilities")
                        .hint("What the policies may allow, not what they will")
                        .searchable()
                        .bulk_toggleable()
                        .columns(2),
                ))
            }

            fn table(table: Table<$role>) -> Table<$role> {
                table.columns((
                    TextColumn::new($role::name)
                        .label("Name")
                        .searchable()
                        .sortable()
                        .description_with(described::<$role>),
                    TextColumn::loaded("abilities", GrantModel::grant_key, abilities_granted::<$role>)
                        .label("Abilities"),
                    TextColumn::loaded("users", GrantModel::grant_key, holders_counted::<$role>)
                        .label("Users"),
                ))
            }

            async fn mutate_before_create(data: &mut FormData<$role>, _input: &(), _user: &U) -> laravel::Result<()> {
                created::<U, $role>(data).await
            }

            async fn mutate_before_save(
                data: &mut FormData<$role>,
                role: &$role,
                _input: &(),
                _user: &U,
            ) -> laravel::Result<()> {
                saved::<U, $role>(data, role).await
            }

            async fn create_record(data: FormData<$role>, _input: &(), _user: &U) -> laravel::Result<$role> {
                create::<U, $role>(data).await
            }

            async fn delete_record(role: $role, _user: &U) -> laravel::Result<()> {
                registrar::<$role>().await?.delete_role(&role).await
            }
        }

        impl sealed::Registers for $role {
            fn register<U: PermissionsUser, P: PanelId>(panel: Panel<U, P>, registration: RoleRegistration) -> Panel<U, P> {
                panel.configured_resource($resource::<U>::with_configuration(registration))
            }
        }
    };
}

role_resource!(
    /// The panel's roles, each with how many abilities it grants and how many users hold it.
    RoleResource,
    Role
);

role_resource!(
    /// The roles of a panel with tenants, which belong to a tenant or to the whole application, each with how many
    /// abilities it grants and how many of the tenant's users hold it.
    TeamRoleResource,
    TeamRole
);

/// What the roles list says under a role's name: that the whole application owns it, in a panel with tenants.
fn described<R: PanelRole>(role: &R) -> Option<String> {
    is_the_applications(role).then(|| lang::get!("Whole application"))
}

async fn created<U: PermissionsUser, R: PanelRole>(data: &FormData<R>) -> laravel::Result<()> {
    let name = data.get(R::NAME).unwrap_or_default();
    named_apart::<R>(name.trim(), None, &Scope::current::<U>().await?).await
}

async fn saved<U: PermissionsUser, R: PanelRole>(data: &FormData<R>, role: &R) -> laravel::Result<()> {
    let name = data.get(R::NAME).unwrap_or_default();
    let super_admin = super_admin_name::<R>().await?;
    if is_super_admin(role, &super_admin) && name.trim() != role.grant_name() {
        return Err(InvalidInput::new()
            .with(
                R::NAME.name(),
                lang::get!("The :role role keeps its name.", role = super_admin),
            )
            .into());
    }
    named_apart::<R>(name.trim(), Some(role), &Scope::current::<U>().await?).await
}

/// Creates the role through Spatie, under the panel's guard and the request's tenant.
async fn create<U: PermissionsUser, R: PanelRole>(data: FormData<R>) -> laravel::Result<R> {
    let scope = Scope::current::<U>().await?;
    let name = data.get(R::NAME).unwrap_or_default();
    registrar::<R>()
        .await?
        .create_role(name.trim(), scope.guard, scope.team().as_deref())
        .await
}

/// The roles of `scope`: its guard's, and under a tenant the tenant's own and the application's.
pub(crate) fn in_scope<R: PanelRole>(query: Builder<R>, scope: &Scope) -> Builder<R> {
    let query = query.filter(R::GUARD.eq(scope.guard));
    match (R::TEAM, scope.team) {
        (Some(column), Some(team)) => query.filter(col(column).is_null() | col(column).eq(team)),
        (Some(column), None) => query.filter(col(column).is_null()),
        (None, _) => query,
    }
}

/// Whether `role` is the application's own, which no tenant owns, in a panel whose roles belong to tenants.
pub(crate) fn is_the_applications<R: RoleModel>(role: &R) -> bool {
    R::TEAM.is_some() && role.team_id().is_none()
}

/// Refuses `name` when another role of the scope has it, or when it is the super-admin role's.
async fn named_apart<R: PanelRole>(name: &str, role: Option<&R>, scope: &Scope) -> laravel::Result<()> {
    let super_admin = super_admin_name::<R>().await?;
    let mut others = in_scope::<R>(R::query(), scope).filter(R::NAME.eq(name));
    if let Some(role) = role {
        others = others.filter(R::META.key.ne(role.grant_key()));
    }
    let reserved = role.is_none_or(|role| !is_super_admin(role, &super_admin)) && name == super_admin;
    if reserved || others.exists().await? {
        return Err(InvalidInput::new()
            .with(R::NAME.name(), lang::get!("Another role is named :name.", name = name))
            .into());
    }
    Ok(())
}

/// How many abilities each of the roles whose keys are `ids` grants.
async fn abilities_granted<R: PanelRole>(ids: Vec<i64>) -> laravel::Result<HashMap<i64, i64>> {
    let counts: Vec<(i64, i64)> = db::table(R::ROLE_PERMISSIONS)
        .select((R::ROLE_PIVOT_KEY, col("*").count().alias("abilities")))
        .filter(col(R::ROLE_PIVOT_KEY).is_in(ids))
        .group_by([R::ROLE_PIVOT_KEY])
        .get()
        .await?;
    Ok(counts.into_iter().collect())
}

/// How many users hold each of the roles whose keys are `ids`, under the request's tenant in a panel with tenants.
async fn holders_counted<R: PanelRole>(ids: Vec<i64>) -> laravel::Result<HashMap<i64, i64>> {
    let mut query = db::table(R::MODEL_ROLES)
        .select((R::ROLE_PIVOT_KEY, col("*").count().alias("users")))
        .filter(col(R::ROLE_PIVOT_KEY).is_in(ids));
    if R::TEAM.is_some()
        && let Some(team) = scope::tenant()
    {
        query = query.filter(col(R::TEAM_FOREIGN_KEY).eq(team));
    }
    let counts: Vec<(i64, i64)> = query.group_by([R::ROLE_PIVOT_KEY]).get().await?;
    Ok(counts.into_iter().collect())
}

/// The first 50 roles of the request's scope, by name, whose name holds `search`.
pub(crate) async fn matching<U: PermissionsUser, R: PanelRole>(search: String) -> laravel::Result<Vec<(i64, String)>> {
    let roles = in_scope::<R>(R::query(), &Scope::current::<U>().await?)
        .filter(R::NAME.contains(search))
        .order_by(R::NAME)
        .limit(50)
        .get()
        .await?;
    Ok(named(roles))
}

/// The names of the roles of the request's scope whose keys are `keys`.
pub(crate) async fn labelled<U: PermissionsUser, R: PanelRole>(
    keys: Vec<String>,
) -> laravel::Result<Vec<(i64, String)>> {
    let keys: Vec<i64> = keys.iter().filter_map(|key| key.parse().ok()).collect();
    let roles = in_scope::<R>(R::query(), &Scope::current::<U>().await?)
        .filter(R::META.key.is_in(keys))
        .get()
        .await?;
    Ok(named(roles))
}

/// The name of the role of the request's scope whose key is `key`.
pub(crate) async fn name_of<U: PermissionsUser, R: PanelRole>(key: i64) -> laravel::Result<Option<String>> {
    Ok(labelled::<U, R>(vec![key.to_string()])
        .await?
        .into_iter()
        .next()
        .map(|(_, name)| name))
}

fn named<R: PanelRole>(roles: Vec<R>) -> Vec<(i64, String)> {
    roles
        .into_iter()
        .map(|role| (role.grant_key(), role.grant_name().to_owned()))
        .collect()
}

pub(crate) async fn registrar<R: PanelRole>() -> laravel::Result<laravel::container::Inject<Registrar<R>>> {
    laravel::resolve::<Registrar<R>>().await
}

pub(crate) async fn super_admin_name<R: PanelRole>() -> laravel::Result<String> {
    Ok(halogen::plugin::<crate::Permissions<R>>()
        .await?
        .super_admin_name()
        .to_owned())
}
