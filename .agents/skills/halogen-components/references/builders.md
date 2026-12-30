# The Rust builder

Paths start at `rust/halogen/src/` unless they name another directory.

## Make invalid declarations fail early

Bind a model column with `C: ModelColumn<M>`. Constrain `C::Value` to the supported values in `model_column.rs`, such as `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` or `Code`. Check a sibling component for a narrower bound like `Colors` or `EntryItems`. Trace `FormValue` in `form/input.rs` through decoding and validation so the wire value fits the Rust input.

Use a typed argument for each relationship or operation.

- Read through a relation with `TextColumn::relationship(Post::user, User::name)`. Bind a foreign key for input with `Select::relationship(Post::category_id, Category::name)`.
- For `Repeater::has_many(Meetup::agenda_items)`, type the item form over the child. For `Repeater::belongs_to_many(User::categories, Category::name)`, the leading select chooses the related record and the rest of the item edits the join row. Check uniqueness, existence and the offered choices. Synchronize the links inside the owner's save transaction. See `form/fields/repeater_relationship.rs`.
- Refer to an action by type, as in `suffix_action::<A>()` or `AiAccess::read().action::<Publish>()`. Use the panel type in a cross-panel URL such as `DraftResource::url_in::<Write>(ResourcePage::Index)`.
- Accept query behavior through a closure. Offer `scope` for a closure over the query alone and `query_with` for one that also takes the user, as `Tab` does. Compare `TernaryFilter::query` with `query_with`, `Sort::named` with `order_with` and `Table::search_with`. The caller's method name has no place on the wire.

Add a useful `#[diagnostic::on_unimplemented]` to a bound a caller can miss. Show the supported declaration in the message and cover the failure in `rust/halogen/tests/ui/`. A macro argument error belongs at its span with a case in `rust/halogen-macros/tests/ui/`.

## Share setters

Rust setters consume `self` and return `Self`. Add shared behavior to the macro that already supplies the neighboring setters. Document it once. Public types implement `Debug`. Leave closures out of the output with `finish_non_exhaustive`.

| Kind                       | Shared implementation                                                                                                                          |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Field                      | `field!` in `form/field/macros.rs`, with `derived!`, `trimmed!`, `modifiers!`, `text_rules!`, `date_rules!` and `affix_actions!` as applicable |
| Layout or content          | `visibility!` and `content!` in `form/layouts/mod.rs`                                                                                          |
| Column                     | `column!` in `table/column.rs` and `editable!` in `table/columns/mod.rs`                                                                       |
| Filter or query constraint | `filter!` in `table/filter.rs` and `constraint!` in `table/filters/query_builder.rs`                                                           |
| Entry                      | `entry!`, `entry_component!` and `form_entry!` in `entries/mod.rs`                                                                             |
| Action trigger             | `trigger_methods!` and `trigger_style_methods!` in `action/trigger.rs`                                                                         |

For a field, follow the stored `Field` through its spec and `to_builtin`. Check how the same setting behaves when that field is inside a layout, repeater, builder block, modal or read-only page.

## Resolve labels in the request

Accept `impl Into<Label>` for user-facing text. Keep the label until the request chooses a locale. The caller passes English text, which the application's `lang` files translate. Custom props can hold `Label` in Rust or `i18n.Label` in Go. Preserve the label for a queued action and its toast. Keep instructions and descriptions meant only for a model separate from interface messages.

Core's `packages/core/lang/en.json` defines the keys and English fallback. Supply the complete Vietnamese messages in `packages/core/lang/vi.json` in the same change. Translate announcements, empty states and accessible names too. Keep interpolation variables consistent and use `.other` for Vietnamese counts. CI copies both catalogs into each implementation. Each implementation can offer `vi` without a host translation file. The host may override individual messages.

A label's words come from Laravel's `lang` files, by their English text. An official plugin ships `lang/vi.json` (D82). `halogen:doctor` lists the labels that a panel's locale leaves in English.

## Size by container

Take `impl Into<Responsive<T>>` for spans, starts and orders, and `impl Into<Columns>` for grids. Use `ContainerSize` for the space available to the component. The schema crate expands a bare count in `components/responsive.rs`. Reserve `ScreenSize` for decisions about the viewport, such as the sidebar.
