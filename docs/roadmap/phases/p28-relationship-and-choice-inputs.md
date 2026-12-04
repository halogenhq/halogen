# P28: Relationship and choice inputs

- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T28.4–T28.5, and the earlier tasks stay done.
- **Effort:** 6 d (+8 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit additions (T28.4–T28.5) in M6
- **Depends on:** P27, P22 (query scope for options)
- **Priority:** must-v1 (the maintainer's decision of 2026-12-04 moved every should-v1 item into v1)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T28.1 | `Select::belongs_to_many(Post::tags, Tag::name)` on a laravel-rust `BelongsToMany`. After the write, `sync` runs inside the P22 transaction (`LR/docs/model-relationships.md:413-422`), with an exists check per key and the related resource's `view_any`. `CheckboxList` (with a relationship variant), `columns(n)` and `bulk_toggleable()`. | `crates/halogen/src/form/fields/{relation,checkbox_list}.rs`, `crates/halogen-macros/src/resource.rs` (sync) | done |
| T28.2 | `Select::relationship(Post::user_id, User::name)` keeps the foreign-key form, because it writes a column (D21). Relationship select options: `modify_query(\|q, user\| ..)`, `searchable_columns([..])`, `option_label(\|r\| ..)`, `ignore_record()` and `preload()`. Select extras: option groups, `disable_option_when`, `min_items`, `max_items` and `boolean()`. `enum_options()` over a derivable `halogen::HasOptions`/`HasLabel` trait (Filament HasEnum: `F5/packages/forms/src/Components/Concerns/HasEnum.php`), shared with Radio and CheckboxList. | `crates/halogen/src/form/fields/select.rs`, `crates/halogen/src/options.rs` (new), `crates/halogen/src/http/handlers/field_options.rs` | done |
| T28.3 | New inputs:<br>- `ToggleButtons` (shadcn ToggleGroup, per-option color and icon);<br>- `TagsInput` (`List` column, or text with `separator`; `suggestions`);<br>- `KeyValue` (`Json<BTreeMap<String,String>>`);<br>- `ColorPicker` (hex by default with `Rule::hex_color`);<br>- `TimePicker` on `civil::Time` (`LR/crates/database/src/model/column.rs:481`). | `crates/halogen/src/form/fields/{toggle_buttons,tags_input,key_value,color_picker,time_picker}.rs`, `crates/halogen-schema/src/components/*`, `packages/react/src/components/fields/*` | done |
| T28.4 | **Option modals and table pickers (FLD-14–FLD-16, FLD-18).** `.create_option_form()` (the related resource's form), `.create_option_form_with(..)` and `.edit_option_form()`, authorized by the related resource's policy and saved through its write path, selecting the new key; `.table_select::<R>()` opening the related table in a dialog with its search, filters and sort, policy-scoped; `MorphToSelect` once laravel-rust exposes morph relations (verify; otherwise an upstream ask and the "Not placed" list); "Showing 50 of N, type to search" and load-more on relationship selects. Demo: Post `tags` and Meetup `venue_id` create inline; Comment `post_id` as a table select. | `crates/halogen/src/form/fields/{relation,select,morph_to_select}.rs`, `packages/react/src/components/fields/{select,table-select}.tsx` | todo |
| T28.5 | **Choice options (FLD-13, FLD-17, FLD-19–FLD-26).** `Select` `options_limit`, `search_debounce`, messages, `without_selectable_placeholder()`, position, wrapping, affixes and typed rich options; `search_results_using` and `option_label_using`; reorderable multiple selects and `pivot_data`; `CheckboxList` search, descriptions, disabled options, item counts and grid direction; `Radio` and `ToggleButtons` disabled options, columns, tooltips, size, hidden labels (which require tooltips by type) and full width; `KeyValue` locks, reordering and typed values; `TagsInput` prefix, suffix, reordering, split keys, color, counts and `tag_rules`; `ColorPicker` formats, alpha and swatches; `Select::tree(..)`. Demo: Post `reviewer_id` with avatars; Meetup `languages` reordered; Staff Beats with descriptions; Post `visibility`; Venue `amenities` and `details`; Meetup `topics`; Category `color` swatches and `parent_id` as a tree. | `crates/halogen/src/form/fields/{select,checkbox_list,radio,toggle_buttons,key_value,tags_input,color_picker,tree_select}.rs` (tree new), their `.tsx` files | todo |

**Acceptance:** demo posts get tags synced through the pivot (feature test, including rollback on a failed sync); options exclude soft-scoped authors; each new input has a feature test and a trybuild bound test.

**Acceptance of the v1 audit additions**
- A tag created from the post form is saved through the tag resource's policy and selected, and a user without `create` on tags sees no create button (feature test).
- A disabled radio option posted directly gets a 422.
