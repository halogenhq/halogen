# halogen/permissions

Roles and permissions in a [Halogen](https://github.com/halogenhq/halogen) panel, over [spatie/laravel-permission](https://spatie.be/docs/laravel-permission). A roles page grants the abilities that the panel checks, by their names, and **Roles** on your users resource gives users roles. The [repository's README](../README.md) says what the plugin does and leaves out.

laravel-permission itself keeps the roles and the permissions, gives them with `assignRole()` and `givePermissionTo()`, answers `$user->can()`, `@can` and its middleware, and caches what each role grants. The plugin changes none of it. It adds the pages, and the panel's own checks read the roles.

## Installation

```shell
composer require halogen/permissions
php artisan vendor:publish --provider="Spatie\Permission\PermissionServiceProvider"
php artisan migrate
```

A panel with tenants needs [two settings](#tenants) before the migration runs.

Your users take roles through Spatie's trait:

```php
use Spatie\Permission\Traits\HasRoles;

class User extends Authenticatable
{
    use HasRoles;
}
```

Then add the plugin to the panel, in its provider:

```php
use Halogen\Permissions\Permissions;

return Panel::make('admin')
    ->plugins([Permissions::make()->navigationGroup('Staff')]);
```

## Give the first super admin a role

What no role holds is denied, so the panel lets nobody in until a user holds a role. Give the first one from a seeder:

```php
use Spatie\Permission\Models\Role;

$admin->assignRole(Role::findOrCreate('super-admin', 'web'));
```

The guard is the one that the panel logs in with, `web` unless `guard()` names another. Two panels of one guard share their roles.

A super admin holds every ability in the panel, and the policy still decides. Outside the panel, `$user->can()` knows nothing of the role. Spatie documents [a `Gate::before()` for that](https://spatie.be/docs/laravel-permission/basic-usage/super-admin), which would skip your policies in the panel too.

## Grant abilities to roles

The page at `/admin/roles` lists the roles, how many abilities each grants and how many users hold it. A role's form groups the panel's abilities under the panel, each resource and each page.

- An ability is a permission of Spatie's, named for the policy and its method, such as `PostPolicy::update`, or for the gate, such as `Gate::open_admin`.
- An editor gives and takes only what they hold. The rest shows, disabled, and a save keeps it.
- A name that a role grants and the panel no longer checks shows under **No longer checked**, where someone who holds it takes it away.
- An editor deletes a role only when they hold each of its abilities.

A grant narrows and never widens. A user whose roles lack an ability is denied it, and your policy decides the rest. What `givePermissionTo()` gave a user directly counts too, and no page shows it.

Check permissions in your own code, and not the names of roles. An editor of the roles may rename one, and may create one of any name but the super admin's.

## Give users roles

**Roles** shows on each row of the resource whose model is the panel's user, and as a bulk action. It asks for `update` in that model's policy. An editor gives and takes only the roles whose abilities they all hold. The list gets a column and a filter of the roles, and the activity log records who gave whom which role.

Deleting a user asks your users policy alone, so refuse there to delete the last super admin.

## Who manages roles

| Ability | Lets a user |
|---|---|
| `RolePolicy::view_any` | Open the roles page |
| `RolePolicy::view` | View a role |
| `RolePolicy::create` | Create a role |
| `RolePolicy::update` | Edit a role |
| `RolePolicy::delete` | Delete a role whose abilities they hold |

Only a super admin gives and edits the super-admin role. Nobody renames or deletes it, and **Roles** doesn't take it from its last holder. Give no policy of yours the name `RolePolicy`, since one grant would answer both.

## Tenants

A panel with tenants keeps each tenant's roles through Spatie's teams. Set both in `config/permission.php`, before you migrate:

```php
'teams' => true,
'team_resolver' => \Halogen\Permissions\TenantTeamResolver::class,
```

Spatie then reads the panel's tenant as its team. Outside a tenant, such as in a seeder, name the tenant with `setPermissionsTeamId()`:

```php
$superAdmin = Role::findOrCreate('super-admin', 'web');

setPermissionsTeamId($store);
$admin->assignRole($superAdmin);
```

- A role that the page creates belongs to the tenant.
- A role without a team, such as the super admin's, is the whole application's. It shows in every tenant, and only a super admin changes it. A super admin of one tenant changes it for all of them.
- A user holds a role in each tenant where it was given.
- A team that a middleware sets before the panel knows the tenant gives way to the tenant.
- Before the tenant is known, no role answers. The policy decides alone who enters the panel and who registers a tenant.

The application doesn't start when the panel's tenants and Spatie's teams don't match, or when Spatie's wildcards are on.

## The cache

The panel reads the tables, and never Spatie's cache. A change on the roles page clears that cache once it is saved, so `$user->can()` follows at the next request. If your code writes to Spatie's tables without its models, run `php artisan permission:cache-reset`.

## Settings

| Setter | What it does |
|---|---|
| `superAdmin('owner')` | Names the role that holds every ability, `super-admin` by default |
| `navigationGroup('Staff')` | Files the page in your sidebar group |
| `cluster(BackOfficeCluster::class)` | Files it in your cluster instead |

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's `lang/<locale>.json`, which comes before the plugin's:

```json
{
    "Whole application": "Toda la aplicación"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

## Compatibility

| halogen/halogen | halogen/permissions |
|---|---|
| dev-main | dev-main |

## Development

The repository's root holds `composer.json`, which installs into `php/vendor`. No release of Halogen has what the package needs yet, so it reads a checkout of [Halogen's repository](https://github.com/halogenhq/halogen) in `.halogen`, at the commit that the `php` workflow names.

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
DB_CONNECTION=pgsql DB_DATABASE=permissions vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
