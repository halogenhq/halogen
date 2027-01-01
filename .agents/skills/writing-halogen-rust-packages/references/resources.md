# The resource engine

Paths start at `rust/halogen/src/` unless they name another directory.

Choose the public operation first. For metadata a host uses `Resource::identity()`. To act for a user, open `panel.records(&user, slug).await?`. The resulting `UserRecords` offers `list`, `read`, `create`, `update`, `delete` and `run`. Trace the API and AI tools through these operations. Use the same public calls in host examples.

Start at the re-exports and `BoxFuture` in `resource/mod.rs`. The following paths are relative to that module.

| Concern                          | Files                                                                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Capabilities and implementations | `capabilities.rs`, `declared/identity.rs`, `declared/access.rs`, `declared/schema.rs`, `declared/reads.rs`, `declared/writes.rs`, `declared/actions.rs` |
| Typed declarations and abilities | `declared/parts.rs`, `declared/typed.rs`, `declared/policy.rs`, `model_resource.rs`, `box_ability.rs`                                                   |
| Registration and URLs            | `configuration.rs`, `labels.rs`, `headers.rs`, `parent.rs`, `keys.rs`                                                                                   |
| Lists, scope and choices         | `table_query.rs`, `narrowing.rs`, `options.rs`, `lens.rs`                                                                                               |
| Record visibility                | `projection.rs`, `results.rs`, `seen.rs`, `unseen.rs`                                                                                                   |
| Persistence and replacements     | `write.rs`, `replaced.rs`, `engine/writes.rs`, `engine/related_values.rs`, `engine/deletes.rs`, `engine/record_files.rs`                                |

A model and a store each provide a `DeclaredResource`. Its `ResourceParts` hold the declaration and its `TypedResource` connects the concrete types. Work through `ResourceEngine` and `RecordSource`. Prefer `RecordFacts` for operations every record supports. Ask for `ModelFacts` when you need a model's foreign keys, soft deletes, translations or touch. Check an optional capability before using it.

**A plugin can let the host choose the model.** Follow `rust/halogen-macros/tests/compiles/generic_over_the_model.rs`. The resource declares `model = L` on `impl<U: LabelUser, L: LabelModel> halogen::ResourceHooks for LabelResource<U, L>`. Put the model parameter after the user. The plugin's trait exposes typed column constants such as `L::NAME`, plus `query` and `delete`. A type parameter has no generated setter for each column. Require both `create_record` and `save_record` and implement them through the trait. Each returns the model.

**A store resource takes parameters after the user too.** A plugin that lists one kind of record for each type of the application's names it in the store, as `store = Parcels<C>` on `impl<U: ParcelUser, C: Carrier> halogen::StoreHooks for ParcelResource<U, C>` in `rust/halogen-macros/tests/compiles/generic_over_the_store.rs`. A configuration tells the registrations apart.

In the macro's `resource/generics.rs`, `check_generic` rejects `version`, `soft_deletes` and `parent` for a generic model. Resources generic over the user also omit `import` and `export` because the queue restores jobs by concrete type. Generate only the parameters each item uses. Keep the facts separate for each model with `facts_of` in `resource/engine/facts.rs`.

**Route every related value through the engine's `RelatedValue`.** In `resource/engine/writes.rs`, `EditForm::related_values` collects the links of a belongs-to-many field, repeater items and layout records, a manager's join row and plugin values. Follow `links.rs`, `children.rs`, `join_rows.rs` and `plugin_values.rs` beside it. The last adapts the public `form::RelatedValue<M>` to the engine trait in `related_values.rs`.

- Implement loading and locking, access, validation and version handling on the value. Check whether changing it alone moves the version column. Include what the page must hash through `versioned`. Preserve item keys for matching rows and detect changes to the rows the user edited.
- `TakenValues::take` separates related input before the resource hooks run. Write a belongs-to layout first so its key can go on the owner. Write the remaining values after the owner's row in the same transaction. Return the field changes for events. Keep replication, options and boot problems on the trait too.
- Use `ImportColumn::related_value("topics")` to name a form field stored outside the model's columns. The plugin opts in with `IMPORTS` and decodes the cell in `form::RelatedValue::import`, a list's with `import::split_list`. Boot rejects a mapping to a value that can't import. Use `ImportColumn::relationship` for a foreign key resolved by a related title. Use `ImportColumn::belongs_to_many` for the records that a form's `belongs_to_many` field links, by the titles in one cell.

## A resource over a record store

Start at `StoreParts::with` in `store/declaration.rs` for defaults, actions and configuration checks. Follow `StoreTyped<R>` in `store/typed.rs` for the typed operations. The generated policy denies guests. Keep behavior that models and stores share in the engine.

- Use `StoreEngine` and `StoreSource` in `store/engine.rs` for single keys, batches, pages with or without totals, matching keys and counts. Resolve selections through the source. A store has no SQL connection. Aggregates return 422. Refuse atomic bulk runs and write previews that require transactions.
- Wrap the store's operations with `StoreHooks` in `StoreSave` and `StoreDelete`. Preserve Precognition on saves. A simple resource can replace the modal save with `EditAction::save_with`. Reject that setting at boot when the action opens an edit page.
- Get the version through `RecordVersions`, backed by `RecordStore::version`. Pass it to `RecordSave::update`. Map `Stored::Stale` to `Saved::Stale`, report the conflict and discard files staged by the losing write. Verify the form field changes on create, update and delete events in `rust/halogen/tests/store_resource_hooks.rs`.
