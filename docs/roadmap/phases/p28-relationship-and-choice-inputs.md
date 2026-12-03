# P28: Relationship and choice inputs

- **Status:** in progress
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** P27, P22 (query scope for options)
- **Priority:** must-v1 (BelongsToMany select); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T28.1 | `Select::belongs_to_many(Post::tags, Tag::name)` on a laravel-rust `BelongsToMany`. After the write, `sync` runs inside the P22 transaction (`LR/docs/model-relationships.md:413-422`), with an exists check per key and the related resource's `view_any`. `CheckboxList` (with a relationship variant), `columns(n)` and `bulk_toggleable()`. | `crates/halogen/src/form/fields/{relation,checkbox_list}.rs`, `crates/halogen-macros/src/resource.rs` (sync) | done |
| T28.2 | `Select::relationship(Post::user_id, User::name)` keeps the foreign-key form, because it writes a column (D21). Relationship select options: `modify_query(\|q, user\| ..)`, `searchable_columns([..])`, `option_label(\|r\| ..)`, `ignore_record()` and `preload()`. Select extras: option groups, `disable_option_when`, `min_items`, `max_items` and `boolean()`. `enum_options()` over a derivable `halogen::HasOptions`/`HasLabel` trait (Filament HasEnum: `F5/packages/forms/src/Components/Concerns/HasEnum.php`), shared with Radio and CheckboxList. | `crates/halogen/src/form/fields/select.rs`, `crates/halogen/src/options.rs` (new), `crates/halogen/src/http/handlers/field_options.rs` | blocked: no lane of this wave took it; relationship option queries, option groups, item limits and `enum_options()` are still to do |
| T28.3 | New inputs:<br>- `ToggleButtons` (shadcn ToggleGroup, per-option color and icon);<br>- `TagsInput` (`List` column, or text with `separator`; `suggestions`);<br>- `KeyValue` (`Json<BTreeMap<String,String>>`);<br>- `ColorPicker` (hex by default with `Rule::hex_color`);<br>- `TimePicker` on `civil::Time` (`LR/crates/database/src/model/column.rs:481`). | `crates/halogen/src/form/fields/{toggle_buttons,tags_input,key_value,color_picker,time_picker}.rs`, `crates/halogen-schema/src/components/*`, `packages/react/src/components/fields/*` | done |

**Acceptance:** demo posts get tags synced through the pivot (feature test, including rollback on a failed sync); options exclude soft-scoped authors; each new input has a feature test and a trybuild bound test.
