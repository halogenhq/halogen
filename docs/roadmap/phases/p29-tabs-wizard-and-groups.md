# P29: Layouts II: Tabs, Wizard, Fieldset, Group

- **Status:** review
- **Effort:** 4 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** R4, P6 (T6.7), P27 (`editable_by`)
- **Priority:** must-v1 (Tabs); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T29.1 | `Tabs::new().tab(Tab::new("Details").icon(..).components((..)))`, with an error badge on tabs that contain invalid fields, `?tab=` persistence and vertical tabs. | `crates/halogen/src/form/layouts/tabs.rs`, `crates/halogen-schema/src/components/tabs.rs`, `packages/react/src/components/layouts/tabs.tsx` | done |
| T29.2 | `Fieldset` and `Group` (no chrome; columns, span and visibility only), plus `Callout` (shadcn Alert). | `crates/halogen/src/form/layouts/{fieldset,group,callout}.rs`, matching schema and React files | done |
| T29.3 | `Wizard::new().step(Step::new("Account").components(..))`. Each step is validated on the server against only its fields over the Precognition protocol on the existing `store` and `update` routes (D29):<br>- a request with `Precognition: true` and `Precognition-Validate-Only: <step fields>` authorizes first (policy and `editable_by`), then validates, then stops before any write;<br>- it answers 204 with `Precognition: true` and `Precognition-Success: true`, or 422 with `{ errors }`;<br>- the route is throttled;<br>- the client is Inertia's `useForm(..).withPrecognition(..)` (`IN/packages/react/package.json:94`, laravel-precognition);<br>- submit happens on the last step, and the step is kept in the URL.<br>The same mechanism later powers per-field live validation (a should-v1 P27 follow-up). | `crates/halogen/src/form/layouts/wizard.rs`, `crates/halogen/src/http/precognition.rs` (new), `crates/halogen/src/http/handlers/resources.rs`, `packages/react/src/components/layouts/wizard.tsx` | done |

**Acceptance:** a 422 on a field in an inactive tab badges that tab; a wizard step with invalid input does not advance and makes one Precognition request, which writes nothing; a Precognition request from a user who can't create gets 403.
