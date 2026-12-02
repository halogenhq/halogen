# R4: Form state, P6 vocabulary and page defaults

- **Status:** todo
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M2 (redo)
- **Depends on:** R2

| Task | Scope | Owns | Status |
|---|---|---|---|
| R4.1 | **Controlled form store.** Use one Inertia `useForm` keyed by field name with JSON values (multipart only when a file is present, later in P30). Field components become `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, which is also the future plugin-field contract. Remove `readInputs`, `defaultValue` and the `transformFormData` type fix-ups. The P7 evaluator (`lib/expr.ts`) reads the store. Errors are linked with `aria-describedby`. `isDirty` is exposed for P23's unsaved-changes guard. | `packages/react/src/components/{resource-form,form-renderer}.tsx`, `packages/react/src/components/fields/*.tsx`, `packages/react/src/lib/form-store.ts` (new), Vitest specs | todo |
| R4.2 | **TextInput on numeric columns.** A sealed `TextInputValue` covers `String`, `PasswordHash`, `i16`/`i32`/`i64`/`f32`/`f64` and their `Option`s. A numeric column emits `type=number`, the input mode and the numeric/integer rule. Add `min_value`, `max_value` (laravel-rust `Rule::min_value`/`max_value`) and `step`, plus `revealable()` (valid only after `password()`). **Toggle:** replace `on_label`/`off_label` with `on_icon`, `off_icon`, `on_color`, `off_color` and `inline`. | `crates/halogen/src/form/fields/{text_input,toggle}.rs`, `crates/halogen/src/model_column.rs`, `crates/halogen-schema/src/components/{text_input,toggle}.rs`, `crates/halogen/tests/ui/*` | todo |
| R4.3 | **TextEntry (replaces Placeholder) plus Hidden.** `TextEntry::new(Post::slug)` and `TextEntry::state(\|record\| ..)` are display-only and never dehydrated. They live in a shared `entries` module so P33 reuses them. Hidden carries a docs note that its value is client-controlled. | `crates/halogen/src/entries/{mod,text_entry}.rs` (new), `crates/halogen/src/form/fields/hidden.rs`, `crates/halogen-schema/src/components/{text_entry,hidden}.rs`, `packages/react/src/components/entries/text-entry.tsx` | todo |
| R4.4 | **Page defaults.** `store` returns the new key and redirects to `/{slug}/{key}/edit` when `update` allows it, otherwise to the index. `update` redirects back to edit, or to the index if the user can no longer edit. Title "Create {Model Label}", button "Create", "Save changes" kept (`F5/packages/panels/resources/lang/en/resources/pages/create-record.php:5,18-20`). Check that the T6.7 Section/Grid schema actually nests children, and fix P6's wording. | `crates/halogen/src/http/handlers/resources.rs`, `packages/react/src/pages/Resources/{Create,Edit}.tsx` | todo |

**Acceptance**
- Toggling `published` in the demo shows `published_at` with no request, now driven by the store (the existing P7 E2E passes).
- A Vitest suite covers each field renderer's `value`/`onChange`.
- `TextInput::new(Post::views).numeric().min_value(0)` compiles. `.min_value` on a text column fails (trybuild).
- `TextInput::new(User::password).password().revealable()` renders a reveal button.
- No `NumberInput`, `Password` or `Placeholder` symbol exists.
- After create the browser lands on edit with a "Created." toast; after save it stays on edit (feature tests).

---

## 4. Parity summary per area

Counts are per report and use the reports' own classifications. Items overlap across reports (for example the View page appears in four), so the columns are not additive across rows.

| Area (report) | Items | done | planned | partial | missing | wrong | outdated |
|---|---|---|---|---|---|---|---|
| Forms / schemas | 56 | 6 | 7 | 9 | 30 | 3 | 1 |
| Tables / query builder | 67 | 7 | 3 | 12 | 39 | 3 | 3 |
| Actions, infolists, notifications, widgets | 64 | 0 | 11 | 9 | 42 | 1 | 1 |
| Panels (resources, nav, theming, auth, tenancy, plugins, i18n) | 61 | 10 | 10 | 10 | 28 | 3 | 0 |
| DX, quality, security, a11y | 40 | 8 | 6 | 9 | 16 | 1 | 0 |
| Filament 6.x direction / inertia-pages | 28 | 6 | 4 | 4 | 8 | 1 | 5 |
| Audit of shipped P0–P5 | 55 | 14 | 1 | 12 | 14 | 8 | 6 |

The one item the Expr report counted as `outdated` (`Expr`) is resolved on the integration branch.

**Read-out:**
- Halogen's shipped core (typed builders, compile-time policies, whitelisted query state, per-record bulk delete, a cursor-safe sort, an embedded bundle, drift checks) is solid and often stricter than Filament.
- The gaps fall into three groups:
  - (a) security and contract defects in shipped code, handled by R1 and R2;
  - (b) a stale vocabulary, handled by R3 and R4;
  - (c) breadth. Most of the parity set is still missing: View page and infolists, file and rich-text inputs, repeaters, custom pages and components, i18n, and table breadth.

---

## 5. New phases (P22+) and growth of existing phases

Must-v1 and should-v1 gaps not covered by any existing phase or task. Priorities are the reports'; where they disagree I take the higher and say why.
