# Changelog

All notable changes to this project are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - Unreleased

The first public release.

### Added

- **Panels**
  - `Panel<U>`, a Laravel for Rust service provider that mounts an admin panel (`/admin` by default) with its own session, CSRF and Inertia stack.
  - Access is gated by a required `#[policy]` method: `Panel::new(AdminPolicy::view_panel)`.
  - Throttled login keyed on the user's `LOGIN_FIELD`, with remember-me and a return to the intended page.
  - `without_login()` sends guests to the app's own login page instead.
- **Resources**
  - `#[halogen::resource(model, policy)]` turns `form()` and `table()` builders into a full CRUD resource.
  - Slugs and labels are derived from the model.
  - Every read and write is checked against the policy.
  - Writes go through the model's typed setters, so model hooks and events run.
- **Forms**
  - `TextInput` (`email`, `password`, `tel`, `url`, prefix/suffix), `Textarea`, `Select` (static options, searchable, multiple for JSON list columns), `Toggle`, `DateTimePicker` (dates or date and time).
  - `Select::relationship`, with server-side option search authorized by the related resource.
  - Fields bind to typed model columns through `halogen::columns!(Model)`, so a field on the wrong column type fails to compile.
  - Validation is declared on the builders: `required`, `required_on`, `unique`, `max_length`, `regex` and more. It produces server rules and client hints.
- **Tables**
  - Columns: `TextColumn`, `BadgeColumn`, `BooleanColumn`, `DateColumn`.
  - Filters: `TernaryFilter`, `SelectFilter`, with static or relationship options.
  - Whitelisted search and sort, row selection, bulk delete with a policy check per record, a per-page selector, and cursor pagination.
- **Schema:** `halogen-schema`, a versioned JSON contract (`v: 1`) with generated TypeScript types.
- **UI:** a prebuilt React renderer (shadcn/ui on Base UI, TanStack Table) embedded in the crate. It has a sidebar with persistent layouts, dark mode, toasts and per-page code splitting. The host app needs no Node.
- **Commands**
  - `halogen:install` scaffolds the panel and its access policy.
  - `halogen:install --agents` writes an agent skill that translates Filament into Halogen, with a script that finds the docs bundled in the installed crate.
  - `make:halogen-resource {model} --generate` writes a resource from the model struct.
  - Register them with `HalogenServiceProvider`.

[0.1.0]: https://github.com/halogenhq/halogen/releases/tag/v0.1.0
