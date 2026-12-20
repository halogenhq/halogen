# P19: Docs and agent skill

- **Status:** in progress
- **Effort:** about 6 d (estimate) (+3 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md` (section 5, P19); `roadmap/research/rust-first-differentiators-2026-12-02.md` (agent skill, version-matched docs)

- **Milestone:** M7, after every feature phase
- **Depends on:** P18
- **Priority:** must-v1
- **Goal:** complete docs whose examples compile, shipped inside the crate so every installed version has matching docs, and a bundled agent skill that lets coding agents translate Filament PHP into Halogen Rust.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T19.1 | **Docs.** The docs are Markdown in `rust/halogen/docs/`, absorbing today's `docs/getting-started.md` and `docs/testing.md`. Pages:<br>- installation, resources, and one page each for fields, columns, filters, actions and entries;<br>- panel configuration, security (from T36.1), testing, deployment (no asset step, nothing to cache), upgrade, version support, contributing and plugins;<br>- a positioning page against Filament 6 and its inertia-pages branch, with citations. It first compares the unaudited `laravel-rust-admin` 0.1.1 crate. P38's benchmark numbers are added when T38.2 lands.<br>Every example compiles as a doctest or under `rust/examples/`. | `rust/halogen/docs/**`, `docs/getting-started.md`, `docs/testing.md` | done |
| T19.2 | **Agent skill and version-matched docs.** See the notes below. | `rust/halogen/Cargo.toml` (`include`), `rust/halogen/resources/agents/halogen/**` (new), `rust/halogen/src/console/install.rs` | done |
| T19.3 | **The v1 audit's corrections (DX-03, DX-04, DX-07–DX-09, OPS-03).** Every docs sample compiles against the current `laravel/rust` skeleton in CI, its `u64` user id included (after P52); the README and the crate README are rewritten from the current API, with the field, column and filter tables generated from the builders; a crate-level rustdoc with a quick start and a module map; the CHANGELOG entry regenerated from the done phases; the guide teaches a `HasOptions` enum; the deployment page becomes a production checklist (TrustProxies, TrustHosts, HTTPS and Secure cookies, a queue worker and the scheduler, a private files disk, `APP_DEBUG=false`) that `halogen:doctor` cross-checks; a "Building a plugin" guide over `make:halogen-plugin`, which covers the steps that `--crate` prints (`cargo add --path` and `.plugin(..)`), the provider the plugin brings and the Vite build of a plugin crate's embedded asset module, which the host builds from the generated Vite configuration; its place in the demo is the Redirects plugin and its `dist/redirects.js`. | `README.md`, `rust/halogen/README.md`, `rust/halogen/src/lib.rs`, `CHANGELOG.md`, `docs/rust/tutorial/products.md`, `docs/rust/plugins/build.md`, `docs/{rust,go}/deployment/checklist.md` | done: the catalog uses `HasOptions`, the checklists separate doctor findings from deployment checks and the plugin guide follows the generator through Vite and embedding. Shop checks the samples and README examples. P52's `skeleton-rust` job checks installation and the generated resource with the skeleton's `u64` user. |
| T19.4 | **The pages that P38, P39, P12, P15, P18 and P53 leave to rewrite.** Each rewritten whole: `panel.md` with the realtime section (broadcasting, live lists, presence and live record forms, broadcast notifications; the demo's map links `#requests-and-writes` until then); `plugins.md` with the render hooks' places, scopes, `props_with` and `visible`, stylesheets, routes, `Plugin::boot`, `SCHEMA` as a literal with `AssetModule::schema(n)`, and the host's checked manifest; `actions.md` with `queued()`, the in-request time budget and the progress under the top bar; `resources.md`, whose queued export still reads as ranges of sort values where it freezes the keys (P39's as built), with a failed import kept for `workflow:retry`; `deployment.md` with `halogen:prune`'s import receipts; `testing.md` with `assert_panel_boots` in a `#[laravel::test]`, the queue and broadcast assertions and the MFA test kit; `installation.md`'s boot test; and the skills `halogen-components`, `halogen-frontend`, `writing-laravel-rust-packages` and `testing-halogen`, with the bundled skill. | `rust/halogen/docs/**`, `.agents/skills/**`, `rust/halogen/resources/agents/**` | done |
| T19.5 | **Live component previews.** A docs sample that draws UI shows its result live under its code, drawn by the real `@halogenhq/react` from the schema that the sample itself emits, in Halogen's default theme, light and dark; the site's Markdown, `llms.txt` and no-JS readers get a PNG of each. Part 1 previews the forms, tables and infolists samples; part 2 adds scene kinds for actions, widgets, notifications, resource pages and panels. See the notes below. | `docs/{rust,go}/`, `conformance/previews/`, `rust/examples/shop/docs/previews/`, `go/examples/shop/tests/scenes/`, `packages/react/preview/`, `packages/react/src/previews.test.tsx` | done: both Shops check the same frozen scenes across eight sections, including Create defaults for the checkbox, toggle and color picker. Verify light and dark PNGs and fallback delivery in the separate website build. |
| T19.6 | **Test samples that hold.** The Rust test samples `forms/key-value/4`, `forms/code-editor/4` and `forms/slider/5` save one field of a Shop product or customer with an empty `FormData`, which leaves out the form's required fields, and that field isn't in the resource's form: the product's form has no `specifications` or `structured_data`, which only its infolist shows, and the customer's has no `discount`. Each sample saves a form that has its field, starting from the record's edit form as The Forge's tests do with `edit_of`, with Shop's forms grown where a page needs it, and the three pages are rewritten whole. Found by P70's G2, whose Go samples save Go Shop's whole forms. | `docs/rust/forms/{key-value,code-editor,slider}.md`, `rust/examples/shop/src/admin/**` (the fields the samples save) | moved to P73 T73.2 |
| T19.7 | **The pages that still carry `roadmap` (the readiness review of 2026-12-20, `roadmap/research/full-audit-2026-12-20.md`).** Twelve pages keep a `roadmap` front matter, and four of their samples sit in `rust/examples/shop/samples/roadmap/`, which no target compiles. Each page loses its marker, with its samples compiled in Shop and the page rewritten whole, in the commit that closes its phase, since `rust/examples/shop/tests/docs_pages.rs` ties a marker to its phase's status: `[P56]` on `integrations/providers`, `integrations/screens` and `reference/server-api` (P56 T56.15); `[P59]` on `integrations/http-api`, `testing/http-api` and `shared/http-api`, with the two `http-api.rs` samples (P59 T59.7); `[P55, P59]` on `resources/definition`, with `definition.rs`, once T55.1 and T59.7 close; `[P26]` on `tables/select-column` and `tables/relationship-columns`, and `[P41]` on `resources/create-a-resource` with `create-a-resource.rs`, whose phases have no open task; `[P65]` on `plugins/publish` and `reference/filament-map`, once T65.13 and T65.31 close. | `docs/rust/**`, `docs/shared/http-api.md`, `rust/examples/shop/samples/roadmap/**`, `rust/examples/shop/docs/**` | todo |

**T19.2 notes**
- **Bundled docs:** the halogen crate ships its Markdown docs (`include = ["/docs"]`).
- **Install flag:** `halogen:install --agents` writes `.agents/skills/halogen/SKILL.md` and a `docs-path.sh` that resolves the docs for the locked halogen version. This mirrors the framework's own skill (`REG/laravel-rust-0.1.4/docs/development.md:156-190`).
- **Translation table:** the skill translates Filament PHP into Halogen:

  | Filament | Halogen |
  |---|---|
  | `make()` | `new()` |
  | string columns | `Post::title` |
  | `form()` / `->form()` | `schema()` |
  | `actions()` | `record_actions` |
  | `callAction('x')` | `call_action::<X>()` |

- **Compiled examples:** every code sample in the skill is a doctest.

**T19.5 notes**
- **One scene per region (D69, T73.2).** The Rust page gives a library sample's `::include` a `preview` sentence describing the visible state. The corresponding Go include uses the same region ID. Both use `conformance/previews/<region>.json`. Moving the sample within a page keeps its ID.
- **What each sample proves.** The Rust previews crate and Go Shop's scene tests call the named builders and compare the parts they own. The scene supplies the records, operation and surrounding page props. Neither test writes expected output. The checkbox default uses Create with an empty record so a stored value can't hide an incorrect default.
- **What can be drawn.** Forms and layouts use a form, tables a list and infolists a record. Actions can show a modal, widgets a dashboard, notifications a toast and resources a page. Panel middleware builds navigation and shared props per request, so there is no standalone panel scene. Use request or browser tests for delivery, authorization and transient states.
- **The frame.** `packages/react/preview/` draws scenes with the same components as the renderer's corpus tests. It cancels visits and serves select options and action modals locally. The iframe accepts `?scene=<region>` and `?appearance=dark`, follows changes of appearance and reports its height and readiness to the parent.
- **The website.** Its separate build embeds the frame, captures light and dark PNGs and uses them while the frame loads and for readers without JavaScript. Check the served Markdown and `llms-full.txt` for the images. The docs test checks includes, alt text and scene paths. The renderer's previews test checks the drawing.

**As built**
- **Samples and links.** Both Shops compile their edition's samples. Rust Shop's `src/lib.rs` includes both READMEs as doctests. Its `docs_pages` target checks the outline, links, region IDs, preview references and edition parity. CI runs the skeleton installation separately in `full.yml`.
- **Positioning:** Filament's `feat/inertia-pages` pull request closed unmerged on 2026-12-02, and its branch is gone, so the page cites the branch at its last commit and the discussion that followed. The benchmark section waits for T38.2, which owns it.

**Acceptance**
- Every docs code sample compiles in CI (doctests or `rust/examples/`), and internal links resolve.
- The examples come from Shop. Each placed row of The Forge's coverage map in `rust/examples/demo/README.md` links its docs page.
- The skill's doctests pass, and `halogen:install --agents` writes the skill and a `docs-path.sh` that finds the bundled docs.
- The positioning page cites its sources for every claim about Filament.

**v1 audit notes**
- **Scope:** T19.1 now documents every extension point that M5 and M6 add (DX-05), and T19.2's samples are compiled (DX-06). P19 runs after the last feature phase, so the docs describe what ships.

**Acceptance of the v1 audit additions**
- The getting-started guide, pasted into a fresh skeleton, builds and passes its tests in CI.
