# P29: Layouts II: Tabs, Wizard, Fieldset, Group

- **Status:** todo
- **Effort:** 4 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M2
- **Depends on:** R4, P6 (T6.7)
- **Priority:** must-v1 (Tabs); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T29.1 | `Tabs::new().tab(Tab::new("Details").icon(..).components((..)))`, with an error badge on tabs that contain invalid fields, `?tab=` persistence and vertical tabs. | `crates/halogen/src/form/layouts/tabs.rs`, `crates/halogen-schema/src/components/tabs.rs`, `packages/react/src/components/layouts/tabs.tsx` | todo |
| T29.2 | `Fieldset` and `Group` (no chrome; columns, span and visibility only), plus `Callout` (shadcn Alert). | `crates/halogen/src/form/layouts/{fieldset,group,callout}.rs`, matching schema and React files | todo |
| T29.3 | `Wizard::new().step(Step::new("Account").components(..))`. Each step is validated on the server against only its fields through `POST {panel}/{resource}/validations` (action `store`); submit happens on the last step; the step is kept in the URL. | `crates/halogen/src/form/layouts/wizard.rs`, `crates/halogen/src/http/handlers/validations.rs` (new), `packages/react/src/components/layouts/wizard.tsx` | todo |

**Acceptance:** a 422 on a field in an inactive tab badges that tab; a wizard step with invalid input does not advance and makes one validate request.
