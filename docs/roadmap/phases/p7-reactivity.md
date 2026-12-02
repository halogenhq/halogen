# P7: Client-side reactivity

- **Milestone:** M2
- **Status:** todo
- **Depends on:** P5
- **Effort:** 3 d
- **Branch:** `phase/P7`
- **Mode:** two lanes (Rust expression builder, React evaluator) in wave 1, then dependent options in wave 2

## Goal

This is differentiator #2: visibility, required state and disabled state are evaluated in React with no server round trip.

## Tasks

| Task | Lane | Scope | Status |
|---|---|---|---|
| T7.1 | Rust | `halogen::form::field(Post::published).is_true()`, `.eq(v)`, `.is_in([...])`, `.filled()`, and `.and()`/`.or()`/`.not()` build `halogen_schema::Expr`. Modifiers: `visible_when`, `hidden_when`, `required_when`, `disabled_when`. The server applies the same expression when validating, so hidden fields are not required and are dropped from writes. | todo |
| T7.2 | React | `packages/react/src/lib/expr.ts`, a pure evaluator over the form's live values, with unit tests in Vitest. The form renderer reacts to field changes. | todo |
| T7.3 | Both (wave 2) | Dependent options: `Select::new(Post::city_id).options_from(Post::country_id, …)` uses the T3.6 options endpoint with the parent value. The client debounces requests and clears stale values. | todo |

## Acceptance

- The demo `Post` form shows `published_at` only when `published` is on, with no network request while toggling (checked by E2E).
- The server ignores a hidden field's rules.
- The Rust evaluator and the TS evaluator agree on a shared table of test cases. The test cases are a JSON fixture used by both.

## Additions from the parity research

- **T7.1:** `disabled_when` also removes the field from writes (finished in T27.3). Conditions resolve against the effective values, with create defaults applied first, and a cyclic condition schema is rejected at boot. Both were fixed after the Codex review of 2026-12-02.
- **T7.3:** runs after R4's form store. The server re-applies the parent's scope during validation, checking both `exists` and the scope.
- `visible_when` and `derive_from` are Halogen-owned names. Filament uses JS strings for these, and Halogen deliberately doesn't copy that.
