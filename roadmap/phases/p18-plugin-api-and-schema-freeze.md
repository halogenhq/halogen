# P18: Plugin API and schema v1 freeze

- **Status:** in progress
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T18.4–T18.6, and the earlier tasks stay done.
- **Effort:** about 7 d (estimate) (+6 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md` (section 5, P18); `roadmap/research/rust-first-differentiators-2026-12-02.md` (typed plugins, corpus, frozen contract)

- **Milestone:** M4; T18.4–T18.5 in M6, and T18.6 in M7 at the gate
- **Depends on:** P34, P35, P36
- **Freeze precondition:** P18 can't start until every item that fixes a wire key or an API shape is merged: stale-write protection (T22.4), write events (T22.5), typed actions (P8), the S5 spike and the relation-typed overloads (P24, P25, P32, P33), typed row projection (R2.4) and the reserved schema keys (R2.1).
- **Priority:** must-v1
- **Goal:** a typed plugin API that fails at boot with a named error rather than at runtime (D32), and a schema v1 whose compatibility is proved in CI (D31). Together they deliver D2's open component model as something plugins can depend on.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T18.1 | **Typed plugin API (D32).** See the notes below. | `rust/halogen/src/plugin.rs` (new), `rust/halogen/src/render_hook.rs` (new), `rust/halogen/src/panel.rs`, `rust/halogen/src/testing/plugin.rs` (new), `packages/react/src/components/render-hook.tsx` (new) | done |
| T18.2 | **Schema corpus and the N-1 gate (D31).** See the notes below. | `packages/conformance/corpus/**`, `rust/halogen-schema/src/corpus.rs` (new, test-only), `packages/react/src/corpus.test.tsx` (new) | done |
| T18.3 | **Schema v1 freeze and deprecation policy.**<br>- Schema version 1 is declared and frozen. The frozen contract includes the T22.5 write events and the reserved `live`, `queued`, `keyBindings`, `version` and `conflict` keys (R2.1).<br>- The renderer accepts schema N-1, as T18.2 proves.<br>- Renames go through `#[deprecated(since, note)]` aliases for one minor, and each minor gets an `UPGRADE.md` section. | `rust/halogen-schema/src/lib.rs`, `UPGRADE.md` (new), `docs/version-support-policy.md` | done |
| T18.4 | **Extension points (PNL-25–PNL-29).** `Panel::stylesheet(url)` and `AssetModule::stylesheets([..])`, ordered after Halogen's CSS and checked against the CSP; `Panel::routes(..)` and `authenticated_routes(..)` mounted under the panel's own middleware stack; render hooks for auth pages, the page header, widgets, list tabs and table, managers, sub-navigation, topbar, tenant menu and global search, scoped by resource and page type; per-visit async hook props with a visibility ability; `Plugin::boot` and `Panel::on_boot`. Demo: the Redirects plugin's stylesheet and endpoint, a notice with the user's broken-link count, a banner on post edit pages only, where the Redirects notice moves from `SidebarNavEnd` (P43 T43.9 waits on it). | `rust/halogen/src/{plugin,render_hook,panel,routes}.rs`, `rust/halogen-schema/src/render_hook.rs`, `packages/react/src/components/render-hook.tsx` | done |
| T18.5 | **Boot checks that match the real boot (PNL-30–PNL-32).** `assert_panel_boots` fails on the same missing config section as the application's boot, and a plugin without settings needs no section; `SCHEMA` describes the plugin's prebuilt bundle and is checked against its asset manifest, so a mismatch can occur and fail; the host's `asset_module` carries a mandatory manifest checked at boot (the Backlog row); dashboard widgets join the schema corpus as a fourth page kind (the Backlog row). Demo: `public/build/halogen-extensions.js` lists `MapPicker`, `LocationColumn`, `LocationEntry`, `NextMeetup` and `Calendar`. | `rust/halogen/src/{plugin,custom}.rs`, `rust/halogen/src/testing/plugin.rs`, `rust/halogen/tests/corpus.rs`, `packages/react/src/corpus.test.tsx` | done |
| T18.6 | **Schema v1 re-frozen at the gate.** Schema v1 stays open until the gate: the phases after T18.3 extend the v1 corpus rather than versioning it, because before 1.0 a minor may change the contract (D8, D36). After the last feature phase, P65's hooks and stability contract, P56 T56.2's composition schema, P59's API and P71's renderers, which the corpus must hold for every renderer, regenerate the corpus, declare v1 frozen again with `contract/v1` and its copies, and rewrite the upgrade guide and the support policy whole for it. It runs last in wave Z (D60). | `rust/halogen-schema/src/lib.rs`, `contract/v1/**`, `rust/halogen-schema/contract/v1/**`, `go/schema/contract/v1/**`, `conformance/corpus/v1/**`, `conformance/corpus/v1.sha256`, `docs/rust/upgrade/**`, `docs/shared/support-policy.md` | todo |
| T18.7 | **Generators that keep the manifest.** `make:halogen-component` and `make:halogen-page --custom` add `.asset_module(AssetModule::new::<R>(url))` with no `components([..])` or `pages([..])` and don't append to an existing manifest, so a generated component fails T18.5's boot check until the user lists it: the generators write the name into the module's manifest. Demo: `public/build/halogen-extensions.js`'s module in `src/admin/mod.rs`. | `rust/halogen/src/console/{make_component,make_page}.rs` | done |

**T18.1 notes**
- **The trait:**

  ```rust
  pub trait Plugin<U> {
      const ID: &'static str;
      type Config: laravel::config::Section;
      const SCHEMA: u32;
      fn register(&self, panel: Panel<U>, config: &Self::Config) -> Panel<U>;
  }
  ```

- **What a plugin adds:** resources, pages, navigation items, render hooks, assets and registry modules (P34's `Panel::asset_module`). The asset module comes with a manifest of the components it renders.
- **Render hooks:** a typed `RenderHook` enum over a small documented set: head, body end, before and after the login form, sidebar navigation start and end, content before and after, user menu before and after.
- **Boot checks:** boot fails, naming the plugin, on:
  - a schema version mismatch;
  - a duplicate ID;
  - a slug collision;
  - a component declared in Rust that has no renderer in the plugin's asset module manifest.

  The errors join T36.4's single boot report.
- **Conformance:** `halogen::testing::assert_plugin_conforms::<P>()` boots the plugin in a test panel and checks its schema against the corpus rules.
- **As built:**
  - `laravel::config::Section` is a struct and a derive in laravel-rust 0.1.x, not a trait (U21), so `type Config: Default + Send + Sync + 'static`: a struct that derives `Section`, which derives `Default`. D32 records the bound as built. The panel registers its plugins in its provider's `register`, once the configuration is final, and reads each section from it; a section that isn't set fails the boot. `assert_panel_boots` and `assert_plugin_conforms` register plugins with their default sections.
  - `assert_plugin_conforms(plugin)` takes the plugin's value, so that the user type is inferred from its one `Plugin<U>` impl and a plugin may carry state.
  - A render hook renders a component of an asset module, typed by `HookComponent` (`COMPONENT` and `Props: Serialize + TS`), as `CustomField` types a field: the SPA renders no server HTML. The hooks travel in the shared `panel.renderHooks`; guests get only `HeadEnd`, `BodyEnd` and the login form's.
  - `Panel::asset_module` takes `impl Into<AssetModule>`: a URL alone, or `AssetModule::new(url).components([..]).pages([..])`, whose manifest the boot checks for a plugin's components.
  - The renderer check covers every component that a plugin renders: the custom fields, columns and entries of its resources and pages, the custom widgets of its dashboard and of its resources' header and footer, its custom pages and its render hooks. The host's own modules keep an empty manifest, so the host's custom components are unchecked (Backlog).
  - The demo's Redirects plugin frees or replaces only the renamed post's own redirects: a new or renamed post whose link is another post's old link, or an editor's redirect, is refused, and an editor's redirect of the old link stays. Its paths hold a 255-character slug after the deploy's prefix, and an editor's old link is kept as Check a link reads one, by its path.

**T18.2 notes**
- **Fixtures:** a Rust test generates `packages/conformance/corpus/v{VERSION}/*.json` from the real builders, covering every built-in component, layout and action in each of its states. It extends the pattern of `rust/halogen-schema/fixtures/expr-cases.json`.
- **Vitest** renders each fixture through `FormRenderer`, `DataTable` and the entries, in the T36.2 job. A render fails on any `UnknownComponent`, any console error or any axe violation.
- **Frozen corpus:** once v1 ships, `v1/` is frozen, and every later renderer must still render it.
- **Proptest:** cases for `Expr` are appended to `fixtures/expr-cases.json`.
- **As built:**
  - `rust/halogen/tests/corpus.rs` builds over the stand-in models of `tests/ui/support`, since `halogen` builds without a database driver. Each case carries the page's props beside the schema (records, entry URLs, option labels, a failed save's errors) and what the page must show, as Testing Library queries. A name in the panel's own words is its message key, which hosts translate by that key, so the frozen corpus holds no renderer wording.
  - `packages/conformance/corpus/v1.sha256` freezes v1. A feature added within v1 adds its cases in a new file, with its checksum. The generator compares JSON values, so a change of key order isn't a change.
  - `halogen-schema`'s `corpus.rs` also checks that the current corpus deserializes into the schema types and covers every `BuiltinComponent`, `BuiltinColumn` and `BuiltinActionName`. The 64 proptest cases come from a seeded runner, and the TypeScript evaluator agrees with all of them.
  - The corpus found a list cell with an empty list rendering an empty row link (axe `link-name`): a cell now shows an empty list as missing.
  - Widgets, which the Dashboard page renders, and host components, which an asset module registers, are outside the corpus.
- **T18.3 as built:** `UPGRADE.md` follows laravel-rust's own upgrade guide, and `AGENTS.md` lists `UPGRADE` among the uppercase file names. The freeze is documented on `halogen_schema` and in `docs/version-support-policy.md`; before 1.0 a change to the v1 corpus updates its checksums in the same change, for review.

**Acceptance**
- The demo's Redirects plugin, which keeps the old URLs of posts whose slug changed, adds a `Redirect` resource, a page, a navigation item in Administration and a render hook, and passes `assert_plugin_conforms`.
- Each boot check fails with an error that names the plugin: a schema version mismatch, a duplicate ID, a slug collision and a component with no renderer (one test each).
- Deleting a renderer, or renaming a schema key without an alias, fails Vitest on the corpus.
- The corpus renders with no axe violations.
- The `v1/` corpus is read-only in CI (a checksum test).

**Acceptance of the v1 audit additions**
- A plugin stylesheet outside the CSP's sources fails at boot, and a plugin route runs behind the panel's auth (feature test).
- A plugin with an unset section fails `assert_panel_boots` as the real boot does.
- The frozen corpus at the gate renders every component of M5 and M6 under axe.
