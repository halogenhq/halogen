---
name: writing-halogen-docs
description: Write and review whole Halogen pages in docs/rust, docs/go and docs/shared. Use for navigation, front matter, matching headings across editions, Shop sample regions, live previews, compiler diagnostics, upgrade guides and the checks that keep the pages, outline and both Shops in sync.
---

# Write Halogen documentation

Find the page and its neighbours in [the outline](outline.md), and take the names, records and files the reader works with from [Shop](shop.md). Read the whole page, its counterpart in the other edition, the declarations and the tests that establish the behaviour. Check every default, limit, error and policy denial against the source.

Every pass writes the whole page from a blank file. Review findings, changes to the code and merge resolutions are folded in before writing, and the result reads as one account of how the feature works. History belongs to git, the changelog and the upgrade guides. The same rule holds for this skill, its references and the other files that `AGENTS.md` lists.

Read the framework's guides for the version the app resolves: in `rust/`, `node ../.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` prints their path, and in `go/`, `go list -m -f '{{.Dir}}' go.laravel.com` prints the module whose `docs/` holds them. `AGENTS.md` names the other primary sources. `testing-halogen` covers the test suites and `halogen-frontend` the preview frame.

## The three sets

| Source | What belongs there | Site path |
|---|---|---|
| `docs/rust/<section>/<page>.md` | Declarations, tasks, tests and deployment in Laravel for Rust | `/rust/docs/<version>/<section>/<page>` |
| `docs/go/<section>/<page>.md` | The same subjects in Laravel for Go, as each page can be verified | `/go/docs/<version>/<section>/<page>` |
| `docs/shared/<page>.md` | Contract, browser, client protocols and project policies common to both editions | `/docs/<version>/shared/<page>` |

A subject goes in Shared only when both editions would write every sentence of it the same way. A custom component splits at its boundary: each edition declares its typed props and registers it, Shared draws it, and the two halves link each other.

The Rust edition describes the full design in the present tense. For work still to be built, read the owning spec in `roadmap/phases/` and the decisions in `roadmap/decisions.md`, and settle uncertain signatures and behaviour before writing. Availability stays out of the prose: unfinished work is recorded in `roadmap`, and only the samples that need it are frozen.

D60 puts AI access, OAuth and enterprise access (P54), the MCP server (P55), the assistant (P56), dev-time MCP (P57) and the HTTP API (P59) in v1 for both editions. Rust covers each with its phase. P70 brings Go the development tools in G11, access and the two server interfaces in G12, and the assistant in G13. Until Go has a feature, its headings stay on that feature's pages, and pages that both editions need, such as policies, profile and testing, link it in prose. Each edition may add its own detail under a shared heading.

## Files and navigation

Every folder has a `meta.json` with a title. Its `pages` lists each page slug and child folder of that folder once, with `index` for the landing page and separators such as `---Guides---` for groups, and without extensions, links, extracts or rest items. The Rust root sets the bands and the order of sections, and each section's file the order and groups of its pages. Shared has a list of its own and shows in both sidebars.

[outline.md](outline.md) keeps that order. It has a `## Band`, then a `` ### Title · `folder` `` with the folder's exact title, a paragraph on its scope and one `Page | Go | Purpose` table, which lists each page once with its slug in backticks in the first cell and its edition mark in the second. The page's front matter supplies its title and type.

A move, split or addition covers the whole set of pages it affects in one change: their links, sidebars, the outline, Go's coverage and the samples. Check the demo's coverage map too.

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
---
```

The site writes the H1 from `title`, which for a component is its API name without backticks. Quote a YAML title that begins with `#` or `@` or holds a colon followed by a space. `description` is one sentence of at most 25 words that stands alone, for search and for agents. `type` is `tutorial`, `how-to`, `explanation` or `reference`.

`related` lists three to five pages, the most useful first, and `prerequisites` the explanations the page needs, rarely more than two. Paths leave out `.md`, and a section is named by its index. The test resolves `shared/glossary` in Shared and `forms/validation` against Rust's complete list, even on a Go page. `filament` gives the Filament 6 equivalent where one exists.

The only other key is `roadmap`, a list such as `roadmap: [P59]` of phases from the Phases table in `roadmap/README.md`, at least one of them unfinished. When a phase lands, check the implementation, move its samples into compiled files, rewrite the page and remove the phase. The key is left out when its list is empty, on Go pages and on historic upgrade guides.

## Headings and links

H2 and H3 headings name their section in words, such as “Maximum length”, and the editions' option tables carry `TextInput::max_length` and `MaxLength`. A how-to's headings are tasks, an explanation's noun phrases and a tutorial's visible outcomes. Both editions keep their H2 and H3 anchors in the same order, while H4s may differ.

An automatic anchor lowercases the text, keeps letters, numbers, underscores and hyphens, drops other punctuation and turns spaces into hyphens, and a repeat takes `-1`, `-2` and so on. `## Export some columns [#export-only-some-columns]` keeps a deep link through a change of wording, and lets a Go heading keep a Rust anchor.

Link the first mention of a concept or API by its name. Inside `docs/`, links are relative Markdown, such as `../forms/validation.md#text-rules`, `#maximum-length` or `../../shared/glossary.md`, which the site resolves. An edition links its own written pages and Shared, and Shared links the Rust path, such as `../rust/extending/custom-components.md`, which the site turns into the reader's edition.

Text that readers meet outside the docs links the site's pages. The repository's README, the crates' and packages' READMEs, `SECURITY.md`, `.github/CONTRIBUTING.md` and `CHANGELOG.md` show on GitHub, crates.io, npm and in a GitHub release's notes, where a page's directives show raw and a relative link breaks. Link the version the reader runs: `https://halogenhq.dev/rust/docs/0.x/<section>/<page>` and `https://halogenhq.dev/docs/0.x/shared/<page>` for the latest release, and `main` for the Go edition while its module is untagged and for the contributing guide, which describes the development branch. The demo's and Shop's READMEs serve contributors in the checkout, and link the pages' files relatively, as the coverage map's rows must.

A repository file is linked as `https://github.com/halogenhq/halogen/blob/main/<file>#<anchor>`. API items link to docs.rs and pkg.go.dev, and the framework's pages for readers to `https://laravel.com/<edition>/docs/0.x/<page>`. Verify each destination and its fragment. Comparisons link Filament 6.

A page ends with **See also**: three to five links labelled by type, for the reader's next task, the explanation behind it, the lookup that applies and the test guide, leaving out links already on the first screen. A tutorial chapter ends with **Next**.

## Include samples from Shop

D69 gives a sample one ID across its source, its page, its preview and its Go counterpart: the page's path within its edition without `.md`, a slash and a descriptive kebab-case name, such as `forms/text-input/customer-email`, in lowercase ASCII letters and digits joined by single hyphens.

Every existing `<page>/<n>` ID stays. Its number records the sample's original position among **all** the fences of its page, commands and output included, and it never changes when content moves within the page. A sample that changes pages moves its page prefix in both Shops, the includes and the scene references together.

`//#region <id>` and `//#endregion <id>` sit on lines of their own around exactly what the reader writes, with a list element's trailing comma inside. A region may show a whole file, a function or a chain. Setup that only the example uses stays outside it, but a test region holds every name its test uses, as the [test samples](#rust-sample-homes) do.

Each Fumadocs directive is one line, in a paragraph of its own between blank lines.

```md
::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="Ethan Carter’s form shows his name, email, phone and country."'}

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}
```

The last `#` separates the file's path, relative to the page, from the region's ID. The site strips the markers, dedents the region and takes its language from the extension unless `lang` overrides it, which Rust does for rejected samples alone. An include takes `lang` and `meta` only, each at most once. Inside the single-quoted `meta`, `title` names the file in the reader's app and `preview` gives the alt text, each value quoted once with double quotes. Write `’` for an apostrophe, and keep double quotes out of the values.

No page holds a `rust` or `go` fence. Every other fence names its language. Commands, configuration, frontend code and output stay in the page where they belong, checked with their own tools, and output is only ever what you observed.

### Rust sample homes

The paths below start at `rust/examples/shop/`. Rust module names are snake_case, such as `users_and_access` and `text_input`, while IDs and frozen paths keep their slugs.

The samples of the reader's app compile in the docs crates under `docs/`, since one crate of every sample outgrows a hosted runner. Each docs section has a crate, and forms, tables and resources have three, split along their sidebar groups. A crate expands at most about 20 `#[halogen::resource]` invocations, and a section that outgrows it splits along its groups the same way. A crate is the workspace member `halogen-shop-docs-<group>`, whose library takes the group's name, such as `forms_fields`, and which depends on Shop's library as `app`.

| Docs crate | Its section's pages |
|---|---|
| `docs/forms` | The index, form state, the guides and the reference pages |
| `docs/forms-fields` | The fields from text input to hidden |
| `docs/forms-rich-fields` | The fields from file upload to builder |
| `docs/tables` | The index and the guides but filter layout |
| `docs/tables-columns` | The columns |
| `docs/tables-filters` | Filter layout and the filters |
| `docs/resources` | The index, creating a resource, the definition, the list, create, edit and view pages, authorization and scoping |
| `docs/resources-structure` | Labels and URLs, simple and nested resources, relation managers, record pages, linking and widgets |
| `docs/resources-data` | Global search, lifecycle hooks, replacing writes, stale saves, soft deletes, exports, imports, record stores and the activity log |
| `docs/<section>` | All of another section's pages, as `docs/users-and-access` holds `docs/rust/users-and-access`'s |

| Sample | File | How it runs |
|---|---|---|
| Shop's own code or a definition another page imports | Its real model, migration, resource, widget, module, `src/testing.rs` or a test target of its own, such as `tests/panel_boots.rs` or `tests/mark_as_shipped.rs` | The app or its test owns the declaration. See [Shop's modules](shop.md#modules-that-pages-share). |
| A plugin crate's test on `halogen::testing::plugin_app` | `tests/plugin_crate.rs` | The target names nothing of `app`, whose authentication pages the plugin's application would refuse. |
| A variant of the reader's app | `docs/<group>/src/<page>.rs` | Declare the page with `pub mod <page>` in the crate's `src/lib.rs`. Each variant is a `pub mod <descriptive_name>` in the library. |
| A test or a variant with an item Laravel for Rust discovers | `docs/<group>/tests/samples/<page>.rs` | Declare the page with `mod <page>` in the crate's `tests/samples/main.rs`. The crate's `samples` target compiles these declarations and runs the tests. |
| A compiler rejection | `tests/compile_fail/<section>/<page>/<name>.rs` and its sibling `.stderr` | `tests/compile_fail.rs` runs trybuild, which builds each file as a binary, so the rejected code sits outside `#[test]`. |
| An API awaiting its phase | `samples/roadmap/<section>/<page>.rs` | Frozen under the page's `roadmap`. |
| A historic upgrade | `samples/upgrade/<guide>.rs` | Frozen as the releases wrote it. |

The reader's private items stay private, and the `#![allow(dead_code)]` of each docs library and `samples` target covers examples nothing uses. A library says `crate::models`, `crate::admin`, `crate::policies` and the like, which its `src/lib.rs` imports from `app` at its root, as the reader's app has them. A test says `app::` and imports its page's variant from the crate's library by the group's name, as `forms_fields::select::usage::CustomerResource`, while a declaration in a `samples` target that the reader writes in their own app keeps `crate::models`, `crate::admin`, `crate::events` and `crate::stores`, which the target's `main.rs` imports at its root. Each root imports only the modules its crate's samples name.

A path in a region is the reader's app's, and a docs crate links Shop's file at that path: `docs/extending` and `docs/plugins` embed the Stock Alerts bundle from `src/admin/plugins/stock_alerts/dist`, and `docs/testing` reads the stepper's schema from `resources/js/halogen`. Setup outside a region names Shop's files from the crate, as `../../themes/soft`. The plugin samples that load `database/migrations` load `docs/plugins`'s own, which both modules include, so each takes `#[allow(clippy::duplicate_mod)]`. When a preview has to call a private builder, a helper outside the region exposes it. Shop's `rustfmt.toml` sets 90 columns for Shop and its docs crates. Run rustfmt and clippy over the compiled samples, and look at the markers again after formatting.

Discovered variants stay in a `samples` target, out of the running app: `#[listener]`, `#[singleton]`, `#[bind]`, `#[command]`, `#[job]`, `#[schedule::tasks]`, `#[seeder]`, `#[config::section]`, `#[laravel::auth::page]`, events, notifications, workflows and features. A definition that belongs to Shop itself stays in its real module.

Application tests use `#[laravel::test]`, whose app comes from Shop's `src/testing.rs`, which calls `refresh_database()` and `seed_once(crate::seeders::database)`. Test the real resource, and start an Edit submission from what its Edit page submits, as `docs/forms-rich-fields/tests/samples/key_value.rs` does with `submitted()`. When the page's declaration differs from Shop's, the test names a function that serves a panel registering it, `#[laravel::test(app = with_status_column)]`, which returns `app::testing::create_with(panel)`, the seeded shop serving that panel. The region opens on the module's imports and holds that function, with a doc comment telling the reader that a test of their own app's panel leaves out `app = ..`, so the reader sees every name the test uses. The seed fills every list, so a test that counts rows searches for the records it created. A pure assertion uses `#[test]`.

The libraries build no tests, so a region that holds a test is a file of a crate's `tests/`. A sample that embeds files, such as a renderer crate's bundle, embeds a fixture under its crate's `tests/fixtures/`, as `docs/extending/tests/samples/renderer_integration.rs` embeds `tests/fixtures/svelte/dist`.

### Compiler errors and upgrades

```md
::include[../../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}
```

The site labels such a sample “Doesn't compile”. The compiler's error follows the include right away, in a `text` block, and the docs test compares its lines that begin with `error` with the case's `.stderr`. Write the expected diagnostics with `TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail` on the toolchain that `rust/rust-toolchain.toml` pins, with the committed lock file, check that the diff shows the intended failure, and run again without the override. CI compares them on that toolchain alone.

Upgrade guides are ordered by minor version, newest first after the index. For `upgrade/0-3`, the code before is in `tests/compile_fail/upgrade/v0_3/`, the code after compiles in `docs/upgrade/src/v0_3.rs`, the import's test is `docs/upgrade/tests/samples/v0_3.rs` and the origin migration is in `database/migrations/`. When the next guide takes its place, the outgoing guide's samples freeze together. The historic `upgrade/0-2` includes only `samples/upgrade/0-2.rs` and names its releases in its opening. Nothing under `samples/` compiles. Both guides are Rust only, and a release with a Go migration gets a Go guide.

## Show a visible result

A Rust include takes `preview` only when the option shows at rest, as a required mark, a counter, an affix or a badge does. Saving, authorization, trimming, a hovered tooltip and a timeout need other evidence, and interaction states paired light and dark screenshots. The site draws each scene by its region ID under the code.

The alt text is one sentence that ends with a period. It describes the visible labels and values, with only the colours, icons and states you checked. A toast stays on screen at the default bottom end for inspection. Verify that a field is empty before describing its placeholder, and check narrow layouts before promising a sidebar, vertical tabs or another option that depends on width.

### Match the include to its builder

The crate `docs/previews` writes the scenes. Its test target `tests/<section>.rs` covers a section's pages, and the infolists' text entry and the tables' text column and text formatting have targets of their own, so that no target expands more than about 20 resources. A target's `scenes()` has one entry per previewed region of its pages, which calls the builder the region shows from its docs crate's library: for `forms/text-input/1`, `tests/forms.rs` calls `form_scene(forms_fields::text_input::usage::form(Form::new()))`. Only library samples, in these sections, qualify.

| Section | Builder | What the reader sees |
|---|---|---|
| `forms`, `layouts` | `form_scene` | Edit with the first record's formatted states, or empty Create for an input with no records |
| `tables` | `list_scene` | The resource's list, empty when the table specifies an empty heading, description or icon |
| `infolists` | `infolist_scene` | View with the first record |
| `actions` | `action_scene` | The first action open, using the last record for a record action and no record for a resource action |
| `widgets` | `widget_scene` | Stats overview, single stat, array of stats or chart, including a `laravel::Result` around supported content |
| `notifications` | `notification_scene` | A toast built without sending it |
| `resources` | `resource_page_scene` | An explicit Index, Create, Edit or View with header actions. Edit takes the last record, View the first. |

A free table or infolist builder goes through `preview!`, in `tests/preview/mod.rs`, with the model, Shop's policy and the builder, whose resource resolves relationship names. Each use expands a resource and counts toward its target's 20. Widget content is prepared without a database query.

### Records and list state

`Sample`, in `tests/common/mod.rs` beside the builders, supplies the JSON records, the selected labels and the loaded options, and grows by the data a sample needs. Relationship labels are keyed by field path, such as `items.product_id` and `page.product.product_id`, and a tree or relationship select needs each selected label and the options it loads. `entry_states` wraps repeatable items as `{ "values": …, "urls": {} }`. The record check walks layouts down to named components and checks the first row of a populated list, so nested values are yours to check.

`list_state` applies default filters, grouping and sort levels, breaks ties by ID and supplies the query props, date groups and tab counts. Its `keeps` and `in_tab` agree with the server's predicates. `chosen_query` shows a sort or grouping the user picked. Read the JSON before describing an order, a badge or an empty list.

Serialized records can't run closures over the record, an Edit form can't show a Create default, and the fields an expression reads must be in the form. The frame has no live server: `packages/react/preview/client.ts` answers local select searches and the record modal's `actionModal` reload, for which it finds the action and returns its `footerActions` keyed by their `extraFooterActions` names. The renderer's test checks the labelled buttons of the dialog, **Restock and activate** beside **Add to stock** in `actions/modals/6` among them.

### Check the scene

Run `cargo test -p halogen-shop-docs-previews` in `rust/`, or add `--test <target>` for one section. A target's mapped IDs equal the IDs that its pages include with `preview`. It writes missing or changed `previews/<region>.json` files, removes its pages' obsolete ones and fails on drift or a missing record key. Review the changes, rerun, and commit the scenes with their pages.

Run `npm test --workspace @halogenhq/react -- previews` at the repository's root. `packages/react/src/previews.test.tsx` draws each scene through `scenePage` and `SceneView`, waits for its text and fails on unknown components and console errors. Check the look on its own, in both themes, at the poster widths of 286, 433 and 661 px, allowing for the frame's and the card's padding. Wait until code, fonts and animations settle, and use the height the frame reports.

## Write a Go page

A Go page starts from its Rust page's slug, title, type and ordered H2 and H3 anchors, and writes Go's own description, prose, tables and samples. A `†` in the outline marks a procedure that differs, where the page follows the framework's own steps for installation, package registration, testing or deployment. `reference/optional-features` describes each edition's mechanism. Where Go checks a declaration at boot, quote the error that `laravel.New` returns, with the problems `Register` joins through `errors.Join`.

A Go page waits until every one of its sections holds in Go, including the setters, Shop's models and the `halogentest` helpers. Each counterpart not yet written has one entry in `docs/go/known-missing.json`, with its `page`, an unfinished `phase` and, where useful, a `reason` that names the missing capability and its task. A `Rust only` page has neither a counterpart nor an entry. Publishing a Go page removes its entry. Go's sidebar copies Rust's order and groups, keeping only written pages and sections and dropping empty separators, with the root titled `Go` and Rust's section titles.

In `go/examples/shop/`, mark the real file, or put a variant in `docs/<section>/<page>/<dir>/` under the reader's package name, with a package comment that names the page. Variants go in separate directories, setup in a neighbouring `shop.go` outside the region, and the imports the reader needs inside it. Test samples are `_test.go` files that run on the seeded app from `tests.New(t)`. A test that no page includes goes in the page's file of `tests/samples`, not in a package of its own.

Every Go region takes an ID that its Rust page includes, and a page may include a subset. A Go include reuses the Rust scene by its ID, with no `preview` of its own, and each previewed Go sample is registered in `tests/scenes`, whose test compares the Go builder's JSON with the matching part of the Rust scene.

| Sample | Compared value |
|---|---|
| Form or layout, table, infolist | `form`, `resource.table`, `infolist` respectively |
| Record action or modal input | `actions` or `form.components` |
| Resource page | `resource` and `headerActions` |
| Widget or notification | `data.preview` or `toasts` |

## Write a shared page

A shared page is plain Markdown, with no includes and no live previews. It shows JSON, TypeScript, TSX, JavaScript, CSS, shell commands that don't depend on a server, protocol exchanges and `text` output, while backend types and toolchains stay on the edition pages.

For behaviour on the wire, check `contract/v1`, the contract's README, both backends' types and `packages/core/src/contract.gen.ts`, and cover absence against `null`, names, bounds and extension points. JavaScript is checked against the packages' public entries, a component's props come from the contract or the component's `.schema.json`, and a protocol shows real requests and responses. A contract change rewrites the pages it affects.

## Page templates

### Landing page

`index.md` opens with the result and the first choice the reader faces, with a small example when it makes that choice clearer. Its links are grouped as the sidebar groups them, followed by the prerequisites and the tests. A landing page is an `explanation`, except the tutorial's opening (`tutorial`) and the upgrade index (`how-to`).

### Tutorial chapter

A chapter shows its result in Shop with a screenshot and links the chapter before it under **Before you start**. It has three to six steps named for their outcomes, each with a short instruction, a titled file or a complete function, and evidence: a screenshot, observed output or a passing test. It ends with three to five outcomes under **What you built**, then **Next**.

The tutorial starts from a fresh application and tests only what its chapters build, and its result matches the finished store in `getting-started/example-apps`. The docs use the store's own products, customers and orders throughout, and The Forge's magazine stays the demo's.

### How-to

A how-to states its outcome and prerequisites, then gives the smallest complete solution, with its imports and a file title. A later chain is shown in its context, such as the resource's `table`. It covers the real variations, what is checked when, the exact rejections and their remedies, then an optional **Troubleshooting** by symptom and **See also**.

### Explanation

An explanation says why its subject matters and develops three to six ideas. Under **Why it works this way**, it describes the alternatives, Filament's approach and the reason for Halogen's choice. It has at most one diagram, with its source in the repository and the same content as steps or a table, and it links the tasks and lookups that apply the idea.

### Component reference

The page defines the component in one sentence. **Usage** shows the smallest titled example in its context and previews its visible effect. Then it states **Binds to** and **Compiles only on**, with the bounds and a collapsed diagnostic, or **Checked at boot** with Go's error. **Options** indexes every option of the component.

| Option | Method | Takes | Does |
|---|---|---|---|
| Maximum length | `max_length` | `usize` | Rejects longer input and shows a counter. |

Each option's name links to its H3 under a subject H2, which gives the visible result, the shortest chain, a preview where one applies, the constraints, the rejections and a link to the API item. An opt-out sits beside its option. Callbacks give their types and typed arguments, and a variant constructor gets a section or a page of its own. The family's basics page covers the options they share. The page ends with **Testing**, a sample and its guide, an optional **Troubleshooting** and **See also**.

### Lookup and upgrade references

A lookup opens with one sentence and a table. A longer entry grows into a synopsis, its flags and observed output. Each diagnostic gets a searchable heading, its verbatim message, its cause in one sentence and the fix in code.

An upgrade guide estimates the time for Shop and names what makes it longer. It links its changes under **High impact**, **Medium impact** and **Low impact**, each with **Likelihood of impact**, **You're affected if**, **How you'll notice** with the exact diagnostic, and **What to do** with samples before and after.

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

Write to the developer in the second person, with active verbs, the present tense and contractions. Keep what you write apart from what the panel's user sees. Name the actor, the units, the limits and the denial. One sentence holds one idea and one paragraph one subject. Read the first screen aloud.

Samples use typed columns, action types and explicit callback arguments. Rust propagates errors with `?`, keeps `unwrap` and `expect` for tests and awaits only async calls. Go passes pointers to probe fields, returns errors, puts `ctx context.Context` first in a callback that does I/O and is formatted with `gofmt`. Comments explain only reasons that aren't obvious. Shiki emphasis is rare. Tabs hold alternatives, each block labelled for Markdown readers. Commands have no shell prompt and no title, and their output is a block of its own.

### Words and habits to avoid

Cut judgements of effort, sales claims, throat-clearing and repeated summaries, and replace praise with a result at a stated size. Give commands directly. Leave out release narration, rhetorical questions, stock comparisons, em dashes, jokes and exclamation marks. Link text describes its destination. State the limits, and where Filament leads.

### Words the docs test rejects

Keep this heading and the following text block intact, one entry per line. `docs_pages.rs` checks whole words and phrases in prose, titles, descriptions and preview alt text. It ignores case and treats curly and straight apostrophes alike. Code, HTML, link targets and other metadata stay outside the check.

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
```

### Names and length

Names follow the [vocabulary and setter grammar](../halogen-components/references/vocabulary.md) and Filament 6's current names. The first mention qualifies `TextInput::max_length`, and later ones say `max_length`. Each edition keeps its own spelling: operation, expression, callback, ability and container size take `_on`, `_when`, `_with`, `_for` and `_from` in Rust and `On`, `When`, `Func`, `For` and `From` in Go. Laravel's validation names keep their spelling.

Tell a record from its model, a layout component from the wire schema, a schema page from a custom page and a renderer from a theme. “Boot check”, “policy”, “ability”, “asset module” and “custom element” mean one thing each. Name Laravel for Rust or Laravel for Go. Visible labels are bold, such as **Save**, and keys (`Cmd+K`, `Ctrl+K`), commands, paths, types and values are code.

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

Cargo runs in `rust/`. Start with `cargo test -p halogen-shop --test docs_pages`, which reads the pages with pulldown-cmark and their front matter with serde-saphyr, without a database. It checks these together:

- Each folder lists its pages and subfolders. The outline matches Rust's bands, section order, folder titles and page sets, Shared's pages included, with unique table rows in sidebar order.
- Each page has a body and valid front matter with only the keys above, whose related pages and prerequisites resolve. Go matches Rust's slugs, titles, types, filtered sidebars and ordered H2 and H3 anchors, and the missing list and the Rust-only marks account for every gap.
- No set has an inline Rust or Go fence, and Shared has no includes. A Rust include names a region under its page in the Shop file it names, its page includes every Rust region, and no region under a library's `src/` holds a test. Go includes resolve in Go Shop, and every Go region has a Rust sample's ID.
- Frozen samples fit their page's kind and phase. Rejected cases have their diagnostics, and quoted errors match. Each preview has nonempty alt text, an eligible source and a scene. The rejected words apply to every set.
- Relative links and Markdown anchors resolve in the docs and in the READMEs of the repository, `rust/halogen`, `rust/halogen-react`, the demo and both Shops, and a crate's relative links stay inside the crate. Repository `blob/main` links resolve in the checkout, Markdown fragments included. The Forge's coverage map links each placed feature to its page.

Then run the targets that hold the samples you changed.

| Command | Coverage |
|---|---|
| `cargo test -p halogen-shop-docs-<group>` | A docs crate's test samples and discovered declarations |
| `cargo test -p halogen-shop --test compile_fail` | Rejected programs and diagnostics |
| `cargo test -p halogen-shop-docs-previews` | Named scenes, followed by the renderer check above |
| `cargo test -p halogen-shop --doc` | The repository and `rust/halogen` README fences included by `src/lib.rs` |

CI builds the docs crates one at a time, since together they outgrow a hosted runner.

[Verification](shop.md#verification) lists Shop's full checks. In `go/examples/shop/`, run `go vet ./...` and `go test ./...`, which include the scene comparisons.

The `docs` job of `.github/workflows/ci.yml` runs lychee with `lychee.toml` over the docs and the READMEs offline, mapping this repository's `blob/main` and `tree/main` URLs to the checkout, and runs `docs_pages`; it runs for a pull request that changes the docs, a README, `lychee.toml` or either Shop. The nightly full matrix checks the web's links as well, the site's pages among them, leaving out loopback, Halogen's published API documentation and npm's website, which refuses automated clients. Anchors are the docs test's, since lychee can't read the site's `[#id]` syntax.

## Site and agent contract

The site reads the latest release tag as `0.x` and the development branch as `main`. Readers choose an edition at `/docs`, and an index takes its section's URL, such as `/rust/docs/0.x/forms`. External links use edition URLs, since the site redirects no unversioned section path.

The switcher keeps the version, section, page and anchor, and when the other edition lacks the page it offers the section and the pages it has. Search covers the chosen edition and Shared. Sources stay plain Markdown without JSX, with directives for callouts, cards and includes. The light or dark poster holds the preview's resting height until the frame settles, and served Markdown carries both appearances in a `<picture>`.

| URL | Contents |
|---|---|
| `/llms.txt` | Edition and version choices, the Filament map and pointers to API documentation |
| `/llms.mdx/<edition>/docs/<version>/llms.txt` | One edition and version with Shared, descriptions and Markdown URLs |
| `/llms.mdx/<edition>/docs/<version>/llms-full.txt` | Those pages together with preview image links |
| `/llms.mdx<page URL>.md` | One processed page with title, description, canonical URL and absolute Markdown links |

Editions and versions stay apart, and the site leaves out `roadmap`. Exact spellings, searchable errors and complete imports serve readers and agents alike. The guide teaches combinations, policy behaviour and remedies, while full signatures, generics, bounds, feature gates, panics and errors belong to the API documentation, which the guide's summaries link.
