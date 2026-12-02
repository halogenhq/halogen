# P3: Core field types (v0.1)

- **Milestone:** M1
- **Status:** review (all lanes merged on `phase/p3`; integration checks and E2E passed 2026-12-02)
- **Depends on:** P2
- **Effort:** 3–4 d (calendar, run in parallel)
- **Branch:** `phase/P3`
- **Mode:** fan-out, one lane per field, all in wave 1

## Lane template

Every lane fills in only the files listed for it. P1 already scaffolded and exported them.

- **Rust builder:** `crates/halogen/src/form/fields/<name>.rs`. It holds the typed `new(Column<M, T>)` bounds, the modifiers, the schema and the rules.
- **React component:** `packages/react/src/components/fields/<component>.tsx`. Use shadcn primitives (`npx shadcn@4.23.1 add <x>` only if the primitive is missing; note it in the commit), with `Field`, `FieldLabel` and `FieldError`.
- **Demo:** use the field in `examples/demo/src/admin/resources/posts.rs`. If two lanes touch this file, append only the single line inside the `form.schema((...))` tuple; the integrator resolves the order.
- **Tests:** a feature test in `examples/demo/tests/admin_fields.rs` (one `#[laravel::test]` per field; append only) and a `trybuild` case for the type bound.

## Lanes

| Task | Field | Column type bound | Notable behaviour | Status |
|---|---|---|---|---|
| T3.1 | `TextInput` | text types (`String`, `Option<String>`) | `email()`, `password()`, `tel()`, `url()` variants; `prefix`/`suffix`; `max_length` hint | done |
| T3.2 | `Textarea` | text | `rows`, `autosize` | done |
| T3.3 | `Select` | any `T: Serialize + DeserializeOwned` | static `options([(value, label)])`, `searchable`, `multiple` for `Vec<T>` (JSON columns) | done |
| T3.4 | `Toggle` | `bool` | `on_label`/`off_label`, inline layout | done |
| T3.5 | `DateTimePicker` | `Timestamp`, `Option<Timestamp>`, `Date` | timezone display; `without_time()` for dates; ISO strings on the wire | done |
| T3.6 | `Select::relationship(Post::user_id, User::name)` (exists since P2; P3 adds the options endpoint and UI) | belongs-to key column | Server-side search endpoint `GET {panel}/{resource}/fields/{field}/options?search=` (new resource-oriented module `http/handlers/field_options.rs`, action `index`), preload the selected label, policy `view_any` on the related model | done |

T3.6 also owns `crates/halogen/src/http/handlers/field_options.rs` and the single route line in `routes.rs`.

## Acceptance (each lane)

- The field renders in light and dark mode.
- Validation errors show inline.
- A wrong column type fails to compile.
- The feature test passes.

## Integration checks

The P1 checks, plus an E2E run that creates and edits a `Post` using all six fields.
