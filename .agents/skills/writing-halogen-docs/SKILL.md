---
name: writing-halogen-docs
description: Write and review whole Halogen pages, in docs/<section> written once for every language, in the sections that docs/rust and docs/go still hold, and in docs/shared. Use for navigation, front matter, language blocks and spans, matching headings across languages, Shop sample regions, live previews and their frozen scenes, compiler diagnostics, upgrade guides and the checks that keep the pages and both Shops in sync.
---

# Write Halogen documentation

Every pass writes the whole page from a blank file. A review's findings, a change to the code and a merge conflict are folded in before writing, so the page reads as one account of how the feature works. History belongs to git, the changelog and the upgrade guides. The same rule holds for this skill, its references and the other files that `AGENTS.md` lists.

Before writing:

1. Find the page and its neighbours in [the outline](outline.md).
2. Read the whole page, each language's rendering of it, and the declarations and tests that establish the behaviour. Check every default, limit, error and policy denial against the source.
3. Take the names, records and files that the reader works with from [Shop](shop.md).
4. Read the framework's guides for the version the app resolves. In `rust/`, `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` prints their directory, and in `go/`, `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` does.

`AGENTS.md` names the other primary sources, `testing-halogen` covers the suites and `halogen-frontend` the preview frame.

## The trees

| Source | What belongs there | Site path |
|---|---|---|
| `docs/<section>/<page>.md` | A page written once, which each language renders: declarations, tasks, tests and deployment in Laravel Rust and Laravel Go | `/<language>/docs/<version>/<section>/<page>` |
| `docs/<section>/<page>.<language>.md` | One language's whole page, where the languages share no prose | The language's path alone |
| `docs/rust/<section>/<page>.md`, `docs/go/<section>/<page>.md` | A section that keeps a page for each language until its move to `docs/<section>` (P80) | `/rust/docs/…` and `/go/docs/…` |
| `docs/shared/<page>.md` | The contract, the browser, client protocols and project policies | `/docs/<version>/shared/<page>` |

A section lives in one tree: `docs/<section>`, or `docs/rust/<section>` with `docs/go/<section>`, never both. A subject goes in Shared only when every language would write every sentence of it the same way. A custom component splits at its boundary: each language declares its typed props and registers it, Shared draws it, and the two halves link each other.

The pages describe the full design in the present tense. For work still to be built, read the owning spec in `roadmap/phases/` and the decisions in `roadmap/decisions.md`, and settle uncertain signatures before writing. The prose never mentions availability: `roadmap` in the front matter records unfinished work, and only the samples that need it are frozen.

D60 puts AI access and OAuth (P54), the MCP server (P55), the assistant (P56) and the HTTP API (P59) in v1 for Rust and Go. P70 brings them to Go: access and the two server interfaces in G12, the assistant in G13. Until Go has a feature, its headings stay on that feature's own pages, and a page that both languages need, such as policies, profile or testing, links the feature in prose.

`scripts/docs-pages.mjs` is the one renderer: `render(markdown, language, file)` turns a page of `docs/<section>` into what a language reads, and `pages(language)` lists a language's pages in its sidebar's order across both trees. `scripts/docs.mjs` writes each language's rendering, with Shared, as the Markdown that `halogen:mcp` searches, into both backends, and halogenhq.dev renders the same way. A page's path, its headings and its `description` are what an agent finds it by. Its includes are resolved and its front matter left out.

## Write a page once

A page of `docs/<section>` holds the words that every language shares once, and each language's own words in its block or span. GitHub shows the markers as text, so the source reads there too.

```md
Register the widget with :rust[`dashboard::<ShopDashboard>()`]:go[`Dashboards(ShopDashboard())`] on the panel.

:::rust
`ShopDashboard` implements `PanelPage` for the user type and path.
:::

:::go
`ShopDashboard` names its slug and its filters type.
:::
```

- **A block**, `:::rust` or `:::go` to `:::` on lines of their own, holds whole paragraphs, lists, tables, callouts, code and includes. A callout inside it takes the shorter fence, and the block a longer one: `::::rust`, then `:::note` to `:::`, then `::::`.
- **A span**, `:rust[…]` or `:go[…]`, holds inline text. Write a language's spans side by side, as above. Where a rendering leaves a span out, the space before it goes too when a space or a punctuation mark follows it.
- Neither takes a label or attributes, and neither nests in another. A bare `:rust` in prose stays text.
- Use a span for a name or a phrase, and a block for a sentence that differs beyond its names. A paragraph that the languages word differently is a block for each.
- Each language's rendering keeps the same H2 and H3 headings in the same order. Put headings outside blocks.

**Samples.** An include's language is its file's: a `.rs` file shows in Rust and a `.go` file in Go. The two includes of one sample stand side by side outside any block, and each rendering keeps its own. An include inside a block is that block's language. `preview` goes on the Rust include, and each rendering draws the scene under its own include of that region. A rejected Rust sample's quoted error is a `text` block inside a `:::rust` block, and a Go error the same in `:::go`.

**A whole page for one language.** `<page>.rust.md` and `<page>.go.md` are one language's page each, with a front matter of their own and no blocks, as each language's upgrade guide is. A page with one variant exists in that language alone, as a page that Go doesn't have yet. Variants keep one title and type. A folder never holds `<page>.md` beside a variant of it.

**Links.** A page of `docs/<section>` links another page of that tree by its file, as `../widgets/stats.md`, and a page of a section that keeps a page for each language by its Rust path, as `../rust/resources/scoping.md`, which each rendering turns into its own language's. A link that one language has goes in its block or span.

## Files and navigation

Every folder has a `meta.json` with a `title` and `pages`. `pages` lists each page slug and child folder once, with `index` for the landing page and separators such as `---Guides---` for groups. It holds no extension, path, link, extract or rest item, and a page with variants is listed once by its slug. `docs/rust/meta.json` sets the bands and the order of every section of both trees, `docs/go/meta.json` is its copy with Go's sections, and each section's file the order and groups of its pages. A section of `docs/<section>` has one `meta.json` for every language. Shared has its own list and shows in both sidebars.

[outline.md](outline.md) holds the same structure:

- `## <Band>`, as the Rust root's separators name it.
- `` ### <Title> · `<folder>` `` with the folder's exact title, then a paragraph on its scope.
- One `Page | Go | Purpose` table with each page once, its slug in backticks in the first cell and its Go mark in the second: blank, `†` or `Rust only`.

A move, split or addition changes everything that it touches together: links, sidebars, the outline, `docs/go/known-missing.json`, samples in both Shops, scenes and the demo's coverage map.

### Move a section to `docs/<section>`

1. Write each page once, from both languages' pages: their shared words once, their own in blocks and spans, and each pair of includes side by side. A Rust page that Go lacks becomes `<page>.rust.md` and keeps its entry in `known-missing.json`.
2. Move the section's `meta.json` to `docs/<section>`, delete `docs/rust/<section>` and `docs/go/<section>`, and keep the section in both roots' `meta.json`.
3. An include's path loses one `../`. A link to a section that keeps a page for each language takes its Rust path, `../rust/<section>/<page>.md`, and a link to the moved pages from such a section takes `../../<section>/<page>.md`. The READMEs and the coverage map link `docs/<section>/<page>.md`.
4. Rename `docs/rust/<section>` and `docs/go/<section>` in both Shops' comments.
5. Run `npm run test:docs`.

The last section to move takes the root's order to `docs/meta.json` and the missing list to `docs/`, deletes `docs/rust` and `docs/go`, and points the renderer and the test at them.

### Front matter

```yaml
---
title: TextInput
description: Collect one line of text, an email address, a number or a password.
type: reference
related:
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms
filament: TextInput
api:
  rust: halogen::form::TextInput
  go: halogenhq.dev/halogen/form.TextInput
---
```

| Key | Value |
|---|---|
| `title` | The site's H1, which for a component is its API name without backticks. Quote one that begins with `#` or `@` or holds a colon followed by a space. |
| `description` | One sentence of at most 25 words that stands alone, for search and for agents |
| `type` | `tutorial`, `how-to`, `explanation` or `reference` |
| `related` | Three to five pages, the most useful first |
| `prerequisites` | The explanations that the page needs, rarely more than two |
| `filament` | The Filament 6 equivalent, where one exists |
| `api` | On a page of `docs/<section>`, each language's item: the Rust path, and the Go import path with its identifier |
| `roadmap` | The phases that the page waits for, as `[P59]` |

The test refuses any other key. One front matter serves every language, so its title and description hold for each. Paths in `related` and `prerequisites` leave out `.md`: `forms/validation`, `forms` for a section's index, `shared/glossary` for Shared. They resolve in each language that has the page, and on a page of `docs/go` against Rust's pages.

When a phase lands, check the implementation, move its samples into compiled files, rewrite the page and remove the phase. `roadmap` is left out when it would be empty, on Go pages and on historic upgrade guides.

## Headings and links

H2 and H3 headings name their section in words, such as “Maximum length”, and each language's option table carries its own spelling, `max_length` or `MaxLength`. A how-to's headings are tasks, an explanation's are noun phrases and a tutorial's are visible outcomes. Every language keeps the same H2 and H3 anchors in the same order, while H4s may differ.

An anchor is the one that Fumadocs' `remarkHeading` gives: it lowercases the text, keeps letters, numbers, underscores and hyphens, drops other punctuation and turns spaces into hyphens. A repeat takes `-1`, `-2` and so on. `## Export some columns [#export-only-some-columns]` keeps a deep link through a change of wording, and lets a Go heading keep a Rust anchor.

Link the first mention of a concept or an API by its name. What a link looks like depends on where it is read:

| From | Write |
|---|---|
| A page of `docs/<section>` | As [Write a page once](#write-a-page-once) says: `../widgets/stats.md`, `#maximum-length`, `../shared/glossary.md` or the Rust path of a page that each language keeps |
| A page of `docs/rust` or `docs/go` to its own language or to Shared | A relative path, such as `../forms/validation.md#text-rules`, `#maximum-length` or `../../shared/glossary.md`. Go links only its written pages. |
| A page of `docs/rust` or `docs/go` to `docs/<section>` | Its file, such as `../../widgets/stats.md`, which the site reads in the linking page's language |
| Shared to a language's page | The Rust path, such as `../rust/extending/custom-components.md`, which the site turns into the reader's language |
| A page to a repository file | `https://github.com/halogenhq/halogen/blob/main/<file>#<anchor>` |
| A page to an API item or the framework | docs.rs, pkg.go.dev, or `https://laravel.com/<language>/docs/0.x/<page>` |
| The repository's, crates', Go module's and npm packages' READMEs, `SECURITY.md`, `CHANGELOG.md` | The site's URL, since GitHub, crates.io, pkg.go.dev and npm show a page's directives raw and break its relative links. Use `https://halogenhq.dev/<language>/docs/0.x/<section>/<page>` and `https://halogenhq.dev/docs/0.x/shared/<page>` for the latest release. |
| `.github/CONTRIBUTING.md` | The site's URL at `main`, since contributors work on that branch |
| The demo's and Shop's READMEs | A relative path to the page's file, as in the coverage map's rows |

Verify each destination and its fragment. A comparison links Filament 6.

A page ends with **See also**: three to five links labelled by type, for the reader's next task, the explanation behind it, the lookup that applies and the test guide. Leave out a link that the first screen already has. A tutorial chapter ends with **Next** instead.

## Include samples from Shop

A page holds no `rust` or `go` fence. Each sample is a region of a file that its language's Shop compiles or tests (D69), and one ID names it in the source, on the page, in its preview and in the other language: the page's slug, a slash and a descriptive kebab-case name, such as `forms/text-input/customer-email`.

Existing `<page>/<n>` IDs stay. Their number recorded the sample's place among the fences of its page, and it stays as it is when the page's content moves. A sample that changes pages takes its destination page's prefix in both Shops, the includes, the scene's file and the scene maps together.

`//#region <id>` and `//#endregion <id>` stand on lines of their own around exactly what the reader writes, with a list element's trailing comma inside. A region may show a whole file, a function or a chain. Setup that only the example needs stays outside, but a test's region holds every name the test uses. A region that no page includes fails the docs test, so its markers go with its last include.

Each include is one line in a paragraph of its own. On a page of `docs/<section>`:

```md
::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/2]{meta='preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/2]{meta='title="admin/widgets/charts.go"'}
```

- The last `#` separates the file's path, relative to the page, from the region's ID. The site strips the markers, dedents the region and takes the language from the extension.
- An include takes `meta` and, for a rejected Rust sample alone, `lang`.
- Inside the single-quoted `meta`, `title` names the file in the reader's app and `preview` gives the scene's alt text, each in double quotes. Write `’` for an apostrophe, and keep double quotes out of the values.

Every other fence names its language. Commands, configuration, frontend code and output stay in the page, checked with their own tools, and output is only ever what you observed.

### Rust sample homes

Paths here start at `rust/examples/shop/`. Module names are snake_case, such as `text_input`, while IDs and frozen paths keep their slugs.

| Sample | File | What checks it |
|---|---|---|
| Shop's own code, or a definition that another page imports | Its real model, migration, resource, widget or module, `src/testing.rs`, or a test target such as `tests/panel_boots.rs` | The app and its tests. See [the modules that pages share](shop.md#modules-that-pages-share). |
| A variant of the reader's app | `docs/<group>/src/<page>.rs`, a `pub mod <descriptive_name>` in it | The docs crate compiles it as its library. Declare the page in `src/lib.rs`. |
| A test, or a variant with an item that Laravel Rust discovers | `docs/<group>/tests/samples/<page>.rs` | The crate's `samples` target. Declare the page in `tests/samples/main.rs`. |
| A plugin crate's test on `halogen::testing::plugin_app` | `tests/plugin_crate.rs` | A target that names nothing of `app`, whose authentication pages the plugin's application would refuse |
| Code the compiler rejects | `tests/compile_fail/<section>/<page>/<name>.rs` beside its `.stderr` | trybuild, which builds each file as a binary, so the rejected code sits outside `#[test]` |
| An API that waits for its phase | `samples/roadmap/<section>/<page>.rs` | Nothing compiles it. The page's `roadmap` names the phase. |
| A historic upgrade guide's, before and after alike | `samples/upgrade/<guide>.rs` | Nothing compiles it. It stays as the releases wrote it. |

Each docs group is a crate of its own, `halogen-shop-docs-<group>`, because one crate of every sample outgrows a hosted runner. A crate, and a preview target, expands about 20 `#[halogen::resource]` invocations at most, and a section that outgrows that splits along its sidebar's groups, as three do:

| Docs crate | Its pages |
|---|---|
| `docs/forms` | The index, form state, the guides and the reference pages |
| `docs/forms-fields` | The fields from text input to hidden |
| `docs/forms-rich-fields` | The fields from file upload to builder |
| `docs/tables` | The index and the guides but filter layout |
| `docs/tables-columns` | The columns |
| `docs/tables-filters` | Filter layout and the filters |
| `docs/resources` | The index, creating a resource, the definition, the list, create, edit and view pages, authorization and scoping |
| `docs/resources-structure` | Labels and URLs, simple and nested resources, relation managers, record pages, linking and widgets |
| `docs/resources-data` | Global search, lifecycle hooks, replacing writes, stale saves, soft deletes, exports, imports, lenses, record stores and the activity log |
| `docs/<section>` | All of another section's pages, as `docs/users-and-access` |

**Names in a sample.** A library takes its group's name, such as `forms_fields`, and depends on Shop's library as `app`. A library's sample says `crate::models`, `crate::admin` and the like, which its `src/lib.rs` imports from `app`, as the reader's app has them. A test says `app::` and imports its page's variant by the library's name, as `forms_fields::select::usage::CustomerResource`. A declaration in a `samples` target that the reader writes in their own app keeps `crate::`, which the target's `main.rs` imports. Each root imports only what its samples name, and allows dead code, since the reader's private items stay private.

**Discovered items stay out of the running app.** `#[listener]`, `#[singleton]`, `#[bind]`, `#[command]`, `#[job]`, `#[schedule::tasks]`, `#[seeder]`, `#[config::section]`, `#[laravel::auth::page]`, events, notifications, workflows and features go in a `samples` target, unless the definition is Shop's own.

**Tests run on the seeded shop.** `#[laravel::test]` takes its app from Shop's `src/testing.rs`. Test the real resource, and start an Edit submission from what its Edit page submits, as `docs/forms-rich-fields/tests/samples/key_value.rs` does with `submitted()`. When the page's declaration differs from Shop's, `#[laravel::test(app = with_status_column)]` names a function in the region that returns `app::testing::create_with(panel)`, with a doc comment that tells the reader when to leave `app = ..` out. The seed fills every list, so a test that counts rows searches for its own records. A pure assertion uses `#[test]`.

**Files that a sample reads.** A path in a region is the reader's app's, and the docs crate links Shop's file there, as `docs/extending/src/admin/plugins/stock_alerts/dist` links the plugin's bundle. A fixture of the sample's own goes under its crate's `tests/fixtures/`. Setup outside a region names Shop's files from the crate, as `../../themes/soft`. When a preview has to call a private builder, a helper outside the region exposes it.

Shop and its docs crates format at 90 columns (`rustfmt.toml`). Look at the markers again after formatting.

### Compiler errors and upgrades

````md
:::rust
::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}

```text
error[E0277]: …
```
:::
````

The site labels such a sample “Doesn't compile”. The compiler's error follows it right away in a `text` block, whose lines that begin with `error` the docs test looks up in the case's `.stderr`. `TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail` writes the expected diagnostics, on the toolchain that `rust/rust-toolchain.toml` pins and with the committed lock file. Check that the diff shows the intended failure, then run it again without the override.

Upgrade guides are ordered by minor version, newest first after the index. The newest one is checked against the code, and every older one keeps its samples in a single frozen file. A release with a Go migration has a Go guide too, as 0.5 does, under the Rust guide's title and type. Its headings and its regions' names are its own, so each guide is its language's variant once the section moves. The older guides are Rust only.

| Guide | Code before | Code after |
|---|---|---|
| Rust's newest, `upgrade/0-5` | Rejected cases in `tests/compile_fail/upgrade/v0_5/` | A crate of its own, `docs/upgrade`, with `src/v0_5.rs`, and `tests/samples/v0_5.rs` for a test. It exists while the guide has such a sample. |
| Go's `upgrade/0-5` and `upgrade/0-4` | Tables of the calls, with the errors that `go build` prints for them | `docs/upgrade/<guide>/` in Go Shop |
| Rust's `upgrade/0-4`, `upgrade/0-3` and `upgrade/0-2` | `samples/upgrade/<guide>.rs` | The same file |

The guide of the next release freezes the one before it, in one change:

1. Copy every region of the outgoing guide into `samples/upgrade/<guide>.rs`, as the release's tag has it, and point its includes there.
2. Delete its rejected cases, and the crate `docs/upgrade` with its line in the workspace. A region in Shop's own code, such as a migration's, loses its markers.
3. Mark the guide historic in the outline, and add the next one to the outline, `meta.json` and the upgrade index.

## Show a visible result

An include takes `preview` when the option shows at rest, as a required mark, a counter, an affix or a badge does. Saving, authorization, trimming, a hovered tooltip and a timeout need other evidence, and an interaction needs a light and a dark screenshot. Only a Rust include of a sample in a library, Shop's or a docs crate's, qualifies, on a page of forms, layouts, tables, infolists, actions, widgets, resources or notifications. Each rendering draws the scene under its own include of the region.

The alt text is one sentence that ends with a period. It describes the labels and values in view, with only the colours, icons and states that you checked. Verify that a field is empty before describing its placeholder, and check the narrow layout before promising a sidebar, vertical tabs or another option that depends on width.

### The frozen scene

`conformance/previews/<region>.json` is what the site draws under the code and what both languages' samples are compared with. Neither implementation writes it: you do. Its shape is a scene of `conformance/corpus/case.schema.json`, with `options` beside it for what a select's search finds, by field.

| Section | Builder in `docs/previews` | The sample's part | What the author writes around it |
|---|---|---|---|
| `forms`, `layouts` | `form_scene` | `form` | `operation`, `record`, `options` and `props.optionLabels`. Edit over a record, or Create with an empty one for a field's default. |
| `tables` | `list_scene` | `resource.table` | The rest of `resource`, `records`, and in `props` the `query`, `groups` and `tabCounts` |
| `infolists` | `infolist_scene` | `infolist` | `record`, whose repeatable items are `{ "values": …, "urls": {} }` |
| `actions` | `action_scene` | `actions` | `open`, the action that shows its modal, `resource`, and `record` for a record action |
| `widgets` | `widget_scene` | `data.preview` | `widgets`, which places the one widget |
| `notifications` | `notification_scene` | `toasts` | Nothing |
| `resources` | `resource_page_scene`, or `resource_page_scene_beside` for a resource that relates to another | `resource` and `headerActions` | `resourcePage` (`index`, `edit` or `view`), `record` or `records`, `options` and `props` |

The test compares the sample's part alone, so what the author writes around it is yours to get right:

- Use Shop's people and products, in the state the sample needs. A neighbour's scene over the same model is the best start.
- A select shows the label that `optionLabels` gives its field path, such as `customer_id` or `items.product_id`.
- A list's `records` stand in the order that its default sort gives, after its default filters, with the `query`, `groups` and `tabCounts` the server would send.
- The fields that an expression reads must be in the form. A closure over the record doesn't run, since a record is JSON.

### Map the region to its builder

The crate `docs/previews` has a test target per section, with more for the infolists' text entry and the tables' text column and text formatting. A target's `scenes()` pairs each region that its pages preview with the builder that the region shows:

```rust
(
    "forms/text-input/1",
    form_scene(forms_fields::text_input::usage::form(Form::new())),
),
```

A free table or infolist function goes through `preview!(table: Order, OrderPolicy, <function>)`, in `tests/preview/mod.rs`, which puts it in a resource, since only a resource names its relationships. `widget_scene` takes a stats overview, a stat, an array of stats or a chart, or a `laravel::Result` of one, and runs no database query. `resource_page_scene` asks Shop's seeded app for the scene's page, as an admin, in a panel with that resource.

`cargo test -p halogen-shop-docs-previews --test <target>` runs each region as a test of that name, and one that fails when the mapped regions, the previewed regions and the frozen scenes differ. A difference names its JSON pointer and leaves the sample's part under `CARGO_TARGET_TMPDIR`, in `previews/<region>.json`. Decide from the contract whether the sample or the scene is wrong, and never copy the output over a scene unread.

### Check the drawing

`npm test --workspace @halogenhq/react -- previews`, at the repository's root, draws each scene as the site's preview frame does, and fails on an unknown component or a console error. The frame, in `packages/react/preview/`, has no server: its `client.ts` answers a select's search from `options` and an action modal's `GET …/action-modal` with the footer actions that the scene's action declares.

Judge the look yourself, in both themes, at the widths the site draws its posters: 286, 433 and 661 px. Wait until code, fonts and animations settle, and use the height that the frame reports.

## Write a Go page

Go's words start from the page's slug, title, type and ordered H2 and H3 anchors, with its own prose, tables and samples: in `:::go` blocks and `:go[…]` spans on a page of `docs/<section>`, and in a page of its own in `docs/go`. The outline's `†` marks a procedure that differs, where the page follows Laravel Go's own steps for installation, package registration, testing or deployment. Where Go checks a declaration at boot, quote the error that `laravel.New` returns, with the problems that the panel's `Register` joins.

A page waits until every one of its sections holds in Go, setters, Shop's models and `halogentest` helpers included. Each page not yet written has one entry in `docs/go/known-missing.json`: its `page`, the `phase` that writes it and, when it waits on something that Go lacks, a `reason` that names it and its task. Publishing the page removes the entry. An upgrade guide has none, since each language writes its own. Go's sidebar is Rust's order and groups with only the written pages, its root titled `Go`.

Paths here start at `go/examples/shop/`.

| Sample | File |
|---|---|
| Shop's own code | The real file, as `admin/panel.go` |
| A variant | `docs/<section>/<page>/<dir>/`, under the reader's package name, with a package comment that names the page |
| A test that the page shows | A `_test.go` file beside the variant, on the seeded app from `tests.New(t)` |
| A test that no page shows | The page's file in `tests/samples` |

Two variants of one name go in separate directories. Setup goes in a neighbouring file outside the region, such as `shop.go`, and the imports that the reader needs inside it.

A Go region's ID is one that its Rust page includes, or an upgrade guide's own, and a page may include a subset. A Go include has no `preview`: the site draws the Rust sample's scene by the shared ID. `tests/scenes` holds the Go sample to the same part of that scene, through a map for each kind: `scenes` for forms, layouts, tables, infolists and record actions, `inputScenes` for a modal's fields, `pageScenes`, `widgetScenes` and `toastScenes`. Its test fails on a region that has a frozen scene and no entry.

## Write a shared page

A shared page is plain Markdown, with no include, language block or live preview. It shows JSON, TypeScript, TSX, JavaScript, CSS, shell commands that need no server, protocol exchanges and `text` output. Backend types and toolchains stay on each language's pages.

For behaviour on the wire, check `contract/v1`, `contract/README.md`, both backends' types and `packages/core/src/contract.gen.ts`, and cover absence against `null`, names, bounds and extension points. JavaScript is checked against the packages' public entries, a component's props come from the contract or its `.schema.json`, and a protocol shows real requests and responses. A contract change rewrites the pages it affects.

## Page templates

### Landing page

`index.md` opens with the result and the first choice the reader faces, with a small example when it makes that choice clearer. Its links are grouped as the sidebar groups them, followed by the prerequisites and the tests. A landing page is an `explanation`, except the tutorial's opening (`tutorial`) and the upgrade index (`how-to`).

### Tutorial chapter

A chapter shows its result in Shop with a screenshot and links the chapter before it under **Before you start**. It has three to six steps named for their outcomes, each with a short instruction, a titled file or a complete function, and evidence: a screenshot, observed output or a passing test. It ends with three to five outcomes under **What you built**, then **Next**.

The tutorial starts from a fresh application, tests only what its chapters build, and arrives at the store in `getting-started/example-apps`. The docs use that store's products, customers and orders throughout, and leave the magazine to The Forge.

### How-to

A how-to states its outcome and prerequisites, then gives the smallest complete solution, with its imports and a file title. A later chain is shown in its context, such as the resource's `table`. It covers the real variations, what is checked when, the exact rejections and their remedies, then an optional **Troubleshooting** by symptom and **See also**.

### Explanation

An explanation says why its subject matters and develops three to six ideas. Under **Why it works this way**, it describes the alternatives, Filament's approach and the reason for Halogen's choice. It has at most one diagram, with its source in the repository and the same content as steps or a table, and it links the tasks and lookups that apply the idea.

### Component reference

The page defines the component in one sentence. **Usage** shows the smallest titled example in its context and previews its visible effect. Then it states **Binds to** and **Compiles only on**, with the bounds and a collapsed diagnostic, or **Checked at boot** with Go's error. **Options** indexes every option of the component:

| Option | Method | Takes | Does |
|---|---|---|---|
| Maximum length | `max_length` | `usize` | Rejects longer input and shows a counter. |

Each option's name links to its H3 under a subject H2, which gives the visible result, the shortest chain, a preview where one applies, the constraints, the rejections and a link to the API item. An opt-out sits beside its option. Callbacks give their types and typed arguments, and a variant constructor gets a section or a page of its own. The family's basics page covers the options they share. The page ends with **Testing**, a sample and its guide, an optional **Troubleshooting** and **See also**.

### Lookup and upgrade references

A lookup opens with one sentence and a table. A longer entry grows into a synopsis, its flags and observed output. Each diagnostic gets a searchable heading, its verbatim message, its cause in one sentence and the fix in code.

An upgrade guide estimates the time for Shop and names what makes it longer. Near its start it lists the changes that compile and behave differently, since no diagnostic finds them. It links its changes under **High impact**, **Medium impact** and **Low impact**, each with **Likelihood of impact**, **You're affected if**, **How you'll notice** with the exact diagnostic, and **What to do** with samples before and after.

### Callouts

```md
:::note
The order number is the route key.
:::

:::warning
Recreating the tables deletes every order in this database.
:::

:::note[Coming from Filament]
An action declares its input as a typed struct.
:::
```

A page has at most two notes, and at most one of them is about a Filament habit that could mislead. A warning is for data loss, an access mistake or a silent failure.

## Code and voice

Write to the developer in the second person, with active verbs, the present tense and contractions. Keep what the developer writes apart from what the panel's user sees. Name the actor, the units, the limits and the denial. One sentence holds one idea and one paragraph one subject. Read the first screen aloud.

Samples use typed columns, action types and explicit callback arguments. Rust propagates errors with `?`, keeps `unwrap` and `expect` for tests and awaits only async calls. Go passes pointers to probe fields, returns errors and puts `ctx context.Context` first in a callback that does I/O. A comment explains only a reason that isn't obvious. Shiki emphasis is rare. Tabs hold alternatives, each block labelled for Markdown readers. Commands have no shell prompt and no title, and their output is a block of its own.

### Words and habits to avoid

Cut judgements of effort, sales claims, throat-clearing and repeated summaries, and replace praise with a result at a stated size. Give commands directly. Leave out release narration, rhetorical questions, stock comparisons, em dashes, jokes and exclamation marks. Link text describes its destination. State the limits, and where Filament leads.

### Words to leave out

Leave these out of prose, titles, descriptions and alt text, as whole words and phrases in any case. Code and link targets may hold them.

```text
simply
just
easy
easily
effortless
effortlessly
straightforward
powerful
seamless
seamlessly
robust
flexible
blazing
cutting-edge
game-changing
supercharge
elevate
leverage
utilize
empower
note that
it's worth noting
keep in mind
let's
we'll
in this guide
delve
crucial
vital
essential
comprehensive
realm
out of the box
under the hood
magic
click here
coming soon
planned
no longer
previously
currently
at the moment
for now
update:
edition
editions
```

### Names and length

Names follow the [vocabulary and setter grammar](../halogen-components/references/vocabulary.md) and Filament 6's current names. The first mention qualifies `TextInput::max_length`, and later ones say `max_length`. Each language keeps its own spelling: operation, expression, callback, ability and container size take `_on`, `_when`, `_with`, `_for` and `_from` in Rust and `On`, `When`, `Func`, `For` and `From` in Go. Laravel's validation names keep their spelling.

Tell a record from its model, a layout component from the wire schema, a schema page from a custom page and a renderer from a theme. “Boot check”, “policy”, “ability”, “asset module” and “custom element” mean one thing each. Visible labels are bold, such as **Save**, and keys (`Cmd+K`, `Ctrl+K`), commands, paths, types and values are code.

Name the framework Laravel Rust or Laravel Go, and quote “Laravel for Rust” or “Laravel for Go” only as the title of Laravel's own docs. A sentence about one language's Halogen says Halogen for Laravel Rust or Halogen for Laravel Go, then “in Rust” or “in Go” once the context is set. A page that says what Halogen runs on names the shipped languages in its text, never in its title or description, and names PHP only as next, on the roadmap. One language's pages and code are never an edition.

| Page | Words | When to split |
|---|---|---|
| Landing | 300–600 plus links | Keep the opening short |
| Tutorial chapter | 1,200–2,500 | Over six steps |
| How-to | 400–1,500 | Two independently searched tasks |
| Explanation | 800–2,000 | Two independent ideas |
| Component reference | 800–3,000 | Over 4,000, separate a variant |
| Lookup | As needed | Over 5,000, split by subject |
| Upgrade | As needed | One per release |

Sentences average fewer than 20 words, paragraphs hold at most five sentences and a heading comes at least every 400 words. A short answer stays short.

## Check the pages

`npm run test:docs`, at the repository's root, reads both trees with Fumadocs' parser, renders each page of `docs/<section>` for each language, and checks every rendering, without a database:

- **Navigation.** Each folder lists its pages and subfolders, the Rust root lists every section in its place, and no section is in both trees.
- **Front matter.** Each page has a body, a title and a description, only the keys above, `api` by language, and related pages and prerequisites that each of its languages has.
- **Languages.** Blocks and spans are well formed and only on pages of `docs/<section>`, a variant has none, and an include in a block is that block's language's. Each rendering of a page has the same H2 and H3 headings in order. Go has Rust's titles, types and filtered sidebars, and the missing list accounts for every Rust page without its Go page, apart from the upgrade guides.
- **Samples.** No page has a `rust` or `go` fence, and Shared has no include. Each include names a file of its language's Shop and a region that the file holds. A Rust region is under its page's ID, every Rust region is included, and a region in a library holds no test. A Go region carries an ID that its Rust page or a Go upgrade guide includes.
- **Rejected samples.** A rejected case has its `.stderr`, and a quoted error is in it.
- **Previews.** Each has alt text, a library sample on a page of a previewed section and a scene file.
- **Links.** Relative links, anchors and `blob/main` links resolve in each rendering and in the READMEs of the repository, `rust/halogen`, `rust/halogen-react`, the Rust Forge and both Shops, and a crate's relative links stay inside the crate.

A problem names the source file and line, and the language whose rendering shows it. Then check the samples that you changed. [Verification](shop.md#verification) lists Shop's own checks.

| Command | Covers |
|---|---|
| `cargo test -p halogen-shop-docs-<group>` | A docs crate's test samples and discovered declarations |
| `cargo test -p halogen-shop --test compile_fail` | Rejected programs and their diagnostics |
| `cargo test -p halogen-shop-docs-previews` | The Rust samples against their frozen scenes |
| `cargo test -p halogen-shop --doc` | The fences of the repository's and the `halogen` crate's READMEs |
| `go vet ./...` and `go test ./...` in `go/examples/shop/` | Go's samples, with their scenes |

CI's `docs` job runs `test:docs`, and lychee with `lychee.toml` over the docs, the READMEs, the changelog and the community files, offline, with this repository's GitHub URLs mapped to the checkout. A pull request runs it when it changes one of those, either Shop or the renderer. `full.yml` checks the web's links nightly and reports them in the job's summary, without failing. Anchors are the docs test's, since lychee can't read the site's `[#id]` syntax or the language blocks. The Rust job builds the docs crates one at a time, the previews last.

## Site and agent contract

The site reads the latest release's tag as `0.x` and the development branch as `main`. Readers choose a language at `/docs`, and an index takes its section's URL, such as `/rust/docs/0.x/forms`.

The version menu and the language switch keep the page and its anchor. When the other language lacks the page, the switch offers that language's section instead. A page of `docs/<section>` gives each language its rendering, at its own URL. Search covers the chosen language and Shared. Sources stay plain Markdown without JSX, with directives for callouts, cards, includes and language blocks. A light or dark poster holds a preview's height until its frame settles, and the served Markdown carries both in a `<picture>`.

| URL | Contents |
|---|---|
| `/llms.txt` | The languages and versions, the Filament map and the API documentation |
| `/llms.mdx/<language>/docs/<version>/llms.txt` | One language and version with Shared: descriptions and Markdown URLs |
| `/llms.mdx/<language>/docs/<version>/llms-full.txt` | Those pages in one file, with their previews' images |
| `/llms.mdx<page URL>.md` | One page with absolute Markdown links |

Languages and versions stay apart, and the site leaves out `roadmap`. Exact spellings, searchable errors and complete imports serve readers and agents alike. The guide teaches combinations, policy behaviour and remedies, while full signatures, bounds, feature gates and panics belong to the API documentation, which the guide links.
