# halogen-permissions

Roles and permissions in a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's laravel-permission for each language: [Rust](https://spatie.be/docs/laravel-permission-rust), [Go](https://github.com/spatie/laravel-permission-go) and [PHP](https://spatie.be/docs/laravel-permission). A roles page grants the abilities that the panel checks, by their names, and two actions on your users resource give users roles.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-permissions` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-permissions/go` |
| [Laravel PHP](php/README.md) | `halogen/permissions` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP.

```shell
cargo add halogen-permissions
go get github.com/halogenhq/halogen-permissions/go
composer require halogen/permissions
```

Each language's README has its setup, its settings, its compatibility and its tests.

## What it does

- **A hook before every check.** The plugin answers each ability that the panel names, such as `PostPolicy::update`. A super admin holds every ability, and the policy still decides. A user whose roles don't hold an ability is denied it, and the ability's policy decides the rest. A grant only narrows, so a policy's state and owner rules hold for everyone: a granted `update` still meets the policy's owner rule, and a super admin can't delete a record that the policy keeps. A check that the panel doesn't name, such as a closure, runs as written.
- **One read for each request.** A user's roles and their abilities are read once, and every check of the request answers from them. A change takes effect on the next request.
- **The roles page.** Each role has a name and a matrix of the panel's abilities, grouped under the panel, each resource and each page, with the usual methods in words, such as **Edit** for `update`. A note beside the matrix's label says that a role's abilities are what the policies may allow its holders, not what they will. A name that a role stores and the panel doesn't check shows under **No longer checked**, where an admin unchecks it.
- **Nobody grants what they lack.** A role's editor checks only the abilities that they hold. A save writes only what changed, and keeps the grants that the editor can't change. An editor gives, takes away or deletes a role only when they hold each of its abilities.
- **Roles on the users.** **Roles**, a record action and a bulk action on the resource whose model is the panel's user, gives and takes roles. The editor gives only the roles whose abilities they all hold. The list gets a **Roles** column and a filter by role. The activity log records who gave whom which role, and who changed which role's grants.
- **The super admin.** The role that the plugin names, `super-admin` by default, holds every ability. Only a super admin gives it or edits it, nobody renames or deletes it, and its last holder keeps it.
- **The roles page's own policy.** `RolePolicy::view_any`, `view`, `create`, `update` and `delete` are abilities like any other, so at first only a super admin opens the page, until a role grants them.
- **Each panel's own roles.** In Rust and Go a panel keeps its roles under a guard named for the panel, so a staff panel and a portal keep apart. In PHP they are under the guard that the panel logs in with. In a panel with tenants, a role belongs to its tenant through Spatie's teams, and a role without a team is the whole application's, which only a super admin changes. Every role is given under a tenant, so a check outside one, such as the panel's access rule, which runs before the tenant is known, is its policy's alone.

The plugin draws with Halogen's own pages, fields, actions and columns, so it has no frontend of its own and runs on every renderer. It speaks English and Vietnamese, the same in each language.

## Give the first super admin a role

What no role holds is denied, so a panel that adds the plugin lets nobody through anything that it names until a user holds a role. Create the super-admin role in the panel's guard and give it to your first admin from a seeder or a command, with Spatie's own API. Each language's README shows how.

## Left out

- **A user's own grants.** Spatie keeps permissions given to a user directly. In Rust and Go the plugin reads only what a user's roles grant, since a role of one covers the same need. In PHP a direct grant counts, as everywhere in Spatie's package. No page shows one.
- **Generated policies.** The panel's policies stay yours. The plugin answers before them and never replaces them, for a super admin too.
- **A role on sign-up.** The plugin gives nobody a role. Entry to the panel stays the panel's.
- **Spatie's wildcards.** The panel's names hold `::`, and a page's title may hold a dot, a comma or a star, so a wildcard would make one grant cover others. The panel refuses to boot when they are on.

## Where the languages differ

| | Rust and Go | PHP |
|---|---|---|
| The guard of the roles | Named for the panel | The one that the panel logs in with, which two panels may share |
| A permission given to a user directly | Isn't read | Counts |
| The abilities of a page or an action | Named for its own `authorize` too, such as `PublishPost::authorize` | Methods of a policy and abilities of the gate alone |
| Spatie's tables | The plugin brings them | The application publishes Spatie's migration |
| A super admin with `$user->can()` | | Spatie's own answer, which needs a `Gate::before()` |

- **The role model.** Spatie's Rust crate has two: `Role`, and `TeamRole`, whose roles carry a team. A Rust panel with tenants adds `Permissions::teams()`, or `Permissions<TeamRole>`, and one without adds `Permissions::new()`. The Go port has one `Role`, whose team is text.
- **Teams in a panel without tenants.** With Spatie's teams on, the Rust crate gives a role to a user only under a team, so a Rust panel without tenants refuses to boot with teams on. The Go port keeps an empty team as the application's, so a Go application may run a staff panel and a tenant portal side by side with teams on. PHP refuses as Rust does.
- **The users' keys.** Spatie's Rust models keep a user's key as an integer, so a Rust panel's users have integer keys. In PHP a key is what Spatie's migration makes of it.

## Requires

The plugin stands on two parts of Halogen 0.6:

- A checkbox list over a plugin's own rows, whose options come for each request and each record, grouped, with options that the user can't check. The roles form's matrix is one.
- In Rust, `halogen::tenancy::key_as`, the request's tenant's key without its model's type, which Spatie's team column holds. Go has `tenancy.Key`.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
