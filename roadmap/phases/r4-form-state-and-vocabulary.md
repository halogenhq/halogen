# R4: Form state, P6 vocabulary and page defaults

- **Status:** done
- **Effort:** 5 d
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M2 (redo)
- **Depends on:** R2

| Task | Scope | Owns | Status |
|---|---|---|---|
| R4.1 | **Controlled form store.** Use one Inertia `useForm` keyed by field name with JSON values (multipart only when a file is present, later in P30). Field components become `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, which is also the future plugin-field contract. Remove `readInputs`, `defaultValue` and the `transformFormData` type fix-ups. The P7 evaluator (`lib/expr.ts`) reads the store. Errors are linked with `aria-describedby`. `isDirty` is exposed for P23's unsaved-changes guard. | `packages/react/src/components/{resource-form,form-renderer}.tsx`, `packages/react/src/components/fields/*.tsx`, `packages/react/src/lib/form-store.ts` (new), Vitest specs | done |
| R4.2 | **TextInput on numeric columns.** A sealed `TextInputValue` covers `String`, `PasswordHash`, `i16`/`i32`/`i64`/`f32`/`f64` and their `Option`s. A numeric column emits `type=number`, the input mode and the numeric/integer rule. Add `min_value`, `max_value` (laravel-rust `Rule::min_value`/`max_value`) and `step`, plus `revealable()` (valid only after `password()`). **Toggle:** replace `on_label`/`off_label` with `on_icon`, `off_icon`, `on_color`, `off_color` and `inline`. | `crates/halogen/src/form/fields/{text_input,toggle}.rs`, `crates/halogen/src/model_column.rs`, `crates/halogen-schema/src/components/{text_input,toggle}.rs`, `crates/halogen/tests/ui/*` | done |
| R4.3 | **TextEntry (replaces Placeholder) plus Hidden.** `TextEntry::new(Post::slug)` and `TextEntry::state(\|record\| ..)` are display-only and never dehydrated. They live in a shared `entries` module so P33 reuses them. Hidden carries a docs note that its value is client-controlled. | `crates/halogen/src/entries/{mod,text_entry}.rs` (new), `crates/halogen/src/form/fields/hidden.rs`, `crates/halogen-schema/src/components/{text_entry,hidden}.rs`, `packages/react/src/components/entries/text-entry.tsx` | done |
| R4.4 | **Page defaults.** `store` returns the new key and redirects to `/{slug}/{key}/edit` when `update` allows it, otherwise to the index. `update` redirects back to edit, or to the index if the user can no longer edit. Title "Create {Model Label}", button "Create", "Save changes" kept (`F5/packages/panels/resources/lang/en/resources/pages/create-record.php:5,18-20`). Check that the T6.7 Section/Grid schema actually nests children, and fix P6's wording. | `crates/halogen/src/http/handlers/resources.rs`, `packages/react/src/pages/Resources/{Create,Edit}.tsx` | done |

**Acceptance**
- Toggling `published` in the demo shows `published_at` with no request, now driven by the store (the existing P7 E2E passes).
- A Vitest suite covers each field renderer's `value`/`onChange`.
- `TextInput::new(Post::views).numeric().min_value(0)` compiles. `.min_value` on a text column fails (trybuild).
- `TextInput::new(User::password).password().revealable()` renders a reveal button.
- No `NumberInput`, `Password` or `Placeholder` symbol exists.
- After create the browser lands on edit with a "Created." toast; after save it stays on edit (feature tests).
