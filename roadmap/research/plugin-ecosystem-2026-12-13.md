# The plugin ecosystem: plugins, themes, the directory and submission (2026-12-13)

On 2026-12-13 the maintainer asked for a full analysis of how Halogen should do plugins, themes, extending and the directory that people submit plugins and themes to, decided from evidence. The maintainer settled four points first:
- **Scope:** everything: the extension API on both editions and every renderer, packaging and distribution, the directory, submission, review and discovery, checked against P65's design.
- **One word:** "extension" and "plugin" are the same thing, so Halogen says "plugin". A theme is a kind of plugin. Extending is what an application does in place without a package: render hooks, custom components, custom elements, asset modules.
- **One listing per plugin,** which says which editions and renderers it supports. A plugin that ships only one edition is listed.
- **Research, then recommend** how submission works, whether paid listings are allowed, how deep a theme may go and how listings are reviewed. This document is that evidence; D65 to D67 are the decisions and P65's tasks the work.

The constraint the recommendation has to meet: no budget. The website's repository is private and deployed by hand (2026-12-13), so the directory can't wait on it. Public GitHub repositories get free Actions with Chromium; Cloudflare Workers runs on the plan the project already has.

## 1. Method and sources

- **Halogen at `51ed0efd4`** (main, 2026-12-13): P65, P66, P34, P18 and P70's G10 and G11 rows; D32, D34, D57, D61, D62; `docs/rust/plugins/*`, `docs/rust/extending/*`, `docs/shared/{css-hooks,design-tokens,element-contract,support-policy,themes}.md`; `rust/halogen/src/{plugin,theme,render_hook,custom}.rs`, `panel/{http,branding,pages,abilities}.rs`, `console/{make_plugin,make_theme}.rs`, `testing/{plugin,plugin_app,theme}.rs`; `go/{plugin,plugin_extensions,assetmodules,renderhook}.go`; `packages/core/src/registry.ts`, `packages/conformance/src/plugin.ts`; The Forge's Redirects plugin; the website's `data/plugins.ts` and `/plugins` page.
- **Admin panels and CMSs,** from their docs, repositories and issue trackers: Filament (filamentphp.com/plugins, the archived `filamentphp/legacy-site` and its review guide, Plumb's health checks, Anystack and Privato), Nova Packages (`tighten/novapackages`), Backpack, Directus (marketplace, sandbox, themes), Strapi (market guidelines, PR #24958 that removed the in-app marketplace), Payload, Sanity (`verify-package`), Refine, React-Admin, Flarum (Extiverse, the Foundation's notice of 2026-03-01, Floxum's terms, FriendsOfFlarum).
- **Reviewed stores:** Raycast (`raycast/extensions` and its workflows, live PR data), Obsidian (the community directory that replaced PR submission on 2026-05-12, its scanner and developer policies, `community-plugins-removed.json`), the VS Code Marketplace (security posts, `RemovedPackages.md`), JetBrains Marketplace (approval guidelines, Plugin Verifier, the June 2026 security update), Grafana (plugin-validator, signature levels, `plugin-actions`), Backstage (directory YAML, the plugin directory audit, community-plugins' bump workflows), HACS (`hacs/default`, its action, live PR data).
- **Registries and indexes:** Bevy Assets and its validator, the shadcn registry directory and Registry Health, crates.io (data-access policy, usage policy, OpenAPI), npm (registry API, search change of 2024-12, terms, provenance), the Go module proxy, `index.golang.org` and the pkg.go.dev API, Packagist's API rules, Hugo's theme site builder, awesome lists.
- **Themes:** WordPress (`theme.json` versions, Theme Check, Playground), Ghost (gscan), Shopify (Theme Store updates and requirements), VS Code color themes, Obsidian 1.0's theme migration, Filament's CSS hooks and v4 upgrade, Flarum 2.0's theme changes, shadcn's theming and presets, Grafana's theme registry and visual refresh.
- **One plugin across languages and frameworks:** Flutter's federated plugins and pana, Tauri's plugins and its version-mismatch check, Capacitor, the React Native Directory and its validators, Pulumi's Registry and SDK generation, Backstage's package roles, Storybook's addon catalog, Inertia's adapters, the Custom Elements Manifest and Custom Elements Everywhere, Module Federation and import maps.

Every external fact below names its source; the full links are in section 9. Numbers from live APIs were read on 2026-12-13.

## 2. What Halogen has

**The Rust plugin platform is nearly complete.** `halogen::Plugin<U, P>` has `ID`, `Config`, `SCHEMA`, `VERSION`, `MANIFEST_DIR`, `config`, `services`, `register` and `boot` (`plugin.rs:104-175`). A host installs a plugin with `cargo add` and one `.plugin_with(..)`; `config` and `services` run once per ID across panels. A plugin can add resources generic over its own user trait, pages, navigation, render hooks, routes, middleware, widgets, actions and columns on every resource (`resources_with`), an abilities inventory and grant hook, providers (second factors, global search, export formats, billing, notification stores, record stores, table sources), CSP sources, icons, catalogs, stylesheets, migrations, listeners, commands and theme presets. About 70 one-value settings refuse a plugin that overwrites what the host or another plugin set (T65.16). The frontend ships embedded as an asset module typed by its target, a renderer or `CustomElements`, under `/vendor/{namespace}/`, with an import map that shares core and the renderer's framework. `make:halogen-plugin --crate` writes a publishable crate with CI, a release workflow and conformance tests; `assert_plugin_conforms` and `@halogenhq/conformance/plugin` check it.

**Themes are crates of tokens and hook rules.** `halogen::Theme` has an ID, embedded files with `theme.css`, an optional density and colors (`theme.rs:46-63`); its stylesheet overrides D45's tokens and writes rules on the frozen `data-halogen-*` hooks (`docs/shared/css-hooks.md`), with no components and no scripts. `make:halogen-theme --crate` writes one; `assert_theme_conforms` checks contrast in both modes and densities and refuses unknown tokens, in tests only.

**Extending in place** has 51 render hook places, custom fields, columns, entries, filters, layouts, pages, widgets and hook components with typed props and a `.schema.json`, custom elements on a written contract, asset modules, the registry (which refuses built-in names on purpose), routes, middleware, catalogs and providers.

**The Go edition has P18's basics:** `halogen.Plugin[U]` with `ID`, `Schema`, `Register`, optional `PluginBooter` and `PluginSettings`, asset modules, render hooks, colors, a theme URL, fonts and catalogs. It lacks the install step (a plugin with settings or migrations is a separate `laravel.Package`), the plugin value lookup, the one-value checks, themes as packages, the crate generator's counterpart, `AssertPluginConforms` and the plugin docs. T70.40 owns them.

**The directory exists only on paper.** T65.13 designs `halogenhq/plugins` with TOML listings by pull request, blocking checks, a nightly health score and badges; nothing is built, the repository doesn't exist, and the website's `/plugins` page is hand-written data with stale links to `extending/build-a-plugin`.

**Contradictions found** (each becomes a task in P65 or a correction in D65 to D67):
1. T65.13's listing and checks are Rust-only (`crate`, crates.io, a crates.io team for Official), against D32 and D62.
2. T65.13 reads crates.io "from its API", which crates.io's policy makes the last resort.
3. `assert_plugin_conforms` requires `P: Default` and adds the default value, so it can't check a configured value, against D32 and T65.1.
4. D32 says the interface has "the same members in every language", which neither edition has; Go also breaks the one-install-step rule.
5. A Rust plugin's React module targets `halogen_react::React`, so the plugin depends on the `halogen-react` crate and a Vue host compiles React's crate and bundle. Go's target is a value.
6. `Theme` has no schema or contract version and no doctor row, the support policy doesn't list it, and the vocabulary has no entry for "theme". T65.6's "layout options" aren't built and T65.7's house theme isn't in The Forge.
7. `RichEditorPlugin` reuses the word "plugin" for a rich editor extension.
8. P71 and the README put official plugins' components inside the Vue and Svelte renderer packages; P66 and D57 put them in each plugin's modules or custom elements.
9. `@tiptap/core` sits in React's half of the import map, though editor extensions need it under every renderer.
10. `docs/shared/themes.md` is React-only on a shared page, the Filament map says presets layer before the theme (the code layers them after), and P66 says `halogenhq/halogen-operations` was created (it wasn't).

## 3. How listings get in

| Ecosystem | How a listing gets in | Scale and result |
|---|---|---|
| Filament | Pull request adding Markdown, until the repository was archived: "No more pull requests, no more Markdown files, no more waiting for reviews on GitHub". Authors now use an admin UI | 687 listings by PR; 1,318 today, scored by Plumb's 17 automated checks; Filament "does not review, endorse, or vet" third-party plugins |
| Bevy Assets | One TOML file per asset by PR; a validator in CI; the site reads crates.io's dump | 523 listings, 2 open PRs; 1,952 crates carry the `bevy` keyword |
| shadcn directory | One JSON entry by PR, validated; the directory polls each registry | 653 registries; Registry Health checks hourly and ranks; never unpublishes |
| Hugo themes | One repository URL in `themes.txt` by PR; metadata read from the theme's repository | 641 themes; removed after 18 months without an update |
| Backstage | One YAML file by PR, a zod check in CI | Quarterly audit: inactive, then archived and hidden |
| React Native Directory | One JSON entry by PR; CI checks that the package exists, the repository is readable and the name matches | Platform support declared, else detected, else "untested" |
| HACS | PR to `hacs/default`, owner only, 9 automated checks | 1,141 open PRs, the oldest ready one 264 days old; "new additions still take months" |
| Raycast | PR to a monorepo; every PR, updates included, needs a staff approval | 404 open PRs; median 3.2 days for new extensions; paid staff |
| Obsidian | PRs until 2026-05-12, then a sign-in flow; every release scanned automatically | 2,300 queued submissions cleared at the switch; manual review only for popular, featured or flagged plugins; seven people |
| Directus, Nova Packages, Flarum | Indexed automatically from npm or Packagist by keyword or type | Directus: "a lot of extensions currently present in the marketplace are outdated / deprecated"; Nova Packages' auto-disable has been off since 2020 |

**What this shows:**
- **A curated index decides what is listed, and registries supply the facts.** Keywords are noisy: 1,952 crates use `bevy` against 523 curated entries, and Flarum finds 24 themes by tag and 78 by word. Registries supply what nobody can fake: yanked, retracted, deprecated, licence, owners, reverse dependencies. Bevy, Hugo and shadcn combine both.
- **A person can't be the gate.** HACS (one account merging), Raycast (paid staff, up to 15 business days) and Obsidian (a 2,300-item queue) all show it, and per-update review isn't safety either: JetBrains reviews every update by hand and still listed 15 key-stealing plugins in June 2026. Obsidian moved to automated checks on every release with human review only where flagged.
- **Pull requests stop scaling at a few hundred listings when a person reviews each one** (Filament at 687). They scale when CI decides: Bevy at 523 has two open PRs.
- **Ownership is the first automated check.** Obsidian's bot required the submitter to own the repository; React Native's CI checks that the package and the repository match; HACS takes submissions from the owner only.

## 4. Checks, compatibility and health

- **Compatibility is a declared range plus a build that proves it.** Every store has a range (`engines.vscode`, since/until-build, `minAppVersion`, `grafanaDependency`, `@strapi/strapi` peer). The ones that hold run the plugin: JetBrains' Plugin Verifier on every upload, Grafana's `e2e-version` matrix on the author's CI, Sanity's `verify-package` per claimed major, Backstage's weekly bump PRs and Upgrade Dashboard. Drift is normal: 31 of 106 Backstage workspaces are behind, 23 by three minors or more.
- **Health ranks and never delists.** shadcn ranks by a health score and never unpublishes; Filament filters by Plumb's score; Hugo removes after 18 months. Most removals are abandonment: about 95 of Obsidian's 175 removals are archived repositories, 243 of HACS's 569, and Backstage archived 48 plugins in one quarter.
- **Abandonment needs a curated overlay and a successor.** Flarum keeps `abandoned-extensions` over Packagist; Strapi users asked for a "no longer maintained" badge; FriendsOfFlarum adopts abandoned extensions.
- **The kill switch that works without phoning home is a list the host's tooling reads:** VS Code's blocklist, JetBrains' "marked as broken", HACS's `critical` list, Home Assistant's `BLOCKED_CUSTOM_INTEGRATIONS`. Halogen runs server code it can't disable remotely, so the honest form is an advisory file that the doctor reads.
- **Registry access has rules.** crates.io: the sparse index (versions, dependencies, yanked; no rate limit) and the daily dump (owners, teams, licence, downloads) come first, the API last at one request a second with a contact User-Agent. pkg.go.dev's API allows 45 requests a second per IP block and answers `licenses`, `retracted`, `deprecated` and `imported-by`. npm forbids 5M requests a month from one party and offers replication.

## 5. Trust, safety and paid listings

- **Badges state checked facts, never "safe".** JetBrains says its Verified Vendor badge "is an organizational verification" and "does not serve as a 100% technical guarantee". Obsidian's scorecard shows attestations, build-matches-source, vulnerable dependencies and disclosures (network, clipboard) instead of a verdict. Grafana's validator compares the archive with the source and checks provenance.
- **Free provenance exists for every edition's registry:** crates.io trusted publishing, npm provenance statements, GitHub artifact attestations in public repositories, and Go's checksum database for module contents.
- **Disclosures are the honest signal** when plugins run with the host's privileges, as Halogen's do and VS Code's and Raycast's do. Obsidian requires network use, external services and telemetry to be disclosed and bans obfuscation, client-side telemetry and self-updating.
- **Paid listings:** Filament allows them, with checkout off-site (Anystack, Privato, its own store) and docs public even for paid plugins; it took 15% of sales made through the site in the PR era. Strapi forbade paywalls and then removed its in-app marketplace (2026-01). Flarum's store vanished with the company that ran it when the Foundation didn't renew its licence (2026-03-01), and the Foundation plans no commission. Grafana sells commercial plugins through its own signing. Nobody in the evidence runs a store on zero budget.

## 6. Themes

| System | What a theme can change | What upgrades did to themes |
|---|---|---|
| VS Code | Tokens only, no DOM access | UI changes never break them |
| Grafana | Token JSON, schema-checked | Only hard-coded values broke in the visual refresh |
| Directus, Sanity, Strapi, Nova 4 | Typed token rules or a few colors | Nothing to break |
| Obsidian | 400+ variables, but any selector | 1.0 hid broken themes as `legacy` |
| Flarum | Less variables, CSS and JS patches | 2.0 removed config variables and split components |
| Filament | Colors, Tailwind `theme.css`, `fi-*` classes, published views | v4 forced themes onto Tailwind v4; published views carry "increased risk of breaking changes" |
| WordPress, Ghost, Shopify | Templates that own the page | Need a versioned contract and a checker per major (`theme.json` versions and Theme Check, gscan rule files per major, manual updates on Shopify) |
| shadcn | CSS variables, and styles that rewrite component code | No upstream update path for rewritten code |

**What this shows:**
- **Themes limited to tokens survive upgrades;** themes that reach into markup or components need a versioned contract, a checker per major and still break. D57 and T65.6 already put Halogen's theme on tokens and frozen hooks.
- **The contract still needs a version and a checker,** as WordPress (`theme.json` version 3, older versions supported) and Ghost (one rule file per major) have, so a theme says which contract it targets and a check holds it to it.
- **Previews can be generated from the package** when a theme is declarative: VS Code's picker, WordPress Playground, shadcn's create. A Halogen theme can be drawn over Shop's scenes in both modes on each renderer.
- **Hard-coded values are what breaks in a redesign** (Grafana), so a lint on plugin and theme CSS beats a reviewer's eye.

## 7. One plugin across editions and renderers

| Ecosystem | Parts | Versions | Support shown as |
|---|---|---|---|
| Tauri | A crate and npm guest bindings in one directory | Kept equal; the CLI fails a major/minor mismatch | Per-OS levels (full, partial, none) with notes, generated into the docs |
| Flutter | App-facing package, platform interface, a package per platform | Independent; `url_launcher`'s parts are at 6.3.3, 6.3.35, 6.4.2 and 2.4.3 | `platform:*` tags, detected and overridable |
| Pulumi | One provider, SDKs generated per language | SDK versions equal the provider's tag; Go tagged `sdk/go/vX.Y.Z` | Only the languages it ships |
| Backstage | Packages per role tied by `pluginId` | Independent, with release lines and skew rules | One npm package per listing; authors write "the backend must also be installed" in prose |
| Inertia | Client adapters in one monorepo; server adapters anywhere | Clients all at one version; server adapters state the protocol | A table with "(partial)" |
| Custom elements | One element package for every framework | n/a | React 19, Vue, Angular, Svelte, Preact and Solid all pass Custom Elements Everywhere |

**What this shows:**
- **The listing is the plugin, not a package.** Backstage ties packages by `pluginId` and still lists one npm package, so authors explain the rest in prose.
- **Lockstep versions stay understandable;** independent ones need release lines and skew rules. No Halogen application mixes editions, and the UI is embedded, so lockstep costs little.
- **Support is computed where it can be and declared where it can't,** with levels and notes (Tauri, React Native).
- **A shared interface package is where federated plugins break** (Flutter's breaking interface changes and exhaustive enums). Halogen's interface is its contract plus the plugin's props schemas, kept in the plugin's one repository.
- **Custom elements are a sound universal fallback** for every v1 renderer; their limits (SSR, shadow-DOM styling, event casing) mostly miss Halogen, which renders in the browser, hosts elements in light DOM and uses one kebab-case event. Scoped slots remain a limit for `CustomLayout`.
- **Import maps over Module Federation:** the panel knows every module at boot, so it refuses a mismatch then instead of warning at run time.

## 8. Recommendations

Each is a decision in D65 to D67 and a task in P65 or P70.

**The directory (D65):**
1. **A curated index of TOML files in `halogenhq/plugins`,** one file per plugin ID, with a strict schema that rejects unknown keys, so a form can write the same files later. The file declares what no registry or check can answer and nothing else.
2. **CI is the gate.** A pull request whose blocking checks pass, including that its author owns every package it names, merges automatically. A person looks at flagged pull requests, takedowns and appeals only.
3. **Facts come from the registries by their rules:** crates.io's sparse index and daily dump, the Go proxy, `index.golang.org` and the pkg.go.dev API, and npm for themes' stylesheet twins.
4. **Compatibility is computed and then proved:** from the plugin's Halogen requirement in each edition, then by a scheduled build of every listed plugin against each Halogen release, published as a dashboard, with a reusable workflow that authors run in their own CI.
5. **Health ranks and never delists;** labels say Possibly unmaintained, Archived, Yanked or Advisory, and a listing can name its successor.
6. **Badges state checked facts:** Official, the Halogen versions it was checked on, its editions and renderers, provenance, and Reviewed, a maintainer's review of one version against a written checklist, dated, which never says "safe".
7. **Paid listings are allowed and link out.** Halogen sells nothing, takes no commission, runs no licence server and has no installer in the panel; docs are public for every listing; a paid plugin whose packages CI can't install shows its compatibility as declared, not checked.
8. **Advisories, not a kill switch:** an `advisories.toml` in the index that the doctor of each edition reads when asked, and RustSec and the Go vulnerability database for vulnerabilities.
9. **The directory is its own public static site,** built from the index by the index's free Actions, which also render the theme previews with Chromium, and deployed to Cloudflare, so listings appear without the website's deploy. The website's `/plugins` page links to it.

**Themes (D66):**
1. A theme changes tokens and writes rules on the frozen hooks, and nothing else: no components, no scripts, no markup. What needs more is a plugin with renderer modules or custom kinds.
2. The theme contract has a version; a theme declares the one it targets, boot refuses a mismatch, and `assert_theme_conforms` checks it against that version, with a lint against hard-coded colors for themes and plugins alike.
3. T65.6's "layout options" become frozen layout tokens (the sidebar's width, the content's width, radius, density), or nothing.
4. The directory shows a theme by rendering Shop's scenes with it, in both modes, on each renderer.

**A plugin across editions and renderers (D67):**
1. One plugin ID, one repository with `rust/`, `go/` and `ui/`, the UI built once and copied into each edition's embedded `dist`, as Halogen's own packages are; the Go module tagged `go/vX.Y.Z`.
2. Major and minor equal across the editions a plugin ships, released from one tag; an edition added later starts at the plugin's current version.
3. Renderer support is computed: a module for a renderer, else the custom-element fallback, else unsupported. A renderer module for someone else's plugin isn't a thing.
4. A Rust plugin's renderer module names its renderer without depending on that renderer's crate.
5. D32's "same members" becomes "the same concepts, each in its language's idiom", and the Go edition gets the one install step.
6. The word is "plugin"; a theme is a plugin of kind `theme`; `RichEditorPlugin` becomes `RichEditorExtension`, the rich editor's own term for what it registers.

## 9. Sources

**Admin panels and CMSs:** https://filamentphp.com/plugins, https://github.com/filamentphp/legacy-site, https://github.com/filamentphp/legacy-site/blob/main/PLUGIN_REVIEW_GUIDELINES.md, https://filamentphp.com/insights/alexandersix-securing-filament-plugins-with-plumb, https://filamentphp.com/insights/alexandersix-welcoming-privato-as-a-premium-plugin-distribution-partner, https://github.com/tighten/novapackages, https://backpackforlaravel.com/addons, https://directus.com/docs/guides/extensions/marketplace/publishing, https://directus.com/docs/configuration/extensions, https://github.com/directus/directus/pull/21346, https://community.strapi.io/help/market-guidelines, https://github.com/strapi/strapi/pull/24958, https://payloadcms.com/docs/plugins/overview, https://www.sanity.io/docs/studio/publishing-plugins, https://github.com/sanity-io/plugins, https://github.com/refinedev/refine/blob/main/documentation/src/assets/integrations.ts, https://github.com/marmelab/react-admin/blob/master/docs/Ecosystem.md, https://discuss.flarum.org/d/38830-important-news-from-the-flarum-foundation, https://floxum.com/terms/extension-developer, https://github.com/flarum/abandoned-extensions, https://discuss.flarum.org/d/16242

**Reviewed stores:** https://developers.raycast.com/basics/publish-an-extension, https://github.com/raycast/extensions/tree/main/.github/workflows, https://developers.raycast.com/information/security, https://docs.obsidian.md/Plugins/Releasing/Submit+your+plugin, https://obsidian.md/blog/future-of-plugins/, https://docs.obsidian.md/Community+directory/Developer+policies, https://github.com/obsidianmd/obsidian-releases/blob/master/community-plugins-removed.json, https://code.visualstudio.com/api/working-with-extensions/publishing-extension, https://developer.microsoft.com/blog/security-and-trust-in-visual-studio-marketplace/, https://github.com/microsoft/vsmarketplace/blob/main/RemovedPackages.md, https://plugins.jetbrains.com/docs/marketplace/jetbrains-marketplace-approval-guidelines.html, https://github.com/JetBrains/intellij-plugin-verifier, https://blog.jetbrains.com/platform/2026/06/marketplace-ecosystem-security-update-malicious-ai-plugins/, https://github.com/grafana/plugin-validator, https://grafana.com/legal/plugins/, https://github.com/grafana/plugin-actions, https://backstage.io/docs/plugins/add-to-directory, https://backstage.io/docs/plugins/plugin-directory-audit, https://github.com/backstage/community-plugins/issues/4593, https://hacs.xyz/docs/publish/include, https://github.com/hacs/default

**Registries and indexes:** https://github.com/bevyengine/bevy-assets, https://github.com/bevyengine/bevy-website/blob/main/generate-assets/src/bin/validate.rs, https://ui.shadcn.com/docs/registry/registry-index, https://ui.shadcn.com/docs/registry/health, https://crates.io/data-access, https://crates.io/policies, https://github.com/npm/registry/blob/main/docs/REGISTRY-API.md, https://docs.npmjs.com/policies/open-source-terms, https://docs.npmjs.com/generating-provenance-statements, https://proxy.golang.org/, https://pkg.go.dev/v1/api, https://go.dev/ref/mod, https://packagist.org/apidoc, https://github.com/gohugoio/hugoThemesSiteBuilder, https://docs.github.com/actions/security-guides/using-artifact-attestations-to-establish-provenance-for-builds

**Themes:** https://developer.wordpress.org/block-editor/reference-guides/theme-json-reference/theme-json-migrations/, https://make.wordpress.org/themes/handbook/review/required/, https://github.com/TryGhost/gscan, https://shopify.dev/docs/storefronts/themes/store/success/updates, https://code.visualstudio.com/api/extension-guides/color-theme, https://obsidian.md/blog/1-0-theme-migration-guide/, https://filamentphp.com/docs/5.x/styling/css-hooks, https://filamentphp.com/docs/4.x/upgrade-guide, https://docs.flarum.org/2.x/extend/update-2_0, https://ui.shadcn.com/docs/theming, https://grafana.com/developers/plugin-tools/migration-guides/visual-design-refresh

**One plugin across languages and frameworks:** https://docs.flutter.dev/packages-and-plugins/developing-packages#federated-plugins, https://github.com/flutter/flutter/issues/131103, https://v2.tauri.app/develop/plugins/, https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-cli/src/info/plugins.rs, https://github.com/react-native-community/directory, https://www.pulumi.com/docs/iac/guides/building-extending/packages/publishing-packages/, https://backstage.io/docs/tooling/package-metadata, https://storybook.js.org/docs/addons/addon-catalog, https://laravel.com/inertia/docs/v3/community-adapters, https://github.com/webcomponents/custom-elements-manifest, https://custom-elements-everywhere.com/, https://module-federation.io/configure/shared.html, https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script/type/importmap
