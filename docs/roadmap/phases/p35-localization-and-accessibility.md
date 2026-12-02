# P35: Localization and accessibility

- **Status:** todo
- **Effort:** 6.5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`; `docs/research/rust-first-differentiators-2026-12-02.md` (T35.3)

- **Milestone:** M3. Must land before P18.
- **Depends on:** R2, R4
- **Priority:** must-v1 (the key contract, the a11y baseline, and a11y requirements in builder types). T35.3 may slip to should-v1 if the gate slips; its `alt` and `decorative` schema keys are then still reserved before the P18 freeze.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T35.1 | **Key contract.** Every UI and server message goes through keys (`halogen::resources.created`) with an embedded `en` catalog. `Panel::locale(..)` or a resolver closure shares the active catalog; React gets a `t()` helper; hosts add or override with `Panel::translations("vi", include_str!(..))`; `<html lang dir>` follows the locale. laravel-rust has no translation module (see section 1), so this is Halogen-owned and upstream ask U7 is filed. | `crates/halogen/src/i18n/**` (new), `crates/halogen/resources/lang/en.json`, every string site (`crates/halogen/src/http/handlers/*.rs`, `packages/react/src/**`) | todo |
| T35.2 | **A11y.** `aria-sort` on sortable `th` (`packages/react/src/components/data-table.tsx:235-246`); focus on the first invalid field after a 422; a skip-to-content link; a route-change announcement and focus reset after Inertia visits; axe-core in E2E. State a WCAG 2.2 AA target. | `packages/react/src/layouts/app-layout.tsx`, `packages/react/src/components/data-table.tsx`, `examples/demo/e2e/**` | todo |
| T35.3 | **A11y requirements in builder types.** Accessible names and alternatives are required by the builders, not left to audits:<br>- an empty field, column or action label fails at boot, naming the resource and the field (T36.4 folds this into its single boot report);<br>- the rule for builders that later phases add: `Action::icon_button()` needs a label or tooltip (P8 T8.3), and `ImageColumn` (P24 T24.3) and `ImageEntry` (P33 T33.2) need either `alt(..)` or `decorative()`. This task decides whether the image rule is a typestate (a compile error) or a boot check, and documents it for those phases;<br>- optimistic rollbacks and undo or restore results are announced in a polite live region;<br>- focus returns to the trigger after a modal or slide-over closes, and moves to the next row or the caption after a delete. | `crates/halogen/src/panel.rs` (boot check), `packages/react/src/components/live-region.tsx` (new), `packages/react/src/components/ui/dialog.tsx` | todo |

**Acceptance:** `rg` finds no hard-coded user-facing English string outside the `en` catalog (a lint script); a `vi` override changes the toast; axe reports no serious violations on login, index, create, edit and view; a field with an empty label fails at boot with a message naming the resource and the field; closing a modal returns focus to its trigger (E2E).
