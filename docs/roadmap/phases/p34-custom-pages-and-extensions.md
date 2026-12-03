# P34: Custom pages and host React extensions

- **Status:** review
- **Effort:** 7 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3. Must land before P18 (schema freeze).
- **Depends on:** R2, P23
- **Priority:** must-v1
- **Goal:** what Filament's feat/inertia-pages attempts (`FIP/docs/06-navigation/02-custom-pages.md:23-47`), done natively inside one SPA with typed props, plus the custom field, column and entry contract modeled on `JsField` (`F5/packages/forms/docs/22-custom-fields.md:301-660`).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T34.1 | **Schema pages, zero Node.** `#[halogen::page(slug = "settings", policy = SettingsPolicy::view)] impl SettingsPage { fn components(..) }` composes fields, tables, widgets and actions, with an optional typed submit handler. It renders as `Halogen/Pages/Show` and gets a nav item. This also covers singular resources and settings. | `crates/halogen-macros/src/page.rs` (new), `crates/halogen/src/page.rs` (new), `crates/halogen/src/routes.rs`, `packages/react/src/pages/Pages/Show.tsx` | done |
| T34.2 | **Library exports.** `@halogenhq/react` gains `exports` for `AppLayout`, the `LayoutProps` contract, `DataTable`, `FormRenderer`, the hooks and the generated types (`packages/react/package.json` has no `exports` today). | `packages/react/package.json`, `packages/react/src/index.ts` (new), `packages/react/vite.lib.config.ts` (new) | done |
| T34.3 | **Host registry.** `Panel::asset_module("/build/halogen-extensions.js")`; inside it, `registerHalogenComponent('MapPicker', lazy(() => import(..)))` and `registerHalogenPage('Reports', ..)`. The renderers look up the registry before `UnknownComponent` (`packages/react/src/components/form-renderer.tsx:41-45`). On the Rust side, a `CustomField`/`CustomColumn`/`CustomEntry` trait with `type Props: Serialize + TS`, exported by ts-rs into the host's `resources/js/halogen/*.gen.ts`. Generators: `make:halogen-page --react` and `make:halogen-component`. | `packages/react/src/lib/registry.ts` (new), `crates/halogen/src/custom.rs` (new), `crates/halogen/src/console/{make_page,make_component}.rs` (new) | done |

**Acceptance:** a demo schema page works with no Node; a demo host React page renders inside the persistent layout with no document swap (E2E checks that the sidebar does not remount); a host map field receives typed props and round-trips its value.
