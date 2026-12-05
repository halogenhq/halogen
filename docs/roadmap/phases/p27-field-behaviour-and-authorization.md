# P27: Field behaviour, field authorization and validation

- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T27.4–T27.6, and the earlier tasks stay done.
- **Effort:** 5 d (+7 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit additions (T27.4–T27.6) in M6
- **Depends on:** R4
- **Priority:** must-v1 (the maintainer's decision of 2026-12-04 moved every should-v1 item into v1)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T27.1 | **Modifiers:** `disabled()`, `disabled_on(Operation)`, `read_only()` and `visible_on(Operation)`; disabled and read-only fields are dropped from `Form::writable` and `dehydrate` (`crates/halogen/src/form/mod.rs:78-99`). Presentation: `hint`, `hint_icon`, `hidden_label`, `autofocus`, `prefix_icon` and `suffix_icon`. **Field authorization:** `.visible_to(PostPolicy::publish)` and `.editable_by(PostPolicy::change_owner)`, evaluated per request when building the create and edit schema (today it is built without a user: `crates/halogen/src/http/handlers/resources.rs:36,56`) and enforced in validate and writable. | `crates/halogen/src/form/{field,mod}.rs`, `crates/halogen-schema/src/components/field.rs`, `packages/react/src/components/fields/*.tsx` | done |
| T27.2 | **Virtual fields and rules:**<br>- `TextInput::virtual_field("password_confirmation")`, never written;<br>- typed cross-field rules `.confirmed()`, `.same(User::email)`, `.required_if(Post::status, Status::Published)`, `.after(Post::starts_at)`, plus `in`, `not_in`, `gt`..`lte`, `alpha*`, `uuid`, `ip`, `json`, `hex_color`, `multiple_of` and `prohibited*` over laravel-rust constructors (`LR/crates/http/src/validation/rules.rs`), with client hints where HTML can express them;<br>- `.validation_attribute(..)` and `.validation_message(RuleKind, ..)`;<br>- `.unique_where(\|rule\| ..)` (needed by P16). | `crates/halogen/src/form/rules.rs`, `crates/halogen-macros/src/resource.rs:517-546` | done |
| T27.3 | **State hooks:**<br>- public `.format_state(\|v\| ..)` and `.dehydrate_state(\|v\| ..)` as `Arc<dyn Fn + Send + Sync>`;<br>- `DateTimePicker::min_date`, `max_date`, `without_seconds` and `timezone`;<br>- the typed client derivation `.derive_from(Post::title, Derive::Slug)` (`Slug`, `Copy`, `Lowercase`), applied only while the target is untouched;<br>- `disabled_when` enforced on the server (completes T7.1). | `crates/halogen/src/form/field.rs`, `crates/halogen/src/form/fields/date_time_picker.rs`, `packages/react/src/lib/derive.ts` (new) | done |
| T27.4 | **Required marks, validation UX and progress (FRM-05, FRM-06, FRM-19).** A required mark (hidden from assistive technology, with visually hidden "required" text) driven by `required`, `required_on` and live `required_when`, and `.without_required_mark()`; `noValidate` on every panel form, with every error inline in the server's words; `.live_validation()`, with a panel default, on blur over Precognition `Validate-Only`, throttled; a spinner and `aria-busy` on every submit, keeping its width. Demo: Post `title`; Staff `email` (unique); Category `slug`; every save. | `packages/react/src/components/fields/field-label.tsx`, `packages/react/src/components/{resource-form,form-renderer}.tsx`, `crates/halogen/src/form/field.rs`, `crates/halogen/src/http/handlers/resources.rs` (Precognition per field) | todo |
| T27.5 | **State and inputs (FRM-04, FRM-07, FRM-11–FRM-13, FRM-17, FRM-18).** `Derive::{Uppercase, Trim, Template}`; `.trim()` (a panel default, on) and `.strip_characters([..])` before validation; typed extra inputs (`#[derive(halogen::Input)]` on the resource) for every field type, received typed by hooks, replacing `virtual_field(name)` (D36), and `.dehydrated_when_hidden()`; `.after_state_hydrated` and `.mutate_dehydrated_state`; `.default_with(\|user\| ..)` on every field; `Form::disabled_when(..)` and `fn form_locked(record, user) -> Option<String>`; `Panel::form_defaults(FormDefaults::new()..)`. Demo: "Send confirmation email" on the subscriber create form; Issue `send_at` defaulting to next Monday 08:00; the Issue form locked once sent; the demo panel's pickers without seconds. | `crates/halogen/src/form/{field,mod,state}.rs`, `crates/halogen/src/form/fields/text_input.rs`, `crates/halogen/src/panel.rs`, `crates/halogen-macros/src/resource.rs` | todo |
| T27.6 | **Presentation and rules (FRM-08–FRM-10, FRM-14–FRM-16).** `hint_color`, `hint_icon_tooltip` and `Text::markdown(..)` for hints and helper text, sanitized on the server; `.inline_label()` on fields and layouts; typed `below_content` and `after_label` slots; `required_unless`, `required_with`, `required_without` and `required_if_accepted`, evaluated by `Expr`; `starts_with`, `ends_with`, `doesnt_start_with`, `doesnt_end_with`, `not_regex`, `ascii`, `ulid`, `mac_address`, `ipv4`, `ipv6` and `different`; `.after_date(Date::Today)` and `.exists_in(Model::col)` with a scope. Demo: the Post `canonical_url` hint; a counter under Post `excerpt`; inline labels on Settings; Meetup `stream_url` with `.starts_with([..])` instead of `.rule(..)`; a speaker's `email` required with `keynote`; Issue `send_at` after now. | `crates/halogen/src/form/{field,rules}.rs`, `crates/halogen-schema/src/components/field.rs`, `packages/react/src/components/fields/field-label.tsx` | todo |

**T27.2 notes**

- **Virtual fields:** `TextInput::virtual_field(name)` is a `TextInput<M, String>` whose `Field::is_virtual` keeps it out of `Form::writable` and the resource's column check. It is validated and stays in the validated input, so a rule such as `confirmed` reads it, and the View page leaves it out.
- **`in` and `not_in`** are `one_of` and `not_one_of`: `in` is a Rust keyword, and laravel-rust names the rules so.
- **`required_if(column, value)`** is `required_when(field(column).eq(value))`, added to the field's other `required_when` with `or`, so the browser checks it too, rather than `Rule::required_if`, which only the server would check. The other cross-field rules wrap laravel-rust's constructors with the column's name; `gt`..`lte` take number columns, and `after`..`before_or_equal` date columns (`date_rules!` on `DateTimePicker`).
- **Client hints:** `alpha`, `alpha_num`, `alpha_dash`, `uuid` and `hex_color` add a `pattern`, as `regex` does; several patterns combine into lookaheads that each match the whole value. `multiple_of` sets `step` unless `step` set one.
- **Messages:** `RuleKind` names each rule that a modifier adds, which `FieldRules` keeps beside the rule; `validation_message(kind, ..)` replaces it with `Rule::message` (and on `unique`), and `validation_attribute` replaces the `:attribute` label. A `rule(..)` has no kind.
- **`unique_where(|rule| ..)`** takes laravel-rust's `Unique` builder, which `halogen` can't name without a database driver: `halogen::columns!` implements `HasUniqueRule` for the model with `type Unique = laravel::validation::Unique`, so the closure is typed. The field keeps it type-erased, and the resource applies it after ignoring the edited record.

**T27.6 notes**

- **A time to come:** `.after_date(Date::Now)` on a `DateTimePicker` compares with the current time, as Laravel's `after:now`, which laravel-rust 0.2.0 has no rule for (U46: `after_today` compares dates in UTC). Demo: Publish's "Schedule instead" (`SchedulePost::publish_on`, `src/admin/actions/schedule_post.rs`), which checks for a time to come in `handle` until then.

**Acceptance**
- Posting a value for a disabled or non-editable field leaves the column unchanged (feature test).
- A field hidden by `visible_to` is absent from the schema and not validated.
- A `password_confirmation` mismatch returns 422.
- The slug follows the title until the user edits it (E2E).

**Acceptance of the v1 audit additions**
- An empty required title shows the inline error, never the browser's bubble, and the label carries the mark (E2E).
- A blurred Staff `email` that is taken shows the error before submit, through one Precognition request that writes nothing.
- A whitespace-only title is trimmed and fails `required` (feature test).
