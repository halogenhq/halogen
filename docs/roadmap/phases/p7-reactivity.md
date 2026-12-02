# P7: Field conditions and dependent options

- **Milestone:** M3
- **Status:** review
- **Depends on:** P5; T7.3 also depends on R4

Visibility, required and disabled state are evaluated in the browser without a server round trip. The server evaluates the same expressions when validating. Filament expresses this with JavaScript strings (`hiddenJs`) that its server ignores. Halogen uses one typed expression on both sides (D23), so `visible_when`, `required_when`, `disabled_when` and `derive_from` are Halogen's own names.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T7.1 | `field(Post::published).is_true()`, `.eq(v)`, `.is_in(..)`, `.filled()` and `.and()`/`.or()`/`.not()` build `Expr`, which drives `visible_when`, `hidden_when`, `required_when` and `disabled_when`.<br>- The server resolves conditions against the effective values, with create defaults applied first.<br>- Hidden and disabled fields are neither required nor written.<br>- A cycle of conditions is rejected when the form is checked at boot. | `crates/halogen/src/form/{expr,rules,input}.rs` | done |
| T7.2 | `packages/react/src/lib/expr.ts` evaluates conditions over live form values. Rust and TypeScript share one fixture, `fixtures/expr-cases.json`. | `packages/react/src/lib/expr.ts`, `form-renderer.tsx` | done |
| T7.3 | Dependent options: `Select::new(Post::city_id).options_from(Post::country_id, \|country: i64\| async move { .. })`. The closure returns `(value, label)` pairs for the parent's value, typed by the parent column through `ParentValue` (an `Option` column's inner type), so it covers a database query and a static mapping alike, as Filament's `options(fn (Get $get) => ..)` does.<br>- Options come from the field-options endpoint, called with the parent value (`?parent=`).<br>- The client debounces requests and clears stale values.<br>- The server checks `exists` together with the parent scope: it reruns the closure for the parent value it writes (or the record's) and rejects a choice outside it, except on an edit that keeps both. An edit that changes only the parent checks the choice the record keeps, so a category can't change under another's subcategory.<br>- Runs on R4's form store. | `form/fields/select.rs`, `http/handlers/field_options.rs`, `fields/select.tsx` | done |

## Acceptance

- In the demo, `published_at` shows only while `published` is on, with no request while toggling (E2E).
- A request that omits a defaulted controller can't write a disabled field or skip a required one (feature tests).
- A cyclic condition fails `Form::check`.
- The Rust and TypeScript evaluators agree on every shared case.
