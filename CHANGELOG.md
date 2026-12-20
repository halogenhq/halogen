# Changelog

All notable changes to `halogen-permissions` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- `PermissionsText`, the plugin's catalog, is public, so an application rewords its messages or gives it another locale with the panel's `catalog_translations::<PermissionsText>(locale, json)`.
- A hook before each of the panel's checks: a user whose roles don't hold an ability is denied it, and the policy decides the rest. A super admin holds every ability, and the policy still decides. In a panel with tenants, a check outside a tenant, such as the panel's access rule, is its policy's alone. A user's grants are read once for each request: their roles, then what those roles hold, which a super admin's request skips.
- A roles page under a guard named for the panel, whose form grants the panel's abilities in groups under their labels, with the names that the panel no longer checks apart. The form says that a role's abilities are what the policies may allow, not what they will. An editor grants only what they hold, and a save keeps what they can't change.
- **Roles**, a record action and a bulk action on the users resource, which give and take roles, with a **Roles** column and a filter by role. The activity log records each change.
- The super-admin role that the plugin names: only a super admin gives it or edits it, nobody renames or deletes it, and its last holder keeps it.
- `RolePolicy`, whose abilities the panel lists and roles grant like any other.
- Roles of each tenant through Spatie's teams in a panel with tenants, beside the application's own roles, which only a super admin changes.
- The boot refuses Spatie's wildcards, and Spatie's teams that the panel's tenants don't match.
- Vietnamese for every text of the plugin, in both editions, which a panel that offers `vi` shows in the request's locale.
- Spatie's tables, which `migrate` creates with the application's, with an index of the roles' names, which the roles page sorts by, under Spatie's teams in Rust.
- The plugin's texts in an English catalog, the same in both editions.
- `CheckUser`, whom the plugin directory's check signs in.
