---
name: halogen-components
description: Use when adding, changing, naming or removing a Halogen field, layout, entry, column, filter, widget, action or resource feature. Follows a declaration through typed builders, model and store resources, plugins, reader access, validation, writes, the wire contract, core and the React, Vue and Svelte renderers. Covers custom components, catalogs, the assistant, The Forge and conformance.
---

# Building a Halogen component

Start with the declaration you want a developer to write. Choose a real use in The Forge and follow one value from the builder to the page and back through a save. Include a user who can see it, one who cannot and a program acting for each. That gives you the expected behavior before you choose the implementation.

1. Find the term and setter in the vocabulary. Decide which resource, operation, panel and tenant own the feature.
2. Describe its wire states in `contract/v1` and its examples in the corpus. Each implementation and every renderer use these expectations.
3. Implement the typed builder, the server's decisions and any boot checks. Keep the behavior consistent across resources backed by models and stores where their capabilities agree.
4. Put shared behavior in `@halogenhq/core`. Draw the component in the renderer and supply both official translations.
5. Land the declaration, tests, coverage map and docs together with the feature.

| Read | For |
|---|---|
| [Vocabulary](references/vocabulary.md) | Public terms, the setter grammar, and where Go's and PHP's shape differs |
| [The Rust builder](references/builders.md) | Bounds, shared setters, labels and container sizes |
| [Resources](references/resources.md) | Macro arguments, hooks, pages, navigation, policies, events and jobs, and the file that owns each setting |
| [Tenants and panels](references/tenants-and-panels.md) | Ownership, parent scopes and registrations in several panels |
| [Programs and files](references/programs-and-files.md) | What the assistant, MCP and the API reach, and uploads. Read it before you open an operation to a program or take a file |
| [Core and the renderer](references/renderers.md) | Where each kind of component is drawn, chunks, placeholders and the agent bridge |
| [Custom components](references/custom-components.md) | A host's and a plugin's fields, columns, widgets and pages |

Use `writing-halogen-rust-packages` for the panel, middleware and engine, and `writing-halogen-go-packages` and `writing-halogen-php-packages` for the same in Go and PHP. Read `halogen-frontend` before changing core or the renderer, `ui-sdk` for an interactive control and `table-state` for TanStack Table state. Use `testing-halogen` to place the tests and `writing-halogen-docs` for the guide and its Shop samples.

## Where each layer lives

Rust paths in the following sections start at `rust/halogen/src/` unless a workspace path is given.

| Concern                                   | Start here                                                                                     |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Field state, expressions, input and rules | `form/field/`, `form/expr.rs`, `form/live.rs`, `form/input.rs`, `form/rules/`                  |
| Controls, layouts and related values      | `form/fields/`, `form/layouts/`, `form/related.rs`                                             |
| Table and query                           | `table/builder.rs`, `table/columns/`, `table/filters/`, `table/query.rs`, `table/to_schema.rs` |
| Display and interaction                   | `entries/`, `widgets/`, `action/`                                                              |
| Pages and relationships                   | `page/`, `custom/`, `dashboard.rs`, `cluster.rs`, `relation_manager.rs`                        |
| Declarations and engine                   | `hooks.rs`, `resource/declared/`, `resource/engine/`, `store/`, `rust/halogen-macros/src/`     |
| Program access                            | `records/`, `api/`, `ai/`, `assistant/`, `screens/`                                            |
| Wire                                      | `contract/v1/`, `rust/halogen-schema/src/`, `go/schema/`, `php/src/Schema/`                    |
| Shared logic and drawing                  | `packages/core/src/`, `packages/{react,vue,svelte}/src/components/`                            |
| Examples and expected behavior            | `examples/forge/`, `{rust,go,php}/examples/demo/`, `conformance/`                              |

When a file grows into a directory, keep its module name. Put the shared declarations and re-exports in `mod.rs`, each concern in a file of its own and the tests beside the behavior they describe.

## Words and setters

Look up the term and the setter in the [vocabulary](references/vocabulary.md#the-setter-grammar) before you write the builder. One word stands for one concept in every implementation, on the wire, in diagnostics, tests and docs. A setter is named after what it takes: a value, an operation, an expression, a closure, an ability or a container's size.

A rename includes every language's API, the messages, generated types, tests, docs and the relevant upgrade guide. Remove the displaced name and any code that served only that name in the same change (D36).

## Resources and their readers

A model resource declares `ResourceHooks`. A resource with `store = ...` declares `StoreHooks`. A relation manager uses `RelationManagerHooks`. Keep the concrete type work in the macro and the common behavior in the engine. Use `model_database.rs` for driver-specific operations. The host picks a driver. Follow the Cargo feature boundaries in `writing-halogen-rust-packages` for optional dependencies.

### Decide what leaves the engine

A visibility rule must govern the schema, its data and any query that could disclose the value. A browser condition like `visible_when` helps a user fill a form. Authorize access on the server with `visible_for`. Omit denied components and empty containers from props. Remove the corresponding search, sort, group and constraint where applicable. Use `editable_for` for field access, `disabled_with` for a record-dependent cell and `read_only_for` for a table. A visible value may still be read-only.

Consider a speaker's email in a repeater. Hiding that email must keep the speaker's name and leave an unrelated email at the root alone. Hiding the whole repeater must remove all its items. Implement this once in the record access path.

1. `Unseen` describes exclusions for whole fields, nested items, builder block types and related records. `FieldAccess::unseen` includes the items. `EditForm::related_access` narrows the record's form through the related policies. Combine restrictions so hiding an entire field wins over hiding only part of it. `leave_out_of` also handles dotted attributes and relation-derived names like `user__name` and `comments_count`.
2. `ResourceReads::view_record` and `edit_record` return `Seen<PageReader>`. View uses the infolist projection when present. A form uses the record's own access when available and otherwise the resource's access for the user or guest. The engine supplies visible values. A handler never hides a field. Reuse the result for pages, View JSON, record and relation manager modals, option edits and collaboration checks.
3. A host calls `panel.records(&user, slug).await?`. In `records/mod.rs`, `UserRecords::read` returns `RecordValues` through an internal answer that requires `Seen<ProgramReader>`. Apply exposure exclusions when constructing that read. For a host representation, also account for what any panel surface hides and what the record's own form withholds. The two reader types cannot substitute for each other.
4. Keep the activity log on `Unseen` for stored changes. Keep list rows in `IndexRecords` with the user's table and the narrowing's withheld columns. Table access keeps column positions for the schema key. Go routes these decisions through `readerAccess` and `accessOn` in `go/record_reader.go` for `pageReader`, `programReader` and `logReader`.

Check `rust/examples/demo/tests/events/hidden_fields.rs` for cases across readers and `rust/halogen/tests/ui/record_of_another_reader.rs` for the type boundary. A schema change that depends on a user must affect the schema answer and hence the browser's once key.

## What the server decides

### Validation and writes

Use Laravel's `Rule` through `form/rules/`. The schema's `required` and `maxLength` help the person filling out the form. Validate again on the server, including input received from a modal, editable cell, upload or tool. Address the error by its field path and word it with the localized label. Precognition must reach the write's authorization and validation and stop before persistence. Check invariants that depend on current rows, such as a tree cycle, in the transaction.

Route a save through the resource's existing write path. Keep scope, tenant, policy, version, hooks, files and events together. Use the operation that matches the change.

- An editable cell updates one field. Its edit form must support that field. Recheck whether the record permits editing even when the client sends a direct request.
- An undo restores changes captured for `ActionRan` or `BulkActionRan` through the update path. Check the version before restoring a value.
- Option forms and related items must respect the resource and policy that own the related record. Check and save a `RelatedValue` inside the record operation.
- A model hook like `create_record`, `save_record` or `delete_record` can replace persistence. For action-specific behavior check `CreateAction::create_with`, `EditAction::save_with` and `DeleteAction::delete_with`. The Deletes of a row and of the record pages' headers share one URL, so the boot refuses ones that write differently. Leave the surrounding safeguards in the engine.
- For a store, `StoreSave` and `StoreDelete` run the declared hooks. Read the version through `RecordVersions` and `RecordStore::version`. A stale update returns `Stored::Stale`. Preserve the conflict, discard losing uploads and test that success events carry the form's changes. A simple store can replace its modal save. Reject `save_with` on an Edit action that opens a page. A store cannot supply a transaction for a write preview or atomic bulk action.

For an input-free action, `optimistic` can send a `RowPatch` such as an approved comment's status. Use `optimistic_with` when the patch depends on the record. Preserve its version. Restore the affected rows and show the refusal on failure. On success reconcile with the server's saved values.

### Tables and queries

Resolve every sort, search, tab, filter, group and constraint against the table available to this user. Never interpolate a column name from the request. Bound search terms, sort levels, query depth, rule counts, page size and selection size with the constants in `table/`. Revalidate a saved view when applying it because the declaration or reader may have changed.

Check `SearchMode` and `count_limit` before adding another way to search or count. A lens supplies its own table and query. Use the selected resource and core's `listUrl` for its requests. A `SelectFilter` whose options depend on data or the current user can load them through `options_with` outside the shared schema.

### Boot checks

Use `BootChecks` in `boot.rs` for errors the type system cannot catch. Add checks to the owning concern so a single boot report includes all problems. Start with `FormSpec::check`, `TableSpec::list_problems`, `source_problems`, `editable_problems` or the checks in `panel/ai.rs`. Name the resource, the component and a working declaration. Put the line that a developer changes in front with `site().of(..)` of the field, column or entry, and wrap a problem with `site::within`, which keeps the line first.

Reject empty labels and settings with no effect, including an AI action absent from the resource. Reserve a constructor panic with `#[track_caller]` for an argument that is invalid by itself. Leave checks requiring a live database, such as a missing index, to `halogen:doctor`.

## Schema and conformance

1. Follow `contract/README.md` for the version, names and query encoding. Change the appropriate definition in `contract/v1` and its copies, with `node scripts/copies.mjs copy contract/v1`. Use camelCase for wire keys and keep a record's column names. Derive IDs according to `conformance/vectors/names.json`.
2. In `rust/halogen-schema/src/components/` use `builtin!` or `builtin_column!` and add the variant to `BuiltinComponent` or `BuiltinColumn`. Filters use `builtin_filter!` and `BuiltinFilter` in `filter.rs`. Add the matching type in Go and PHP and regenerate core's `contract.gen.ts`. Leave framework names out of neutral code, comments and fixtures.
3. Omit absent settings as the contract prescribes. Where null and omission differ, use `Option<Option<T>>` with `double_option` in Rust and `schema.Nullable[T]` in Go. Add each presence case to `conformance/contract/`. Test the type's round trip.
4. Use the schema's `Icon` and the names in `contract/v1/icons.schema.json` or a host's `custom:<name>`. Include the drawing where the contract requires it. A typed `KeyBinding` produces the UI SDK shortcut string.
5. Write the expected states in `conformance/corpus/v1/` from the contract. Declare them in each implementation. Track a missing declaration with its phase in `conformance/parity/known-missing.json`. Give an intentional difference a reason in `accepted.json`. Follow `testing-halogen` for the corpus digest and parity checks.

## The Forge

Read the [coverage map](../../../examples/forge/coverage-map.md) before choosing a place. The staff work under `/admin/forge` and `/admin/anvil`. Contributors manage drafts in Vietnamese under `/write`. Use the magazine's real workflow, policies based on `Role` and deterministic seed. A domain change includes its create migration, factory, seed and tenant ownership.

Update the feature's row: its place and why, and its docs link. If the feature fits nowhere, leave it off the map and test it with a fixture. If the magazine requires unsupported behavior, record the gap in the owning phase or backlog. Keep the demo resettable from the user menu and on deployment. For assistant scenarios, use `conformance/assistant/script.json` and its Go demo copy.

## Before you finish

- Check a successful operation, denial, another tenant and a stale version. Cover invalid configuration at compile time or boot. Verify absence from props and program answers as well as the visible result.
- Use HTTP cases for shared behavior, Forge tests for work specific to one implementation and unit tests for pure logic. Include the framework fake and test kit assertion for asynchronous work.
- Check the wire, copies, generated types, corpus and parity declarations together. Check loading, keyboard access and both locales in the renderer.
- Update the affected docs and skills, so that each page still reads as one text, and document breaking changes in the upgrade guide. Leave builds, suites and CI-owned copies to CI (D72).
