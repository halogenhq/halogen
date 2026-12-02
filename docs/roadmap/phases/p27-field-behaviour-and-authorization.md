# P27: Field behaviour, field authorization and validation

- **Status:** todo
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** R4
- **Priority:** must-v1 (disabled/read-only enforced on the server; field-level authorization); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T27.1 | **Modifiers:** `disabled()`, `disabled_on(Operation)`, `read_only()` and `visible_on(Operation)`; disabled and read-only fields are dropped from `Form::writable` and `dehydrate` (`crates/halogen/src/form/mod.rs:78-99`). Presentation: `hint`, `hint_icon`, `hidden_label`, `autofocus`, `prefix_icon` and `suffix_icon`. **Field authorization:** `.visible_to(PostPolicy::publish)` and `.editable_by(PostPolicy::change_owner)`, evaluated per request when building the create and edit schema (today it is built without a user: `crates/halogen/src/http/handlers/resources.rs:36,56`) and enforced in validate and writable. | `crates/halogen/src/form/{field,mod}.rs`, `crates/halogen-schema/src/components/field.rs`, `packages/react/src/components/fields/*.tsx` | todo |
| T27.2 | **Virtual fields and rules:**<br>- `TextInput::virtual_field("password_confirmation")`, never written;<br>- typed cross-field rules `.confirmed()`, `.same(User::email)`, `.required_if(Post::status, Status::Published)`, `.after(Post::starts_at)`, plus `in`, `not_in`, `gt`..`lte`, `alpha*`, `uuid`, `ip`, `json`, `hex_color`, `multiple_of` and `prohibited*` over laravel-rust constructors (`LR/crates/http/src/validation/rules.rs`), with client hints where HTML can express them;<br>- `.validation_attribute(..)` and `.validation_message(RuleKind, ..)`;<br>- `.unique_where(\|rule\| ..)` (needed by P16). | `crates/halogen/src/form/rules.rs`, `crates/halogen-macros/src/resource.rs:517-546` | todo |
| T27.3 | **State hooks:**<br>- public `.format_state(\|v\| ..)` and `.dehydrate_state(\|v\| ..)` as `Arc<dyn Fn + Send + Sync>`;<br>- `DateTimePicker::min_date`, `max_date`, `without_seconds` and `timezone`;<br>- the typed client derivation `.derive_from(Post::title, Derive::Slug)` (`Slug`, `Copy`, `Lowercase`), applied only while the target is untouched;<br>- `disabled_when` enforced on the server (completes T7.1). | `crates/halogen/src/form/field.rs`, `crates/halogen/src/form/fields/date_time_picker.rs`, `packages/react/src/lib/derive.ts` (new) | todo |

**Acceptance**
- Posting a value for a disabled or non-editable field leaves the column unchanged (feature test).
- A field hidden by `visible_to` is absent from the schema and not validated.
- A `password_confirmation` mismatch returns 422.
- The slug follows the title until the user edits it (E2E).
