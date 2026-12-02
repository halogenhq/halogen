# P35: Localization and accessibility

- **Status:** todo
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3. Must land before P18.
- **Depends on:** R2, R4
- **Priority:** must-v1 (the key contract and the a11y baseline)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T35.1 | **Key contract.** Every UI and server message goes through keys (`halogen::resources.created`) with an embedded `en` catalog. `Panel::locale(..)` or a resolver closure shares the active catalog; React gets a `t()` helper; hosts add or override with `Panel::translations("vi", include_str!(..))`; `<html lang dir>` follows the locale. laravel-rust has no translation module (see section 1), so this is Halogen-owned and upstream ask U7 is filed. | `crates/halogen/src/i18n/**` (new), `crates/halogen/resources/lang/en.json`, every string site (`crates/halogen/src/http/handlers/*.rs`, `packages/react/src/**`) | todo |
| T35.2 | **A11y.** `aria-sort` on sortable `th` (`packages/react/src/components/data-table.tsx:235-246`); focus on the first invalid field after a 422; a skip-to-content link; a route-change announcement and focus reset after Inertia visits; axe-core in E2E. State a WCAG 2.2 AA target. | `packages/react/src/layouts/app-layout.tsx`, `packages/react/src/components/data-table.tsx`, `examples/demo/e2e/**` | todo |

**Acceptance:** `rg` finds no hard-coded user-facing English string outside the `en` catalog (a lint script); a `vi` override changes the toast; axe reports no serious violations on login, index, create, edit and view.
