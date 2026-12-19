# P71: The Vue and Svelte renderers

- **Status:** todo
- **Effort:** about 45 d (estimate): T71.1 1.5 d, T71.12 1.5 d, T71.2 5 d, T71.3 5 d, T71.4 7 d, T71.5 4.5 d, T71.6 4.5 d, T71.7 6 d, T71.8 2 d, T71.9 2 d, T71.10 4 d, T71.11 2 d
- **Source:** `roadmap/research/renderer-neutral-2026-12-06.md` (sections 4 and 6); D57, D60, D54, D18, D17, D36; the roadmap's Backlog row for the Vue and Svelte renderers, which this phase replaces; npm on 2026-12-12: `@inertiajs/vue3` and `@inertiajs/svelte` 3.11.0, `@ui-sdk/vue` and `@ui-sdk/svelte` 0.1.0-beta.25, `@tanstack/vue-table` 9.3.1, `@tanstack/svelte-table` 9.3.2, `@tiptap/vue-3` and `@tiptap/core` 3.35.2, `@lucide/vue` and `@lucide/svelte` 1.91.0, `@testing-library/vue` 8.1.0, `@testing-library/svelte` 5.4.2, Vue 3.5.47, Svelte 5.60.2

- **Milestone:** M6 (D57, D60), wave Y7
- **Depends on:** P72 (the panel's detail polish, D64), P63 (the renderer-neutral core: the `Renderer` trait, the registry, the custom elements, the conformance suite of T63.8 and the gate of T63.9), P58 (shadcn's ui-sdk base, whose React files this phase ports), P64 (the design system), P68 (the UI and UX polish), and waves Y4 to Y6 merged, since it ports the components that P66, P57, P55, P59 and P56 add to the React renderer. It runs alone, as wave Y7, after Y6 and before Y8.
- **Upstream:** nothing in laravel-rust or Laravel for Go. shadcn's ui-sdk base is React's alone (shadcn-ui/ui#12942), shadcn-vue is on Reka UI, and shadcn-svelte is on bits-ui with a ui-sdk base requested (huntabyte/shadcn-svelte#2997), so each renderer ports the React renderer's vendored files onto `@ui-sdk/vue` or `@ui-sdk/svelte` by hand; none gates the phase. If shadcn or a port ships the base before T71.2 or T71.5 starts, that renderer vendors it instead.
- **Priority:** must-v1 (the maintainer's decision of 2026-12-12, D60)
- **Goal:** a Vue or Svelte host gets the same panel as a React host, complete, from the same backend and the same schema. Each renderer is an npm package, a crate and a Go package, built as React's is: `@halogenhq/vue` with `halogen-vue` and `halogenhq.dev/halogen/vue`, and `@halogenhq/svelte` with `halogen-svelte` and `halogenhq.dev/halogen/svelte`. Each passes P63 T63.8's conformance suite, hosts the custom elements of T63.6, and runs The Forge's browser suite with its own baselines, and nothing outside the renderers changes for them.

**Binding rules (D57):**
- **A renderer and nothing else.** Nothing in `halogen`, `halogen-schema`, `halogen-macros`, the Go module but `go/vue` and `go/svelte`, `@halogenhq/core`, `@halogenhq/conformance`, the contract, the plugin contract, the generators' commands or the browser suite's scenarios changes for a renderer. A coupling to React found in one of them is a bug of P63's: it is fixed there, in core or the backend, in its own commit, so that each renderer imports what React does.
- **Complete or not at all.** Each renderer draws every page, component, column, filter, entry, action, widget and render hook of the schema; there is no partial renderer, feature flag or placeholder, and the phase doesn't close with one renderer done.
- **One design.** The tokens, the preset, the fonts and the `data-halogen-*` hooks come from core (P64); the class strings of each component are ported from the React renderer's, so a screenshot of a page shows the same panel under each renderer. A difference is a bug of the port, not a variant.
- **Each framework's idiom.** Vue's components are single-file components with `<script setup lang="ts">`; Svelte's use Svelte 5's runes. Each renderer's state follows its framework's reactivity and its Inertia adapter's documented API, never a port of React's hooks.
- **Every text a key.** Every text that a renderer shows is a key of core's `lang/en.json` (D17), and oxlint's `i18next/no-literal-string` checks each renderer's sources.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T71.1 | **Ground and inventory.** See the notes below. | `package.json` (root: workspaces, `neutrality:check`, `prepare`), `knip.jsonc`, `packages/vue/package.json` (new), `packages/svelte/package.json` (new), `roadmap/phases/p71-vue-and-svelte-renderers.md` | done: the workspaces, the gate and the two skeletons, with the versions, the decisions and the port map below |
| T71.12 | **React on Chart.js.** React's charts move from Recharts and shadcn's chart wrapper to Chart.js (D18), so that the three renderers draw one schema with one library. See the notes below. Before T71.4. | `packages/react/src/components/widgets/chart.tsx`, `packages/react/src/components/ui/chart.tsx` (removed), `packages/react/package.json`, `packages/react/.size-limit.js`, the chart's docs | todo |
| T71.2 | **Vue: the app, the pages, the layouts and the primitives.** `createInertiaApp` from `@inertiajs/vue3` with a page map over every `PageComponent` that `vue-tsc` checks for completeness, host pages through core's registry, the layouts with Inertia's `setLayoutProps`, core's bindings (`lib/`: the composables over core's request, form, list and navigation logic), the custom-element host (properties set as props, `halogen-change` written to the field, `halogen-layout` passed to the layout), icons loaded by name with a dynamic `import()` of `@lucide/vue`'s per-icon modules, and the primitives (`components/ui/`) ported from the React renderer's shadcn files onto `@ui-sdk/vue` by hand, in D45's design as P72 polishes it. | `packages/vue/**` but `src/components/{fields,forms,columns,tables,filters,entries,actions,widgets,assistant}/**` | todo |
| T71.3 | **Vue: forms and fields.** Every field and layout of the schema, the form's state, validation, Precognition and remembered forms through `@inertiajs/vue3`'s `useForm`, uploads (P30), the repeaters and builders, the rich editor on `@tiptap/vue-3` and the Markdown editor, the option forms and the form actions. | `packages/vue/src/components/{fields,forms}/**` | todo |
| T71.4 | **Vue: lists, records, actions, widgets and the shell's parts.** The table on `@tanstack/vue-table` with every column, filter, summary, grouping, saved view and editable cell; the infolist's entries; every action and its modal; the widgets and charts on T71.1's chart library; notifications and toasts; the command palette and the shortcut sheet; and the parts that waves Y5 and Y6 add: P56's assistant and its screens. The official plugins' components are each plugin's own, as custom elements or Vue modules in the plugin's package (D57, D67), not the renderer's. | `packages/vue/src/components/{columns,tables,filters,entries,actions,widgets,assistant}/**` | todo |
| T71.5 | **Svelte: the app, the pages, the layouts and the primitives.** As T71.2 on `@inertiajs/svelte` and `@ui-sdk/svelte`, with `svelte-check` over the page map, icons from `@lucide/svelte`'s `./icons/*` modules, and the primitives ported by the port map that T71.2 settled. | `packages/svelte/**` but `src/components/{fields,forms,columns,tables,filters,entries,actions,widgets,assistant}/**` | todo |
| T71.6 | **Svelte: forms and fields.** As T71.3 on `@inertiajs/svelte`'s form helper, with the rich editor on `@tiptap/core` as TipTap documents for Svelte. | `packages/svelte/src/components/{fields,forms}/**` | todo |
| T71.7 | **Svelte: lists, records, actions, widgets and the shell's parts.** As T71.4 on `@tanstack/svelte-table`. | `packages/svelte/src/components/{columns,tables,filters,entries,actions,widgets,assistant}/**` | todo |
| T71.8 | **The backends' packages.** See the notes below. | `rust/halogen-vue/**` (new), `rust/halogen-svelte/**` (new), `rust/Cargo.toml` (members), `go/vue/**` (new), `go/svelte/**` (new), `.github/workflows/{build,tests,bench}.yml` (the copies) | todo |
| T71.9 | **The conformance binding.** Each renderer binds `@halogenhq/conformance` in its Vitest suite: `runCorpus` over the frozen corpus, drawing every file with no unknown component, and `runElements` over the element fixtures, with axe over each; and its component tests on `@testing-library/vue` or `@testing-library/svelte`, the keys, focus and ARIA of each interactive control tested as the `ui-sdk` skill says. | `packages/vue/src/**/*.test.ts`, `packages/svelte/src/**/*.test.ts` | todo |
| T71.10 | **The Forge under each renderer.** See the notes below. | `rust/examples/demo/Cargo.toml`, `rust/examples/demo/src/{admin,write}/mod.rs`, `rust/examples/demo/.env.example`, `rust/examples/demo/resources/js/halogen/**`, `rust/examples/demo/package.json`, `rust/examples/demo/vite.halogen.config.ts`, `rust/examples/demo/README.md`, `conformance/browser/playwright.config.ts`, `conformance/browser/__screenshots__/{vue,svelte}/**` (new), `conformance/browser/*.spec.ts` (renderer tags only) | todo |
| T71.11 | **Docs, skills and the repository's guide.** Each page and skill below is rewritten whole for three renderers: `docs/shared/write-a-renderer.md`, `docs/shared/javascript-vue.md` and `javascript-svelte.md` (new) beside `javascript-react.md`, `docs/shared/custom-components.md`, `docs/rust/concepts/schema-and-renderers.md`, the installation pages' renderer step, the `halogen-frontend` and `halogen-components` skills, `AGENTS.md`'s layout table and rules, and `CHANGELOG.md`'s entry. The Go edition's pages are P70 T70.55's. | `docs/shared/**`, `docs/rust/concepts/schema-and-renderers.md`, `docs/rust/getting-started/installation.md`, `.agents/skills/halogen-frontend/**`, `.agents/skills/halogen-components/**`, `AGENTS.md`, `CHANGELOG.md` | todo |

**T71.1 notes**
- **Versions,** read from npm on 2026-12-19, each the newest release a week old (D76). Each package pins them as `packages/react` pins its own, exactly for the UI SDK, TanStack and Lucide, and by a caret for the rest:

  | Package | Version | Package | Version |
  |---|---|---|---|
  | `vue` | 3.5.47 | `svelte` | 5.60.2 |
  | `@inertiajs/vue3` | 3.11.0 | `@inertiajs/svelte` | 3.11.0 |
  | `@ui-sdk/vue` | 0.1.0-beta.25 | `@ui-sdk/svelte` | 0.1.0-beta.25 |
  | `@tanstack/vue-table` | 9.3.1 | `@tanstack/svelte-table` | 9.3.2 |
  | `@tiptap/vue-3` | 3.35.2 | `@tiptap/core` | 3.35.2 |
  | `@lucide/vue` | 1.89.0 | `@lucide/svelte` | 1.89.0 |
  | `@testing-library/vue` | 8.1.0 | `@testing-library/svelte` | 5.4.2 |
  | `@vitejs/plugin-vue` | 6.1.1 | `@sveltejs/vite-plugin-svelte` | 7.3.3 |
  | `vue-tsc` | 3.4.1 | `svelte-check` | 4.8.0 |

  Both draw their charts with `chart.js` 4.6.3. Inertia's adapters stay on React's 3.11 line. Lucide is the one release that `lucide-react` and `lucide-static` pin, so the renderers and the backends' icon names come from one set, and the four packages move together. UI SDK ships the same parts under the same subpaths for React, Vue and Svelte, so each `@ui-sdk/react/<part>` of the React renderer has its `@ui-sdk/vue/<part>` and `@ui-sdk/svelte/<part>`.
- **The skeletons.** `packages/vue` and `packages/svelte` are packages of the root's `packages/*` workspaces, with their name, metadata and `"private": true`, and no dependency yet: each dependency, peer, script, entry and export joins with the first source that uses it, in T71.2 and T71.5, at the version above, so Knip finds no unused dependency and no missing entry on the way. Each stays private until the renderer passes T71.10, whose commit removes it, since no partial renderer is published.
- **The gate.** `neutrality:check` excludes `go/vue` and `go/svelte` beside `go/react`, and its `npm ls` keeps `vue` and `svelte` out of core and the conformance package, as it keeps `react`.
- **Knip** reads each package's sources through its Vue and Svelte plugins, which the framework's dependency turns on. T71.2 and T71.5 add each package's block to `knip.jsonc` with its entries, as React's lists its Vite configurations and `src/app.tsx`.
- **TypeScript for the templates.** `vue-tsc` checks the templates on TypeScript 6's API, which TypeScript 7 doesn't ship, so `packages/vue` pins `typescript` `^6.0.3` (6.0.3), which npm places at the root for `vue-tsc` while core, React, the conformance package and the browser suite keep 7.0.2 nested. The pin goes when `vue-tsc` runs on TypeScript 7. T71.5 checks the same of `svelte-check`.
- **Templates' lints.** oxlint lints a single-file component's scripts and can't parse its `<template>`, so ESLint lints the templates alone: `vue-eslint-parser` with `@typescript-eslint/parser` for the scripts it must read, `eslint-plugin-vue`'s `no-bare-strings-in-template` over the text and the attributes that `react/jsx-no-literals` restricts (D17), `better-tailwindcss/no-restricted-classes` over `class` and `:class`, and `eslint-plugin-oxlint` so that no rule runs twice. The package's `check` runs it after oxlint. `eslint-plugin-svelte` (3.24.1) has no rule for bare text in markup, so T71.5 finds the equivalent before it ports a template.
- **The table's skills.** `@tanstack/vue-table` and `@tanstack/svelte-table` each ship a `table-state` skill under the same name as React's. Each joins the root `prepare` in the commit that adds its dependency (T71.4, T71.7), renamed `table-state-vue` and `table-state-svelte` with `skills`'s `--rename`, which `skills-lock.json` records, with its row in `AGENTS.md`.
- **Charts: Chart.js, for every renderer** (D18, amended 2026-12-19).
  - **Fit:** the schema's chart is Chart.js's model, `labels` with `datasets` and a point's `r` for a bubble, and Chart.js has a controller for each of the schema's types: line, bar, pie, doughnut, radar, polar area, scatter and bubble, with the area a filled line. Unovis has no radar and no polar area, and LayerChart is Svelte's alone.
  - **Size:** esbuild, minified and Brotli 11, with React external. Recharts, over exactly what `chart.tsx` imports, is 560 kB minified, 130 kB Brotli. Chart.js, with the eight controllers, their elements and scales, Filler, Legend and Tooltip, is 212 kB, 63 kB.
  - **Accessibility:** the canvas carries `role="img"` with the chart's name, and each chart's "Show the data" table holds every value, so D37 holds.
  - **Look:** the tooltip is the design's own HTML through Chart.js's `external` hook, and the colors are core's tokens, read with `getComputedStyle` and again when the theme changes.
  - Each renderer draws on Chart.js directly, with no wrapper package. T71.12 moves React first, so T71.4 and T71.7 port one drawing.
- **Files.** A component is a kebab-case `.vue` or `.svelte` file, and a page a PascalCase one, `pages/Resources/Index.vue`, as React's are. A shadcn file of several components, such as `ui/dialog.tsx`, becomes a directory of one file each with an `index.ts`, as shadcn's Vue and Svelte ports lay them out. React's `hooks/` become Vue composables in `lib/use-*.ts` and Svelte rune modules in `lib/*.svelte.ts`, named for what they hold, since `use:` is a Svelte action.
- **Server rendering.** Each renderer builds a server bundle, as React's `ssr.ts` does, through its adapter's documented server renderer.
- **Moved to core first.** Two React files hold no framework code and move to core in their own commits before T71.2 ports their neighbours: `lib/modal-width.ts` into core's `width.ts` beside `MAX_WIDTHS`, and `relation-managers/manager-prop.ts` beside the contract's `RelationManagerProp`. The other framework-free files stay with each renderer: the class strings that each port copies (`control-state.ts`, `entry-label.ts`, `form-width.ts`), the CodeMirror highlighting, which core doesn't depend on, the Vite chunk groups, and the wiring of core's realtime and clipboard to the renderer's toast.
- **The port map.** Each of the 360 source files of `packages/react/src` on 2026-12-19, 45,631 lines, with its Vue and Svelte file and what it stands on: the UI SDK parts it imports, at the same subpath for Vue and Svelte; Chart.js, TanStack Table, TipTap and CodeMirror; and the renderer's own primitives, `ui: ...`. The 129 test files are T71.9's, by area. A React primitive that UI SDK doesn't ship for Vue or Svelte is built from `@ui-sdk/core`'s behaviours, as the `ui-sdk` skill says.

  **entries** (3 files, 328 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `app.tsx` | `app.ts` | `app.ts` | the adapter's `createInertiaApp` and core's registry |
  | `index.ts` | `index.ts` | `index.ts` | ui: alert, alert-dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox, dialog, dropdown-menu, field, input, input-group, label, popover, radio-group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle-group, tooltip; the package's exports |
  | `ssr.ts` | `ssr.ts` | `ssr.ts` | the adapter's server renderer |

  **pages** (20 files, 2,148 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `pages/Activity/Index.tsx` | `pages/Activity/Index.vue` | `pages/Activity/Index.svelte` | markup |
  | `pages/Auth/ConfirmPassword.tsx` | `pages/Auth/ConfirmPassword.vue` | `pages/Auth/ConfirmPassword.svelte` | ui: button, field, input |
  | `pages/Auth/EmailVerificationPrompt.tsx` | `pages/Auth/EmailVerificationPrompt.vue` | `pages/Auth/EmailVerificationPrompt.svelte` | markup |
  | `pages/Auth/Login.tsx` | `pages/Auth/Login.vue` | `pages/Auth/Login.svelte` | ui: button, field |
  | `pages/Auth/MultiFactorChallenge.tsx` | `pages/Auth/MultiFactorChallenge.vue` | `pages/Auth/MultiFactorChallenge.svelte` | ui: button, field |
  | `pages/Auth/Register.tsx` | `pages/Auth/Register.vue` | `pages/Auth/Register.svelte` | ui: field |
  | `pages/Auth/RequestPasswordReset.tsx` | `pages/Auth/RequestPasswordReset.vue` | `pages/Auth/RequestPasswordReset.svelte` | ui: field |
  | `pages/Auth/ResetPassword.tsx` | `pages/Auth/ResetPassword.vue` | `pages/Auth/ResetPassword.svelte` | ui: button, field |
  | `pages/Auth/SetUpRequiredMultiFactorAuthentication.tsx` | `pages/Auth/SetUpRequiredMultiFactorAuthentication.vue` | `pages/Auth/SetUpRequiredMultiFactorAuthentication.svelte` | ui: button |
  | `pages/Dashboard.tsx` | `pages/Dashboard.vue` | `pages/Dashboard.svelte` | ui: card |
  | `pages/Error.tsx` | `pages/Error.vue` | `pages/Error.svelte` | ui: button |
  | `pages/OAuth/Authorize.tsx` | `pages/OAuth/Authorize.vue` | `pages/OAuth/Authorize.svelte` | ui: avatar, button, checkbox, field |
  | `pages/Pages/Show.tsx` | `pages/Pages/Show.vue` | `pages/Pages/Show.svelte` | ui: alert, field, skeleton |
  | `pages/Resources/Create.tsx` | `pages/Resources/Create.vue` | `pages/Resources/Create.svelte` | markup |
  | `pages/Resources/Edit.tsx` | `pages/Resources/Edit.vue` | `pages/Resources/Edit.svelte` | markup |
  | `pages/Resources/Index.tsx` | `pages/Resources/Index.vue` | `pages/Resources/Index.svelte` | ui: button |
  | `pages/Resources/Related.tsx` | `pages/Resources/Related.vue` | `pages/Resources/Related.svelte` | markup |
  | `pages/Resources/View.tsx` | `pages/Resources/View.vue` | `pages/Resources/View.svelte` | markup |
  | `pages/Screens/Index.tsx` | `pages/Screens/Index.vue` | `pages/Screens/Index.svelte` | markup |
  | `pages/Screens/Show.tsx` | `pages/Screens/Show.vue` | `pages/Screens/Show.svelte` | markup |

  **layouts** (2 files, 385 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `layouts/app-layout.tsx` | `layouts/app-layout.vue` | `layouts/app-layout.svelte` | ui: sidebar, skeleton |
  | `layouts/auth-layout.tsx` | `layouts/auth-layout.vue` | `layouts/auth-layout.svelte` | ui: card |

  **components/layouts** (10 files, 839 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/layouts/callout.tsx` | `components/layouts/callout.vue` | `components/layouts/callout.svelte` | ui: alert |
  | `components/layouts/content.tsx` | `components/layouts/content.vue` | `components/layouts/content.svelte` | markup |
  | `components/layouts/custom-layout.tsx` | `components/layouts/custom-layout.vue` | `components/layouts/custom-layout.svelte` | markup |
  | `components/layouts/fieldset.tsx` | `components/layouts/fieldset.vue` | `components/layouts/fieldset.svelte` | ui: field |
  | `components/layouts/flex.tsx` | `components/layouts/flex.vue` | `components/layouts/flex.svelte` | markup |
  | `components/layouts/fused-group.tsx` | `components/layouts/fused-group.vue` | `components/layouts/fused-group.svelte` | ui: field |
  | `components/layouts/table-of-contents.tsx` | `components/layouts/table-of-contents.vue` | `components/layouts/table-of-contents.svelte` | markup |
  | `components/layouts/tabs.tsx` | `components/layouts/tabs.vue` | `components/layouts/tabs.svelte` | ui: tabs |
  | `components/layouts/wizard-actions.ts` | `components/layouts/wizard-actions.ts` | `components/layouts/wizard-actions.ts` |  |
  | `components/layouts/wizard.tsx` | `components/layouts/wizard.vue` | `components/layouts/wizard.svelte` | `primitive`; ui: button |

  **components/shell** (8 files, 2,000 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/shell/app-sidebar-header.tsx` | `components/shell/app-sidebar-header.vue` | `components/shell/app-sidebar-header.svelte` | `shortcuts`; ui: breadcrumb, button, kbd, separator |
  | `components/shell/app-sidebar.tsx` | `components/shell/app-sidebar.vue` | `components/shell/app-sidebar.svelte` | ui: button, sheet, sidebar, skeleton |
  | `components/shell/command-palette.tsx` | `components/shell/command-palette.vue` | `components/shell/command-palette.svelte` | `command`, `text-match`; ui: command, input-group, kbd |
  | `components/shell/nav-main.tsx` | `components/shell/nav-main.vue` | `components/shell/nav-main.svelte` | ui: collapsible, dropdown-menu, sidebar, tooltip |
  | `components/shell/nav-user.tsx` | `components/shell/nav-user.vue` | `components/shell/nav-user.svelte` | ui: avatar, button, dropdown-menu, sidebar |
  | `components/shell/shortcut-sheet.tsx` | `components/shell/shortcut-sheet.vue` | `components/shell/shortcut-sheet.svelte` | `shortcuts`; ui: dialog, field, kbd, switch |
  | `components/shell/tenant-menu.tsx` | `components/shell/tenant-menu.vue` | `components/shell/tenant-menu.svelte` | ui: avatar, button, input, popover, separator, sidebar, skeleton |
  | `components/shell/top-navigation.tsx` | `components/shell/top-navigation.vue` | `components/shell/top-navigation.svelte` | ui: navigation-menu |

  **components/ui** (37 files, 4,843 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/ui/alert-dialog.tsx` | `components/ui/alert-dialog/*.vue (11)` | `components/ui/alert-dialog/*.svelte (11)` | `alert-dialog`; ui: button |
  | `components/ui/alert.tsx` | `components/ui/alert/*.vue (4)` | `components/ui/alert/*.svelte (4)` | markup |
  | `components/ui/avatar.tsx` | `components/ui/avatar/*.vue (6)` | `components/ui/avatar/*.svelte (6)` | `avatar` |
  | `components/ui/badge.tsx` | `components/ui/badge.vue` | `components/ui/badge.svelte` | `primitive` |
  | `components/ui/breadcrumb.tsx` | `components/ui/breadcrumb/*.vue (7)` | `components/ui/breadcrumb/*.svelte (7)` | `primitive` |
  | `components/ui/button-group.tsx` | `components/ui/button-group/*.vue (3)` | `components/ui/button-group/*.svelte (3)` | `primitive`; ui: separator |
  | `components/ui/button.tsx` | `components/ui/button.vue` | `components/ui/button.svelte` | `button` |
  | `components/ui/calendar.tsx` | `components/ui/calendar/*.vue (2)` | `components/ui/calendar/*.svelte (2)` | `calendar`; ui: button |
  | `components/ui/card.tsx` | `components/ui/card/*.vue (7)` | `components/ui/card/*.svelte (7)` | markup |
  | `components/ui/chart.tsx` | none | none | removed by React's move to Chart.js: no port |
  | `components/ui/checkbox.tsx` | `components/ui/checkbox.vue` | `components/ui/checkbox.svelte` | `checkbox` |
  | `components/ui/collapsible.tsx` | `components/ui/collapsible/*.vue (3)` | `components/ui/collapsible/*.svelte (3)` | `collapsible` |
  | `components/ui/combobox.tsx` | `components/ui/combobox/*.vue (14)` | `components/ui/combobox/*.svelte (14)` | `combobox`; ui: button, input-group |
  | `components/ui/command.tsx` | `components/ui/command/*.vue (9)` | `components/ui/command/*.svelte (9)` | `command`; ui: dialog, input-group |
  | `components/ui/dialog.tsx` | `components/ui/dialog/*.vue (9)` | `components/ui/dialog/*.svelte (9)` | `dialog`; ui: button |
  | `components/ui/dropdown-menu.tsx` | `components/ui/dropdown-menu/*.vue (14)` | `components/ui/dropdown-menu/*.svelte (14)` | `menu` |
  | `components/ui/field.tsx` | `components/ui/field/*.vue (10)` | `components/ui/field/*.svelte (10)` | ui: label, separator |
  | `components/ui/input-group.tsx` | `components/ui/input-group/*.vue (6)` | `components/ui/input-group/*.svelte (6)` | ui: button, input, textarea |
  | `components/ui/input.tsx` | `components/ui/input.vue` | `components/ui/input.svelte` | `input` |
  | `components/ui/kbd.tsx` | `components/ui/kbd/*.vue (2)` | `components/ui/kbd/*.svelte (2)` | markup |
  | `components/ui/label.tsx` | `components/ui/label.vue` | `components/ui/label.svelte` | markup |
  | `components/ui/navigation-menu.tsx` | `components/ui/navigation-menu/*.vue (8)` | `components/ui/navigation-menu/*.svelte (8)` | `navigation-menu` |
  | `components/ui/popover.tsx` | `components/ui/popover/*.vue (6)` | `components/ui/popover/*.svelte (6)` | `popover` |
  | `components/ui/radio-group.tsx` | `components/ui/radio-group/*.vue (2)` | `components/ui/radio-group/*.svelte (2)` | `radio` |
  | `components/ui/select.tsx` | `components/ui/select/*.vue (8)` | `components/ui/select/*.svelte (8)` | `select` |
  | `components/ui/separator.tsx` | `components/ui/separator.vue` | `components/ui/separator.svelte` | `separator` |
  | `components/ui/sheet.tsx` | `components/ui/sheet/*.vue (8)` | `components/ui/sheet/*.svelte (8)` | `dialog`; ui: button |
  | `components/ui/sidebar.tsx` | `components/ui/sidebar/*.vue (23)` | `components/ui/sidebar/*.svelte (23)` | `primitive`; ui: button, input, separator, sheet, skeleton, tooltip |
  | `components/ui/skeleton.tsx` | `components/ui/skeleton.vue` | `components/ui/skeleton.svelte` | markup |
  | `components/ui/switch.tsx` | `components/ui/switch.vue` | `components/ui/switch.svelte` | `switch` |
  | `components/ui/table.tsx` | `components/ui/table/*.vue (8)` | `components/ui/table/*.svelte (8)` | markup |
  | `components/ui/tabs.tsx` | `components/ui/tabs/*.vue (4)` | `components/ui/tabs/*.svelte (4)` | `tabs` |
  | `components/ui/textarea.tsx` | `components/ui/textarea.vue` | `components/ui/textarea.svelte` | markup |
  | `components/ui/toast.tsx` | `components/ui/toast/*.vue (8)` | `components/ui/toast/*.svelte (8)` | `toast`; ui: button |
  | `components/ui/toggle-group.tsx` | `components/ui/toggle-group/*.vue (2)` | `components/ui/toggle-group/*.svelte (2)` | `toggle`; ui: toggle |
  | `components/ui/toggle.tsx` | `components/ui/toggle.vue` | `components/ui/toggle.svelte` | `toggle` |
  | `components/ui/tooltip.tsx` | `components/ui/tooltip/*.vue (3)` | `components/ui/tooltip/*.svelte (3)` | `tooltip` |

  **components/patterns** (23 files, 1,421 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/patterns/action-button.tsx` | `components/patterns/action-button.vue` | `components/patterns/action-button.svelte` | ui: button |
  | `components/patterns/banner.tsx` | `components/patterns/banner.vue` | `components/patterns/banner.svelte` | markup |
  | `components/patterns/calendar-months.tsx` | `components/patterns/calendar-months.vue` | `components/patterns/calendar-months.svelte` | `calendar`; ui: button, calendar |
  | `components/patterns/chip-remove.tsx` | `components/patterns/chip-remove.vue` | `components/patterns/chip-remove.svelte` | `combobox`; ui: button |
  | `components/patterns/description-list.tsx` | `components/patterns/description-list.vue` | `components/patterns/description-list.svelte` | markup |
  | `components/patterns/dialog.tsx` | `components/patterns/dialog.vue` | `components/patterns/dialog.svelte` | ui: button, dialog |
  | `components/patterns/empty-state.tsx` | `components/patterns/empty-state.vue` | `components/patterns/empty-state.svelte` | markup |
  | `components/patterns/fallback-locale.tsx` | `components/patterns/fallback-locale.vue` | `components/patterns/fallback-locale.svelte` | markup |
  | `components/patterns/filter-button.tsx` | `components/patterns/filter-button.vue` | `components/patterns/filter-button.svelte` | ui: button |
  | `components/patterns/mention-list.tsx` | `components/patterns/mention-list.vue` | `components/patterns/mention-list.svelte` | `trigger-menu` |
  | `components/patterns/page-header.tsx` | `components/patterns/page-header.vue` | `components/patterns/page-header.svelte` | markup |
  | `components/patterns/popup-search.tsx` | `components/patterns/popup-search.vue` | `components/patterns/popup-search.svelte` | `combobox`; ui: input-group |
  | `components/patterns/progress-bar.tsx` | `components/patterns/progress-bar.vue` | `components/patterns/progress-bar.svelte` | `progress` |
  | `components/patterns/responsive-dialog.tsx` | `components/patterns/responsive-dialog.vue` | `components/patterns/responsive-dialog.svelte` | ui: dialog |
  | `components/patterns/section.tsx` | `components/patterns/section.vue` | `components/patterns/section.svelte` | ui: button, collapsible |
  | `components/patterns/selection-bar.tsx` | `components/patterns/selection-bar.vue` | `components/patterns/selection-bar.svelte` | ui: button, separator |
  | `components/patterns/sheet.tsx` | `components/patterns/sheet.vue` | `components/patterns/sheet.svelte` | ui: button, sheet |
  | `components/patterns/side-panel-handle.tsx` | `components/patterns/side-panel-handle.vue` | `components/patterns/side-panel-handle.svelte` | `primitive` |
  | `components/patterns/side-panel.tsx` | `components/patterns/side-panel.vue` | `components/patterns/side-panel.svelte` | `dialog`; ui: button, sheet |
  | `components/patterns/status-badge.tsx` | `components/patterns/status-badge.vue` | `components/patterns/status-badge.svelte` | markup |
  | `components/patterns/sticky-action-bar.tsx` | `components/patterns/sticky-action-bar.vue` | `components/patterns/sticky-action-bar.svelte` | markup |
  | `components/patterns/tip.tsx` | `components/patterns/tip.vue` | `components/patterns/tip.svelte` | `popover`, `primitive`, `tooltip`; ui: popover, tooltip |
  | `components/patterns/toolbar.tsx` | `components/patterns/toolbar.vue` | `components/patterns/toolbar.svelte` | ui: button, dropdown-menu |

  **components/form** (9 files, 2,162 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/form/conflict-dialog.tsx` | `components/form/conflict-dialog.vue` | `components/form/conflict-dialog.svelte` | ui: alert-dialog, field, radio-group |
  | `components/form/field-placeholder.tsx` | `components/form/field-placeholder.vue` | `components/form/field-placeholder.svelte` | ui: field |
  | `components/form/form-actions-bar.tsx` | `components/form/form-actions-bar.vue` | `components/form/form-actions-bar.svelte` | markup |
  | `components/form/form-chunks.ts` | `components/form/form-chunks.ts` | `components/form/form-chunks.ts` |  |
  | `components/form/form-field.tsx` | `components/form/form-field.vue` | `components/form/form-field.svelte` | ui: field |
  | `components/form/form-renderer.tsx` | `components/form/form-renderer.vue` | `components/form/form-renderer.svelte` | ui: skeleton |
  | `components/form/locale-switcher.tsx` | `components/form/locale-switcher.vue` | `components/form/locale-switcher.svelte` | ui: toggle-group |
  | `components/form/resource-form.tsx` | `components/form/resource-form.vue` | `components/form/resource-form.svelte` | ui: button |
  | `components/form/suggestions.tsx` | `components/form/suggestions.vue` | `components/form/suggestions.svelte` | ui: button |

  **components/fields** (49 files, 9,639 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/fields/builder.tsx` | `components/fields/builder.vue` | `components/fields/builder.svelte` | ui: button, command, dropdown-menu, field, popover |
  | `components/fields/checkbox-list.tsx` | `components/fields/checkbox-list.vue` | `components/fields/checkbox-list.svelte` | ui: button, checkbox, field, input |
  | `components/fields/checkbox.tsx` | `components/fields/checkbox.vue` | `components/fields/checkbox.svelte` | ui: checkbox, field |
  | `components/fields/code-editor.tsx` | `components/fields/code-editor.vue` | `components/fields/code-editor.svelte` | CodeMirror; ui: field |
  | `components/fields/color-picker.tsx` | `components/fields/color-picker.vue` | `components/fields/color-picker.svelte` | `color`, `color-picker`; ui: field, input-group, popover |
  | `components/fields/control-state.ts` | `components/fields/control-state.ts` | `components/fields/control-state.ts` |  |
  | `components/fields/date-range-picker.tsx` | `components/fields/date-range-picker.vue` | `components/fields/date-range-picker.svelte` | `date-picker`; ui: field, input-group |
  | `components/fields/date-time-picker.tsx` | `components/fields/date-time-picker.vue` | `components/fields/date-time-picker.svelte` | `date-picker`, `time-input`; ui: field, input, input-group, select |
  | `components/fields/editor-toolbar.tsx` | `components/fields/editor-toolbar.vue` | `components/fields/editor-toolbar.svelte` | `toggle`, `toolbar`; ui: toggle |
  | `components/fields/field-label.tsx` | `components/fields/field-label.vue` | `components/fields/field-label.svelte` | ui: button, field, tooltip |
  | `components/fields/file-drop-zone.tsx` | `components/fields/file-drop-zone.vue` | `components/fields/file-drop-zone.svelte` | `file-input`; ui: button |
  | `components/fields/file-items.tsx` | `components/fields/file-items.vue` | `components/fields/file-items.svelte` | ui: button |
  | `components/fields/file-upload.tsx` | `components/fields/file-upload.vue` | `components/fields/file-upload.svelte` | `image-cropper`; ui: button, field |
  | `components/fields/form-action-trigger.tsx` | `components/fields/form-action-trigger.vue` | `components/fields/form-action-trigger.svelte` | ui: alert-dialog, input-group, tooltip |
  | `components/fields/form-actions.tsx` | `components/fields/form-actions.vue` | `components/fields/form-actions.svelte` | ui: input-group, skeleton |
  | `components/fields/grid.tsx` | `components/fields/grid.vue` | `components/fields/grid.svelte` | markup |
  | `components/fields/image-editor.tsx` | `components/fields/image-editor.vue` | `components/fields/image-editor.svelte` | `image-cropper`; ui: button, dialog, toggle-group |
  | `components/fields/item-list.tsx` | `components/fields/item-list.vue` | `components/fields/item-list.svelte` | `primitive`; ui: alert-dialog, button |
  | `components/fields/key-value.tsx` | `components/fields/key-value.vue` | `components/fields/key-value.svelte` | ui: button, field, input |
  | `components/fields/markdown-editor.tsx` | `components/fields/markdown-editor.vue` | `components/fields/markdown-editor.svelte` | ui: field, tabs, textarea |
  | `components/fields/one-time-code-input.tsx` | `components/fields/one-time-code-input.vue` | `components/fields/one-time-code-input.svelte` | `otp-input`; ui: field |
  | `components/fields/option-form.tsx` | `components/fields/option-form.vue` | `components/fields/option-form.svelte` | ui: button, dialog, field, skeleton |
  | `components/fields/radio.tsx` | `components/fields/radio.vue` | `components/fields/radio.svelte` | ui: field, radio-group |
  | `components/fields/repeater.tsx` | `components/fields/repeater.vue` | `components/fields/repeater.svelte` | ui: button, collapsible, field, table |
  | `components/fields/rich-editor/block-dialog.tsx` | `components/fields/rich-editor/block-dialog.vue` | `components/fields/rich-editor/block-dialog.svelte` | ui: button, dialog, field, skeleton |
  | `components/fields/rich-editor/collaboration.ts` | `components/fields/rich-editor/collaboration.ts` | `components/fields/rich-editor/collaboration.ts` | TipTap |
  | `components/fields/rich-editor/custom-block.tsx` | `components/fields/rich-editor/custom-block.vue` | `components/fields/rich-editor/custom-block.svelte` | TipTap; ui: button, skeleton |
  | `components/fields/rich-editor/extensions.ts` | `components/fields/rich-editor/extensions.ts` | `components/fields/rich-editor/extensions.ts` | TipTap |
  | `components/fields/rich-editor/index.tsx` | `components/fields/rich-editor/index.vue` | `components/fields/rich-editor/index.svelte` | `file-input`, `trigger-menu`; TipTap; ui: field |
  | `components/fields/rich-editor/mentions.ts` | `components/fields/rich-editor/mentions.ts` | `components/fields/rich-editor/mentions.ts` | `trigger-menu`; TipTap |
  | `components/fields/rich-editor/toolbar-menus.tsx` | `components/fields/rich-editor/toolbar-menus.vue` | `components/fields/rich-editor/toolbar-menus.svelte` | `menu`, `toolbar`; ui: dropdown-menu |
  | `components/fields/rich-editor/toolbar.tsx` | `components/fields/rich-editor/toolbar.vue` | `components/fields/rich-editor/toolbar.svelte` | `toolbar`; TipTap; ui: dropdown-menu |
  | `components/fields/rich-editor/tools-context.tsx` | `components/fields/rich-editor/tools-context.vue` | `components/fields/rich-editor/tools-context.svelte` | `popover`; TipTap; ui: button, field, input, popover |
  | `components/fields/rich-editor/tools.ts` | `components/fields/rich-editor/tools.ts` | `components/fields/rich-editor/tools.ts` | TipTap |
  | `components/fields/rich-editor/use-collaboration.ts` | `components/fields/rich-editor/use-collaboration.ts` | `components/fields/rich-editor/use-collaboration.ts` | TipTap |
  | `components/fields/section.tsx` | `components/fields/section.vue` | `components/fields/section.svelte` | ui: button |
  | `components/fields/select-parts.tsx` | `components/fields/select-parts.vue` | `components/fields/select-parts.svelte` | `combobox`, `select`; ui: button, combobox, input-group, select |
  | `components/fields/select-relationship.tsx` | `components/fields/select-relationship.vue` | `components/fields/select-relationship.svelte` | `async-options`, `combobox`; ui: combobox, input-group |
  | `components/fields/select.tsx` | `components/fields/select.vue` | `components/fields/select.svelte` | `async-options`, `select`; ui: combobox, field, select |
  | `components/fields/slider.tsx` | `components/fields/slider.vue` | `components/fields/slider.svelte` | `slider`; ui: field |
  | `components/fields/sortable.tsx` | `components/fields/sortable.vue` | `components/fields/sortable.svelte` | `primitive`; ui: button |
  | `components/fields/table-select.tsx` | `components/fields/table-select.vue` | `components/fields/table-select.svelte` | ui: button, dialog, skeleton |
  | `components/fields/tags-input.tsx` | `components/fields/tags-input.vue` | `components/fields/tags-input.svelte` | `combobox`; ui: button, combobox, field |
  | `components/fields/text-input.tsx` | `components/fields/text-input.vue` | `components/fields/text-input.svelte` | `password-input`; ui: field, input, input-group |
  | `components/fields/textarea.tsx` | `components/fields/textarea.vue` | `components/fields/textarea.svelte` | ui: field, textarea |
  | `components/fields/time-picker.tsx` | `components/fields/time-picker.vue` | `components/fields/time-picker.svelte` | ui: field, input |
  | `components/fields/toggle-buttons.tsx` | `components/fields/toggle-buttons.vue` | `components/fields/toggle-buttons.svelte` | ui: field, toggle-group, tooltip |
  | `components/fields/toggle.tsx` | `components/fields/toggle.vue` | `components/fields/toggle.svelte` | ui: field, switch |
  | `components/fields/tree-select.tsx` | `components/fields/tree-select.vue` | `components/fields/tree-select.svelte` | `tree`; ui: button, field, popover |

  **components/table** (32 files, 5,461 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/table/client-data-table.tsx` | `components/table/client-data-table.vue` | `components/table/client-data-table.svelte` | markup |
  | `components/table/column-manager.tsx` | `components/table/column-manager.vue` | `components/table/column-manager.svelte` | ui: button, checkbox, dialog, input, label, popover, separator, toggle-group, tooltip |
  | `components/table/data-table-bulk-bar.tsx` | `components/table/data-table-bulk-bar.vue` | `components/table/data-table-bulk-bar.svelte` | ui: dropdown-menu |
  | `components/table/data-table-cards.tsx` | `components/table/data-table-cards.vue` | `components/table/data-table-cards.svelte` | ui: button, collapsible, label |
  | `components/table/data-table-cells.tsx` | `components/table/data-table-cells.vue` | `components/table/data-table-cells.svelte` | `checkbox`; ui: checkbox |
  | `components/table/data-table-empty.tsx` | `components/table/data-table-empty.vue` | `components/table/data-table-empty.svelte` | ui: button |
  | `components/table/data-table-expansion.tsx` | `components/table/data-table-expansion.vue` | `components/table/data-table-expansion.svelte` | ui: button, skeleton |
  | `components/table/data-table-grid.tsx` | `components/table/data-table-grid.vue` | `components/table/data-table-grid.svelte` | TanStack Table; ui: button, skeleton, table |
  | `components/table/data-table-group-row.tsx` | `components/table/data-table-group-row.vue` | `components/table/data-table-group-row.svelte` | ui: button, table |
  | `components/table/data-table-header-tooltip.tsx` | `components/table/data-table-header-tooltip.vue` | `components/table/data-table-header-tooltip.svelte` | ui: tooltip |
  | `components/table/data-table-live.tsx` | `components/table/data-table-live.vue` | `components/table/data-table-live.svelte` | ui: button |
  | `components/table/data-table-pagination.tsx` | `components/table/data-table-pagination.vue` | `components/table/data-table-pagination.svelte` | ui: button, input, select |
  | `components/table/data-table-polling.tsx` | `components/table/data-table-polling.vue` | `components/table/data-table-polling.svelte` | ui: button, tooltip |
  | `components/table/data-table-reorder.tsx` | `components/table/data-table-reorder.vue` | `components/table/data-table-reorder.svelte` | TanStack Table; ui: table |
  | `components/table/data-table-row.tsx` | `components/table/data-table-row.vue` | `components/table/data-table-row.svelte` | `primitive`; ui: table |
  | `components/table/data-table-scroll.tsx` | `components/table/data-table-scroll.vue` | `components/table/data-table-scroll.svelte` | markup |
  | `components/table/data-table-summary.tsx` | `components/table/data-table-summary.vue` | `components/table/data-table-summary.svelte` | ui: skeleton, table |
  | `components/table/data-table-tabs.tsx` | `components/table/data-table-tabs.vue` | `components/table/data-table-tabs.svelte` | ui: tabs |
  | `components/table/data-table-view.tsx` | `components/table/data-table-view.vue` | `components/table/data-table-view.svelte` | ui: button, label, popover, select, separator |
  | `components/table/data-table.tsx` | `components/table/data-table.vue` | `components/table/data-table.svelte` | ui: skeleton |
  | `components/table/late-props.ts` | `components/table/late-props.ts` | `components/table/late-props.ts` |  |
  | `components/table/list-cards.tsx` | `components/table/list-cards.vue` | `components/table/list-cards.svelte` | TanStack Table; ui: skeleton |
  | `components/table/list-frame.tsx` | `components/table/list-frame.vue` | `components/table/list-frame.svelte` | ui: skeleton, tabs |
  | `components/table/list-toolbar.tsx` | `components/table/list-toolbar.vue` | `components/table/list-toolbar.svelte` | ui: input |
  | `components/table/reorder-controls.tsx` | `components/table/reorder-controls.vue` | `components/table/reorder-controls.svelte` | ui: button, table |
  | `components/table/saved-views-menu.tsx` | `components/table/saved-views-menu.vue` | `components/table/saved-views-menu.svelte` | ui: alert-dialog, button, checkbox, dialog, dropdown-menu, field, input |
  | `components/table/use-list-table.tsx` | `components/table/use-list-table.vue` | `components/table/use-list-table.svelte` | TanStack Table |
  | `components/table/use-row-expansion.tsx` | `components/table/use-row-expansion.vue` | `components/table/use-row-expansion.svelte` | markup |
  | `components/table/use-row-target.ts` | `components/table/use-row-target.ts` | `components/table/use-row-target.ts` |  |
  | `components/table/use-rows-context.tsx` | `components/table/use-rows-context.vue` | `components/table/use-rows-context.svelte` | TanStack Table |
  | `components/table/use-table-layout.ts` | `components/table/use-table-layout.ts` | `components/table/use-table-layout.ts` |  |
  | `components/table/view-popover.tsx` | `components/table/view-popover.vue` | `components/table/view-popover.svelte` | ui: button, popover, skeleton |

  **components/columns** (13 files, 1,261 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/columns/cell-write.tsx` | `components/columns/cell-write.vue` | `components/columns/cell-write.svelte` | markup |
  | `components/columns/checkbox-column.tsx` | `components/columns/checkbox-column.vue` | `components/columns/checkbox-column.svelte` | ui: checkbox |
  | `components/columns/color-column.tsx` | `components/columns/color-column.vue` | `components/columns/color-column.svelte` | ui: button |
  | `components/columns/color.tsx` | `components/columns/color.vue` | `components/columns/color.svelte` | markup |
  | `components/columns/column-cell.tsx` | `components/columns/column-cell.vue` | `components/columns/column-cell.svelte` | ui: skeleton |
  | `components/columns/editable-cell.tsx` | `components/columns/editable-cell.vue` | `components/columns/editable-cell.svelte` | markup |
  | `components/columns/icon-column.tsx` | `components/columns/icon-column.vue` | `components/columns/icon-column.svelte` | markup |
  | `components/columns/image-column.tsx` | `components/columns/image-column.vue` | `components/columns/image-column.svelte` | markup |
  | `components/columns/placeholder.tsx` | `components/columns/placeholder.vue` | `components/columns/placeholder.svelte` | ui: skeleton |
  | `components/columns/select-column.tsx` | `components/columns/select-column.vue` | `components/columns/select-column.svelte` | ui: button, combobox, select |
  | `components/columns/text-column.tsx` | `components/columns/text-column.vue` | `components/columns/text-column.svelte` | ui: button |
  | `components/columns/text-input-column.tsx` | `components/columns/text-input-column.vue` | `components/columns/text-input-column.svelte` | ui: input-group |
  | `components/columns/toggle-column.tsx` | `components/columns/toggle-column.vue` | `components/columns/toggle-column.svelte` | markup |

  **components/filters** (13 files, 1,531 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/filters/add-filter-menu.tsx` | `components/filters/add-filter-menu.vue` | `components/filters/add-filter-menu.svelte` | ui: button, dropdown-menu |
  | `components/filters/date-filter.tsx` | `components/filters/date-filter.vue` | `components/filters/date-filter.svelte` | `date-picker`, `time-input`; ui: button, input-group, label |
  | `components/filters/filter-combobox.tsx` | `components/filters/filter-combobox.vue` | `components/filters/filter-combobox.svelte` | `async-options`, `combobox`; ui: button, combobox |
  | `components/filters/filter-indicators.tsx` | `components/filters/filter-indicators.vue` | `components/filters/filter-indicators.svelte` | ui: button |
  | `components/filters/filter-select.tsx` | `components/filters/filter-select.vue` | `components/filters/filter-select.svelte` | ui: select |
  | `components/filters/filters-button.tsx` | `components/filters/filters-button.vue` | `components/filters/filters-button.svelte` | markup |
  | `components/filters/filters-popup.tsx` | `components/filters/filters-popup.vue` | `components/filters/filters-popup.svelte` | ui: button, dialog, popover, sheet |
  | `components/filters/form-filter.tsx` | `components/filters/form-filter.vue` | `components/filters/form-filter.svelte` | markup |
  | `components/filters/query-builder.tsx` | `components/filters/query-builder.vue` | `components/filters/query-builder.svelte` | ui: button, input, select |
  | `components/filters/query-filter.tsx` | `components/filters/query-filter.vue` | `components/filters/query-filter.svelte` | `checkbox`; ui: checkbox, label, switch |
  | `components/filters/select-filter.tsx` | `components/filters/select-filter.vue` | `components/filters/select-filter.svelte` | ui: skeleton |
  | `components/filters/table-filters.tsx` | `components/filters/table-filters.vue` | `components/filters/table-filters.svelte` | ui: button, collapsible, skeleton |
  | `components/filters/ternary-filter.tsx` | `components/filters/ternary-filter.vue` | `components/filters/ternary-filter.svelte` | markup |

  **components/entries** (11 files, 783 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/entries/code-entry.tsx` | `components/entries/code-entry.vue` | `components/entries/code-entry.svelte` | CodeMirror |
  | `components/entries/color-entry.tsx` | `components/entries/color-entry.vue` | `components/entries/color-entry.svelte` | markup |
  | `components/entries/entry-label.ts` | `components/entries/entry-label.ts` | `components/entries/entry-label.ts` |  |
  | `components/entries/entry.tsx` | `components/entries/entry.vue` | `components/entries/entry.svelte` | ui: field, skeleton, tooltip |
  | `components/entries/field-value.tsx` | `components/entries/field-value.vue` | `components/entries/field-value.svelte` | ui: skeleton |
  | `components/entries/icon-entry.tsx` | `components/entries/icon-entry.vue` | `components/entries/icon-entry.svelte` | markup |
  | `components/entries/image-entry.tsx` | `components/entries/image-entry.vue` | `components/entries/image-entry.svelte` | markup |
  | `components/entries/key-value-entry.tsx` | `components/entries/key-value-entry.vue` | `components/entries/key-value-entry.svelte` | ui: table |
  | `components/entries/repeatable-entry.tsx` | `components/entries/repeatable-entry.vue` | `components/entries/repeatable-entry.svelte` | ui: table |
  | `components/entries/rich-text.tsx` | `components/entries/rich-text.vue` | `components/entries/rich-text.svelte` | markup |
  | `components/entries/text-entry.tsx` | `components/entries/text-entry.vue` | `components/entries/text-entry.svelte` | ui: button, tooltip |

  **components/actions** (14 files, 2,321 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/actions/action-chunks.ts` | `components/actions/action-chunks.ts` | `components/actions/action-chunks.ts` |  |
  | `components/actions/action-group-menu.tsx` | `components/actions/action-group-menu.vue` | `components/actions/action-group-menu.svelte` | `menu`; ui: button-group, dropdown-menu |
  | `components/actions/action-modal-header.tsx` | `components/actions/action-modal-header.vue` | `components/actions/action-modal-header.svelte` | markup |
  | `components/actions/action-modal.tsx` | `components/actions/action-modal.vue` | `components/actions/action-modal.svelte` | markup |
  | `components/actions/action-runner.tsx` | `components/actions/action-runner.vue` | `components/actions/action-runner.svelte` | markup |
  | `components/actions/action-trigger.tsx` | `components/actions/action-trigger.vue` | `components/actions/action-trigger.svelte` | ui: dropdown-menu |
  | `components/actions/builtin-actions.tsx` | `components/actions/builtin-actions.vue` | `components/actions/builtin-actions.svelte` | markup |
  | `components/actions/confirmation-modal.tsx` | `components/actions/confirmation-modal.vue` | `components/actions/confirmation-modal.svelte` | ui: alert-dialog |
  | `components/actions/form-modal.tsx` | `components/actions/form-modal.vue` | `components/actions/form-modal.svelte` | ui: alert-dialog, button, dialog, dropdown-menu, field, sheet |
  | `components/actions/header-actions.tsx` | `components/actions/header-actions.vue` | `components/actions/header-actions.svelte` | ui: dropdown-menu |
  | `components/actions/page-header-actions.tsx` | `components/actions/page-header-actions.vue` | `components/actions/page-header-actions.svelte` | markup |
  | `components/actions/record-actions.tsx` | `components/actions/record-actions.vue` | `components/actions/record-actions.svelte` | markup |
  | `components/actions/record-view-modal.tsx` | `components/actions/record-view-modal.vue` | `components/actions/record-view-modal.svelte` | ui: dialog |
  | `components/actions/view-modal.tsx` | `components/actions/view-modal.vue` | `components/actions/view-modal.svelte` | markup |

  **components/widgets** (6 files, 1,325 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/widgets/chart.tsx` | `components/widgets/chart.vue` | `components/widgets/chart.svelte` | Chart.js; ui: button, chart, select, table |
  | `components/widgets/dashboard-filters-loading.tsx` | `components/widgets/dashboard-filters-loading.vue` | `components/widgets/dashboard-filters-loading.svelte` | ui: field, skeleton |
  | `components/widgets/dashboard-filters.tsx` | `components/widgets/dashboard-filters.vue` | `components/widgets/dashboard-filters.svelte` | ui: button, field, popover |
  | `components/widgets/stats-overview.tsx` | `components/widgets/stats-overview.vue` | `components/widgets/stats-overview.svelte` | ui: button, card |
  | `components/widgets/table.tsx` | `components/widgets/table.vue` | `components/widgets/table.svelte` | markup |
  | `components/widgets/widget.tsx` | `components/widgets/widget.vue` | `components/widgets/widget.svelte` | ui: button, card, skeleton |

  **components/relation-managers** (4 files, 689 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/relation-managers/manager-prop.ts` | `components/relation-managers/manager-prop.ts` | `components/relation-managers/manager-prop.ts` | framework-free: moves to core beside the contract's `RelationManagerProp` first |
  | `components/relation-managers/relation-manager-form.tsx` | `components/relation-managers/relation-manager-form.vue` | `components/relation-managers/relation-manager-form.svelte` | ui: button, dialog, field, sheet |
  | `components/relation-managers/relation-manager-table.tsx` | `components/relation-managers/relation-manager-table.vue` | `components/relation-managers/relation-manager-table.svelte` | markup |
  | `components/relation-managers/relation-managers.tsx` | `components/relation-managers/relation-managers.vue` | `components/relation-managers/relation-managers.svelte` | ui: skeleton, tabs |

  **components/discussions** (4 files, 557 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/discussions/discussion-button.tsx` | `components/discussions/discussion-button.vue` | `components/discussions/discussion-button.svelte` | ui: button |
  | `components/discussions/discussion-composer.tsx` | `components/discussions/discussion-composer.vue` | `components/discussions/discussion-composer.svelte` | `trigger-menu`; ui: button, textarea |
  | `components/discussions/discussion-message.tsx` | `components/discussions/discussion-message.vue` | `components/discussions/discussion-message.svelte` | ui: avatar, button |
  | `components/discussions/discussion-sheet.tsx` | `components/discussions/discussion-sheet.vue` | `components/discussions/discussion-sheet.svelte` | ui: button |

  **components/assistant** (7 files, 999 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/assistant/assistant-button.tsx` | `components/assistant/assistant-button.vue` | `components/assistant/assistant-button.svelte` | ui: button |
  | `components/assistant/assistant.tsx` | `components/assistant/assistant.vue` | `components/assistant/assistant.svelte` | ui: button |
  | `components/assistant/composer.tsx` | `components/assistant/composer.vue` | `components/assistant/composer.svelte` | ui: button, textarea, toggle |
  | `components/assistant/message.tsx` | `components/assistant/message.vue` | `components/assistant/message.svelte` | ui: collapsible |
  | `components/assistant/page-offer.ts` | `components/assistant/page-offer.ts` | `components/assistant/page-offer.ts` |  |
  | `components/assistant/proposal-card.tsx` | `components/assistant/proposal-card.vue` | `components/assistant/proposal-card.svelte` | ui: button |
  | `components/assistant/use-conversation.ts` | `components/assistant/use-conversation.ts` | `components/assistant/use-conversation.ts` |  |

  **components/screens** (4 files, 592 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/screens/screen-actions.tsx` | `components/screens/screen-actions.vue` | `components/screens/screen-actions.svelte` | ui: alert-dialog, button, dialog, dropdown-menu, field, input |
  | `components/screens/screen-output.tsx` | `components/screens/screen-output.vue` | `components/screens/screen-output.svelte` | ui: button |
  | `components/screens/screen-table.tsx` | `components/screens/screen-table.vue` | `components/screens/screen-table.svelte` | ui: button |
  | `components/screens/screen-view.tsx` | `components/screens/screen-view.vue` | `components/screens/screen-view.svelte` | ui: button, card, skeleton |

  **components (top level)** (33 files, 4,144 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `components/action-progress.tsx` | `components/action-progress.vue` | `components/action-progress.svelte` | ui: button |
  | `components/activity-timeline.tsx` | `components/activity-timeline.vue` | `components/activity-timeline.svelte` | ui: avatar, collapsible, skeleton |
  | `components/ai-access.tsx` | `components/ai-access.vue` | `components/ai-access.svelte` | ui: alert-dialog, badge, button, checkbox, dialog, field, input, radio-group |
  | `components/auth-link.tsx` | `components/auth-link.vue` | `components/auth-link.svelte` | `button` |
  | `components/brand-logo.tsx` | `components/brand-logo.vue` | `components/brand-logo.svelte` | markup |
  | `components/create-link.tsx` | `components/create-link.vue` | `components/create-link.svelte` | markup |
  | `components/database-notifications-trigger.tsx` | `components/database-notifications-trigger.vue` | `components/database-notifications-trigger.svelte` | ui: button, sheet, sidebar |
  | `components/database-notifications.tsx` | `components/database-notifications.vue` | `components/database-notifications.svelte` | ui: button, sheet, skeleton |
  | `components/export-dialog.tsx` | `components/export-dialog.vue` | `components/export-dialog.svelte` | ui: button, checkbox, dialog, field, radio-group |
  | `components/global-search-results.tsx` | `components/global-search-results.vue` | `components/global-search-results.svelte` | ui: command |
  | `components/host-component.tsx` | `components/host-component.vue` | `components/host-component.svelte` | markup |
  | `components/host-element.tsx` | `components/host-element.vue` | `components/host-element.svelte` | markup |
  | `components/icon.tsx` | `components/icon.vue` | `components/icon.svelte` | markup |
  | `components/impersonation-banner.tsx` | `components/impersonation-banner.vue` | `components/impersonation-banner.svelte` | ui: button |
  | `components/import-dialog.tsx` | `components/import-dialog.vue` | `components/import-dialog.svelte` | ui: button, dialog, field, select |
  | `components/infolist-renderer.tsx` | `components/infolist-renderer.vue` | `components/infolist-renderer.svelte` | ui: skeleton |
  | `components/multi-factor-authentication.tsx` | `components/multi-factor-authentication.vue` | `components/multi-factor-authentication.svelte` | ui: alert-dialog, button, dialog, field, input |
  | `components/narrowing.tsx` | `components/narrowing.vue` | `components/narrowing.svelte` | ui: checkbox, field, radio-group |
  | `components/network-status.tsx` | `components/network-status.vue` | `components/network-status.svelte` | markup |
  | `components/notification-actions.tsx` | `components/notification-actions.vue` | `components/notification-actions.svelte` | `button`; ui: button |
  | `components/panel-link.tsx` | `components/panel-link.vue` | `components/panel-link.svelte` | markup |
  | `components/presence-avatars.tsx` | `components/presence-avatars.vue` | `components/presence-avatars.svelte` | ui: avatar, tooltip |
  | `components/record-changed-banner.tsx` | `components/record-changed-banner.vue` | `components/record-changed-banner.svelte` | ui: button |
  | `components/record-view.tsx` | `components/record-view.vue` | `components/record-view.svelte` | ui: skeleton |
  | `components/recovery-codes-dialog.tsx` | `components/recovery-codes-dialog.vue` | `components/recovery-codes-dialog.svelte` | ui: button, dialog |
  | `components/render-hook.tsx` | `components/render-hook.vue` | `components/render-hook.svelte` | markup |
  | `components/sub-navigation.tsx` | `components/sub-navigation.vue` | `components/sub-navigation.svelte` | ui: tabs |
  | `components/submit-button.tsx` | `components/submit-button.vue` | `components/submit-button.svelte` | ui: button |
  | `components/suspense.tsx` | `components/suspense.vue` | `components/suspense.svelte` | markup |
  | `components/toaster.tsx` | `components/toaster.vue` | `components/toaster.svelte` | ui: toast |
  | `components/transfer-options.tsx` | `components/transfer-options.vue` | `components/transfer-options.svelte` | markup |
  | `components/update-password-form.tsx` | `components/update-password-form.vue` | `components/update-password-form.svelte` | ui: field, input, input-group |
  | `components/when-shown.tsx` | `components/when-shown.vue` | `components/when-shown.svelte` | markup |

  **hooks** (32 files, 1,210 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `hooks/use-action-badge.ts` | `lib/use-action-badge.ts` | `lib/action-badge.svelte.ts` |  |
  | `hooks/use-action-link.ts` | `lib/use-action-link.ts` | `lib/action-link.svelte.ts` |  |
  | `hooks/use-action-modal.ts` | `lib/use-action-modal.ts` | `lib/action-modal.svelte.ts` |  |
  | `hooks/use-all-summaries.ts` | `lib/use-all-summaries.ts` | `lib/all-summaries.svelte.ts` |  |
  | `hooks/use-appearance.ts` | `lib/use-appearance.ts` | `lib/appearance.svelte.ts` |  |
  | `hooks/use-breakpoint.ts` | `lib/use-breakpoint.ts` | `lib/breakpoint.svelte.ts` |  |
  | `hooks/use-covers-window-bottom.ts` | `lib/use-covers-window-bottom.ts` | `lib/covers-window-bottom.svelte.ts` |  |
  | `hooks/use-database-notifications.ts` | `lib/use-database-notifications.ts` | `lib/database-notifications.svelte.ts` |  |
  | `hooks/use-field-focus.ts` | `lib/use-field-focus.ts` | `lib/field-focus.svelte.ts` |  |
  | `hooks/use-filter-labels.ts` | `lib/use-filter-labels.ts` | `lib/filter-labels.svelte.ts` |  |
  | `hooks/use-focus-first-error.ts` | `lib/use-focus-first-error.ts` | `lib/focus-first-error.svelte.ts` |  |
  | `hooks/use-form-store.ts` | `lib/use-form-store.ts` | `lib/form-store.svelte.ts` |  |
  | `hooks/use-global-search.ts` | `lib/use-global-search.ts` | `lib/global-search.svelte.ts` | `async-options` |
  | `hooks/use-hydrated.ts` | `lib/use-hydrated.ts` | `lib/hydrated.svelte.ts` |  |
  | `hooks/use-item-context.ts` | `lib/use-item-context.ts` | `lib/item-context.svelte.ts` |  |
  | `hooks/use-kept.ts` | `lib/use-kept.ts` | `lib/kept.svelte.ts` |  |
  | `hooks/use-key-bindings.ts` | `lib/use-key-bindings.ts` | `lib/key-bindings.svelte.ts` | `shortcuts` |
  | `hooks/use-list-announcement.ts` | `lib/use-list-announcement.ts` | `lib/list-announcement.svelte.ts` | `combobox` |
  | `hooks/use-list-session.ts` | `lib/use-list-session.ts` | `lib/list-session.svelte.ts` |  |
  | `hooks/use-live-record.ts` | `lib/use-live-record.ts` | `lib/live-record.svelte.ts` |  |
  | `hooks/use-mobile.ts` | `lib/use-mobile.ts` | `lib/mobile.svelte.ts` |  |
  | `hooks/use-polling.ts` | `lib/use-polling.ts` | `lib/polling.svelte.ts` |  |
  | `hooks/use-query-key.ts` | `lib/use-query-key.ts` | `lib/query-key.svelte.ts` |  |
  | `hooks/use-recent-records.ts` | `lib/use-recent-records.ts` | `lib/recent-records.svelte.ts` |  |
  | `hooks/use-route-focus.ts` | `lib/use-route-focus.ts` | `lib/route-focus.svelte.ts` |  |
  | `hooks/use-row-navigation.ts` | `lib/use-row-navigation.ts` | `lib/row-navigation.svelte.ts` |  |
  | `hooks/use-selected-tab-in-view.ts` | `lib/use-selected-tab-in-view.ts` | `lib/selected-tab-in-view.svelte.ts` |  |
  | `hooks/use-selection.ts` | `lib/use-selection.ts` | `lib/selection.svelte.ts` |  |
  | `hooks/use-shell-sidebar.ts` | `lib/use-shell-sidebar.ts` | `lib/shell-sidebar.svelte.ts` | ui: sidebar |
  | `hooks/use-snapshot.ts` | `lib/use-snapshot.ts` | `lib/snapshot.svelte.ts` |  |
  | `hooks/use-table-scrolling.ts` | `lib/use-table-scrolling.ts` | `lib/table-scrolling.svelte.ts` |  |
  | `hooks/use-unsaved-changes.ts` | `lib/use-unsaved-changes.ts` | `lib/unsaved-changes.svelte.ts` |  |

  **lib** (23 files, 974 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `lib/body.ts` | `lib/body.ts` | `lib/body.ts` |  |
  | `lib/browser-only.ts` | `lib/browser-only.ts` | `lib/browser-only.ts` |  |
  | `lib/client-table-features.ts` | `lib/client-table-features.ts` | `lib/client-table-features.ts` | TanStack Table |
  | `lib/clipboard.ts` | `lib/clipboard.ts` | `lib/clipboard.ts` |  |
  | `lib/cn-tables.gen.ts` | `lib/cn-tables.gen.ts` | `lib/cn-tables.gen.ts` |  |
  | `lib/cn.ts` | `lib/cn.ts` | `lib/cn.ts` |  |
  | `lib/code-highlight.ts` | `lib/code-highlight.ts` | `lib/code-highlight.ts` | CodeMirror |
  | `lib/form-width.ts` | `lib/form-width.ts` | `lib/form-width.ts` |  |
  | `lib/format.ts` | `lib/format.ts` | `lib/format.ts` |  |
  | `lib/host-page.tsx` | `lib/host-page.vue` | `lib/host-page.svelte` | markup |
  | `lib/http.ts` | `lib/http.ts` | `lib/http.ts` |  |
  | `lib/i18n.ts` | `lib/i18n.ts` | `lib/i18n.ts` |  |
  | `lib/lazy.ts` | `lib/lazy.ts` | `lib/lazy.ts` |  |
  | `lib/modal-width.ts` | `lib/modal-width.ts` | `lib/modal-width.ts` | framework-free: moves to core's `width.ts` beside `MAX_WIDTHS` first |
  | `lib/page-chunks.ts` | `lib/page-chunks.ts` | `lib/page-chunks.ts` |  |
  | `lib/pages.ts` | `lib/pages.ts` | `lib/pages.ts` |  |
  | `lib/panel-app.tsx` | `lib/panel-app.vue` | `lib/panel-app.svelte` | markup |
  | `lib/panel-context.tsx` | `lib/panel-context.vue` | `lib/panel-context.svelte` | markup |
  | `lib/realtime.ts` | `lib/realtime.ts` | `lib/realtime.ts` |  |
  | `lib/registry.ts` | `lib/registry.ts` | `lib/registry.ts` |  |
  | `lib/table-features.ts` | `lib/table-features.ts` | `lib/table-features.ts` | TanStack Table |
  | `lib/toast.ts` | `lib/toast.ts` | `lib/toast.ts` |  |
  | `lib/writes.ts` | `lib/writes.ts` | `lib/writes.ts` |  |

  **types** (2 files, 19 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `types/index.ts` | `types/index.ts` | `types/index.ts` |  |
  | `types/inertia.d.ts` | `types/inertia.d.ts` | `types/inertia.d.ts` |  |

  **css** (1 files, 121 lines)

  | React | Vue | Svelte | Stands on |
  |---|---|---|---|
  | `css/app.css` | `css/app.css` | `css/app.css` |  |

**T71.12 notes**
- **The look stays.** Before and after shots of each chart type that the corpus and The Forge draw, at 1440 and 390 in light and dark. The tooltip, the legend, the grid, the colors and the empty state match today's through the `external` tooltip and core's tokens.
- **Keyboard.** The "Show the data" table stays reachable from the keyboard, and the chart's docs say so. If Chart.js documents a way to give the canvas focus with the tooltip following it, the chart takes it; none is built by hand.
- **Nothing left behind.** Recharts and shadcn's `chart.tsx` go, with their dependencies, and the size budgets of the pages that draw a chart drop by what the move saves.

**T71.8 notes**
- **The crates.** `halogen-vue` and `halogen-svelte`, laid out as `halogen-react`: a type that implements `halogen::Renderer` (its ID, path, npm package, stylesheet, embedded bundle, framework specifiers, file extension `vue` or `svelte`, pages directory and `const SCHEMA`), its generators' stubs (custom field, column and entry, custom page, the extensions entry and its Vite config, the theme's stylesheet) in its framework, and `dist/`, CI's copy of its package's `dist/panel`. Each passes `halogen::testing::assert_renderer_conforms`.
- **The Go packages.** `halogenhq.dev/halogen/vue` and `halogenhq.dev/halogen/svelte`, laid out as `go/react`: `vue.New()` and `svelte.New()`, each a `laravel.Package` that serves its bundle under its asset namespace and that a panel names with `.Renderer(..)`, with its `dist/` embedded by `//go:embed all:dist`. Each passes `halogentest`'s renderer conformance (P70 T70.25), and P70 T70.54 runs Go's Forge under them.
- **The copies.** The `build` workflow builds each package and copies its `dist/panel` into its crate's and its Go package's `dist/` as real files; the `tests` workflow builds and copies them afresh and fails when a copy differs, as it does for React's.

**T71.10 notes**
- **One binary, three renderers.** `.renderer::<R>()` doesn't change the panel's type, so The Forge depends on the three crates, and its panels choose one from the app's own `FORGE_RENDERER` environment variable, React by default, in plain application code. The browser suite starts one server per renderer from the same binary with the setting, on consecutive ports from 8001 up.
- **The demo's own components.** The Forge's renderer components (`location`, `map-picker`, `next-meetup` and the `calendar` page) are written in Vue and Svelte beside React's, each built into the asset module of its renderer, and the props types come from the same `.schema.json` files; the Redirects plugin's notice, a custom element, runs as it is under each.
- **The suite.** `renderers` in `conformance/browser/playwright.config.ts` lists `react`, `vue` and `svelte`; every scenario passes in each renderer's projects with axe on every engine, and each renderer has its own screenshot baselines. A scenario about one renderer's internals carries its tag.
- **The coverage map.** The demo's README names the renderer setting and each renderer's components.

**Acceptance**
- `npm run check`, `types:check`, `test` and `build` pass at the root with the three renderers, and the neutrality gate passes with nothing excluded but each renderer's packages and the apps.
- Each renderer passes `runCorpus` and `runElements` with axe, and its crate and Go package pass the renderer conformance of their language.
- The Forge's browser suite passes under each renderer on every engine against the Rust backend, and P70 T70.54 runs it against the Go backend.
- A host on Vue or Svelte installs Halogen with `cargo add halogen halogen-vue` or `go get` of the module and its renderer, with no Node step, and `make:halogen-component` writes a component in the panel's framework.
- `git diff` of the phase touches nothing in `rust/halogen`, `rust/halogen-schema`, `rust/halogen-macros`, the Go module outside `go/vue` and `go/svelte`, `packages/core`, `packages/conformance` or `contract/`, apart from the commits that fix a coupling found by the binding rule.

**Design notes.**
- **Vue first, Svelte after it.** T71.2 settles the port map and each primitive's decisions on Vue, whose single-file components are closest to the React renderer's structure; the Svelte lanes reuse them, which is why Svelte's estimate is lower. The two run as parallel lanes once T71.2's primitives land.
- **By hand, not generated.** No tool converts React components to Vue or Svelte faithfully, and shadcn's ports sit on other bases (Reka UI, bits-ui), so the port is by hand onto UI SDK, as research section 4 records. A renderer that vendored shadcn-vue or shadcn-svelte would be a second design system beside Precision.
- **Estimate.** Each renderer rewrites every line of the React renderer in another framework and ports its primitives by hand, which is about twice P58's work (12 d), since P58 kept React and its components' logic: about 17 d for Vue and 15 d for Svelte. Ground, backends, conformance, demo and docs add about 11.5 d. P63, which built the neutral core, came to 21.5 d.

**Shared wiring.** P71 runs alone in wave Y7. `package.json` (root), `knip.jsonc`, `.github/workflows/**`, `rust/Cargo.toml`, the demo's `admin/mod.rs` and `README.md`, and `conformance/browser/playwright.config.ts` are shared between its lanes, and the README's scheduling notes give each to one.
