# P34: Custom pages and host React extensions

- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T34.4–T34.5, and the earlier tasks stay done.
- **Effort:** 7 d (+7 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit additions (T34.4–T34.5) in M6
- **Depends on:** R2, P23
- **Priority:** must-v1
- **Goal:** what Filament's feat/inertia-pages attempts (`FIP/docs/06-navigation/02-custom-pages.md:23-47`), done natively inside one SPA with typed props, plus the custom field, column and entry contract modeled on `JsField` (`F5/packages/forms/docs/22-custom-fields.md:301-660`).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T34.1 | **Schema pages, zero Node.** `#[halogen::page(slug = "settings", policy = SettingsPolicy::view)] impl SettingsPage { fn components(..) }` composes fields, tables, widgets and actions, with an optional typed submit handler. It renders as `Halogen/Pages/Show` and gets a nav item. This also covers singular resources and settings. | `crates/halogen-macros/src/page.rs` (new), `crates/halogen/src/page.rs` (new), `crates/halogen/src/routes.rs`, `packages/react/src/pages/Pages/Show.tsx` | done |
| T34.2 | **Library exports.** `@halogenhq/react` gains `exports` for `AppLayout`, the `LayoutProps` contract, `DataTable`, `FormRenderer`, the hooks and the generated types (`packages/react/package.json` has no `exports` today). | `packages/react/package.json`, `packages/react/src/index.ts` (new), `packages/react/vite.lib.config.ts` (new) | done |
| T34.3 | **Host registry.** `Panel::asset_module("/build/halogen-extensions.js")`; inside it, `registerHalogenComponent('MapPicker', lazy(() => import(..)))` and `registerHalogenPage('Reports', ..)`. The renderers look up the registry before `UnknownComponent` (`packages/react/src/components/form-renderer.tsx:41-45`). On the Rust side, a `CustomField`/`CustomColumn`/`CustomEntry` trait with `type Props: Serialize + TS`, exported by ts-rs into the host's `resources/js/halogen/*.gen.ts`. Generators: `make:halogen-page --react` and `make:halogen-component`. | `packages/react/src/lib/registry.ts` (new), `crates/halogen/src/custom.rs` (new), `crates/halogen/src/console/{make_page,make_component}.rs` (new) | done |
| T34.4 | **Page capabilities (TBL-48, RES-17–RES-22).** `Page::table()` over a resource's table or a P49 `TableSource`, namespaced as managers are; header and footer widgets on pages; relationship selects and unique rules with the page's own option routes; a typed `authorize_submit(user) -> Access` that disables the form, hides submit and shows the reason, so the demo's hand-written 403 in `settings.rs` goes; typed POST handlers, route parameters, partial props and header actions on custom React pages; `fn title(user, data)`, a subheading and a width; a typed URL for pages (`CalendarPage::url()`), which `NavigationItem::url_using` takes as a typed page target (P23 T23.6 left it here); submits and page actions in the panel's transaction; header action groups rendered. Demo: Settings for Viewer and Author; the Search Console page's table; dragging a meetup on the Calendar, and its previous and next months (a `month` parameter and the grid as a partial prop); the next-meetup widget's link to the Calendar through its typed URL; Settings' header actions grouped. | `crates/halogen/src/{page,custom}.rs`, `crates/halogen/src/http/handlers/{pages,page_action_runs}.rs`, `packages/react/src/pages/Pages/Show.tsx` | todo |
| T34.5 | **The host extension pipeline (PNL-33–PNL-36).** A page or component whose module is missing renders the panel's error page inside the layout, naming the component and the module; generators write the vite-plus config, the `@halogenhq/react` dependency, a build and a watch script, and the `asset_module` call; CI builds a TSX extension against the packed package; `type Value: FormValue + TS` on custom fields, columns and entries; `make:halogen-page` scaffolds a data struct, a field, mount, submit and a test, with `--form` and `--read-only`. Demo: `public/build/halogen-extensions.js` becomes TSX sources built by this pipeline (Calendar, MapPicker, LocationColumn, LocationEntry, NextMeetup). | `crates/halogen/src/console/{make_component,make_page}.rs`, `crates/halogen/src/custom.rs`, `packages/react/src/lib/registry.ts`, `.github/workflows/assets.yml`, `examples/demo/resources/js/halogen/**` (new) | todo |

**Acceptance:** a demo schema page works with no Node; a demo host React page renders inside the persistent layout with no document swap (E2E checks that the sidebar does not remount); a host map field receives typed props and round-trips its value.

**Acceptance of the v1 audit additions**
- Viewer sees Settings read-only with the reason, and a forced submit gets 403 (feature test, E2E).
- A page whose module is missing shows the panel's error page, and the sidebar stays (E2E).
