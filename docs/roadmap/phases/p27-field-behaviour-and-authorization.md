# P27: Field behaviour, field authorization and validation

- **Status:** review
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** R4
- **Priority:** must-v1 (disabled/read-only enforced on the server; field-level authorization); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T27.1 | **Modifiers:** `disabled()`, `disabled_on(Operation)`, `read_only()` and `visible_on(Operation)`; disabled and read-only fields are dropped from `Form::writable` and `dehydrate` (`crates/halogen/src/form/mod.rs:78-99`). Presentation: `hint`, `hint_icon`, `hidden_label`, `autofocus`, `prefix_icon` and `suffix_icon`. **Field authorization:** `.visible_to(PostPolicy::publish)` and `.editable_by(PostPolicy::change_owner)`, evaluated per request when building the create and edit schema (today it is built without a user: `crates/halogen/src/http/handlers/resources.rs:36,56`) and enforced in validate and writable. | `crates/halogen/src/form/{field,mod}.rs`, `crates/halogen-schema/src/components/field.rs`, `packages/react/src/components/fields/*.tsx` | done |
| T27.2 | **Virtual fields and rules:**<br>- `TextInput::virtual_field("password_confirmation")`, never written;<br>- typed cross-field rules `.confirmed()`, `.same(User::email)`, `.required_if(Post::status, Status::Published)`, `.after(Post::starts_at)`, plus `in`, `not_in`, `gt`..`lte`, `alpha*`, `uuid`, `ip`, `json`, `hex_color`, `multiple_of` and `prohibited*` over laravel-rust constructors (`LR/crates/http/src/validation/rules.rs`), with client hints where HTML can express them;<br>- `.validation_attribute(..)` and `.validation_message(RuleKind, ..)`;<br>- `.unique_where(\|rule\| ..)` (needed by P16). | `crates/halogen/src/form/rules.rs`, `crates/halogen-macros/src/resource.rs:517-546` | done |
| T27.3 | **State hooks:**<br>- public `.format_state(\|v\| ..)` and `.dehydrate_state(\|v\| ..)` as `Arc<dyn Fn + Send + Sync>`;<br>- `DateTimePicker::min_date`, `max_date`, `without_seconds` and `timezone`;<br>- the typed client derivation `.derive_from(Post::title, Derive::Slug)` (`Slug`, `Copy`, `Lowercase`), applied only while the target is untouched;<br>- `disabled_when` enforced on the server (completes T7.1). | `crates/halogen/src/form/field.rs`, `crates/halogen/src/form/fields/date_time_picker.rs`, `packages/react/src/lib/derive.ts` (new) | done |

**T27.2 notes**

- **Virtual fields:** `TextInput::virtual_field(name)` is a `TextInput<M, String>` whose `Field::is_virtual` keeps it out of `Form::writable` and the resource's column check. It is validated and stays in the validated input, so a rule such as `confirmed` reads it, and the View page leaves it out.
- **`in` and `not_in`** are `one_of` and `not_one_of`: `in` is a Rust keyword, and laravel-rust names the rules so.
- **`required_if(column, value)`** is `required_when(field(column).eq(value))`, added to the field's other `required_when` with `or`, so the browser checks it too, rather than `Rule::required_if`, which only the server would check. The other cross-field rules wrap laravel-rust's constructors with the column's name; `gt`..`lte` take number columns, and `after`..`before_or_equal` date columns (`date_rules!` on `DateTimePicker`).
- **Client hints:** `alpha`, `alpha_num`, `alpha_dash`, `uuid` and `hex_color` add a `pattern`, as `regex` does; several patterns combine into lookaheads that each match the whole value. `multiple_of` sets `step` unless `step` set one.
- **Messages:** `RuleKind` names each rule that a modifier adds, which `FieldRules` keeps beside the rule; `validation_message(kind, ..)` replaces it with `Rule::message` (and on `unique`), and `validation_attribute` replaces the `:attribute` label. A `rule(..)` has no kind.
- **`unique_where(|rule| ..)`** takes laravel-rust's `Unique` builder, which `halogen` can't name without a database driver: `halogen::columns!` implements `HasUniqueRule` for the model with `type Unique = laravel::validation::Unique`, so the closure is typed. The field keeps it type-erased, and the resource applies it after ignoring the edited record.

**Acceptance**
- Posting a value for a disabled or non-editable field leaves the column unchanged (feature test).
- A field hidden by `visible_to` is absent from the schema and not validated.
- A `password_confirmation` mismatch returns 422.
- The slug follows the title until the user edits it (E2E).
