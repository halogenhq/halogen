---
name: writing-halogen-docs
description: Write and review whole Halogen pages in docs/rust, docs/go and docs/shared. Use for navigation, front matter, matching headings across editions, Shop sample regions, live previews, compiler diagnostics, upgrade guides and the checks that keep the pages, outline and both Shops in sync.
---

# Write Halogen documentation

Start with [the outline](outline.md) to find the page and its neighbours. Use [Shop](shop.md) for the names, records and files the reader works with. Read the entire page, its counterpart, the declarations and the tests that establish the behaviour. Check defaults, limits, errors and policy denials against the source.

On every pass, write the whole page from a blank file. Fold in review findings, changes to the code and merge resolutions before you write. Read the result as one account of how the feature works. Leave history to git, the changelog and upgrade guides. Apply the same rule to this skill, its references and the other files covered by `AGENTS.md`.

Use the framework guides for the version the app resolves. In `rust/`, run `node ../.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`. In `go/`, run `go list -m -f '{{.Dir}}' go.laravel.com` and read `docs/` there. Follow `AGENTS.md` for other primary sources. Use `testing-halogen` for the test suites and `halogen-frontend` for the preview frame.

## The three sets

| Source | What belongs there | Site path |
|---|---|---|
| `docs/rust/<section>/<page>.md` | Declarations, tasks, tests and deployment in Laravel for Rust | `/rust/docs/<version>/<section>/<page>` |
| `docs/go/<section>/<page>.md` | The same subjects in Laravel for Go, as each page can be verified | `/go/docs/<version>/<section>/<page>` |
| `docs/shared/<page>.md` | Contract, browser, client protocols and project policies common to both editions | `/docs/<version>/shared/<page>` |

Put a subject in Shared only if both editions would write every sentence the same way. Split a custom component at its boundary. Each edition declares its typed props and registers it. Shared draws it. Link the two halves.

Write the Rust edition against the full design in the present tense. For work awaiting implementation, read the owning spec in `roadmap/phases/` and the decisions in `roadmap/decisions.md`. Resolve uncertain signatures and behaviour before writing. Keep availability out of the prose. Record unfinished work in `roadmap` and freeze only the samples that need it.

D60 puts AI access, OAuth and enterprise access (P54), the MCP server (P55), the assistant (P56), dev-time MCP (P57) and the HTTP API (P59) in v1 for both editions. Rust covers each with its phase. P70 brings Go the development tools in G11, access and the two server interfaces in G12, and the assistant in G13. When Go support lands later, keep feature-specific headings on that feature's pages. Link them in prose from pages both editions need, such as policies, profile and testing. Each edition can add its own detail under a common heading.

## Files and navigation

Every folder has a titled `meta.json`. List each immediate page slug and child folder once in `pages`. Use `index` for the landing page and `---Guides---` or similar separators for groups. Omit extensions, links, extracts and rest items. The Rust root sets the bands and section order. Section files set page order and groups. Shared has its own list and appears in both sidebars.

Keep [outline.md](outline.md) in that order. Use `## Band`, then `` ### Title · `folder` `` with the folder's exact title, a paragraph on its scope and one `Page | Go | Purpose` table. List each page once. The first cell is the slug in backticks. The second holds the edition mark. The page's front matter supplies its title and type.

A move, split or addition covers the whole set of affected pages, links, sidebars, outline, Go coverage and samples in the same change. Check the demo's coverage map too.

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

The site supplies the H1 from `title`. Use the API name without backticks for a component. Quote YAML titles that begin with `#` or `@` or contain a colon followed by a space. Write `description` as a standalone sentence of at most 25 words for search and agents. Choose `tutorial`, `how-to`, `explanation` or `reference` for `type`.

Order three to five `related` pages by usefulness. List required explanations in `prerequisites`, rarely more than two. Paths omit `.md`. A section names its index. The test resolves `shared/glossary` in Shared and `forms/validation` against Rust's complete list, even on a Go page. Give the Filament 6 equivalent in `filament` where one exists.

The only other key is `roadmap`, a list such as `roadmap: [P59]`. Use known phases from the Phases table in `roadmap/README.md`. At least one must be unfinished. As a phase lands, check the implementation, move its samples into compiled files, rewrite the page and remove that phase. Omit the key when the list is empty, on Go pages and on historic upgrade guides.

## Headings and links

Name H2 and H3 sections in words, such as “Maximum length”. Put `TextInput::max_length` and `MaxLength` in the editions' option tables. Use tasks for how-tos, noun phrases for explanations and visible outcomes for tutorials. Keep H2 and H3 anchors in the same order across editions. H4s can differ.

Automatic anchors lowercase the text, keep letters, numbers, underscores and hyphens, drop other punctuation and turn spaces into hyphens. Repeats take `-1`, `-2` and so on. Preserve a deep link across a wording change with `## Export some columns [#export-only-some-columns]`. A Go heading can keep a Rust anchor this way too.

Link the first mention of a concept or API by name. Use relative Markdown links inside `docs/`, such as `../forms/validation.md#text-rules`, `#maximum-length` or `../../shared/glossary.md`. An edition links to its own written pages and Shared. From Shared use the Rust path, such as `../rust/extending/custom-components.md`. The site selects the reader's edition. Reserve absolute site URLs for links from outside the docs.

Link repository files as `https://github.com/halogenhq/halogen/blob/main/<file>#<anchor>`. Use docs.rs and pkg.go.dev for API items and the framework's HTML pages at `https://laravel.com/<edition>/docs/0.x/<page>` for readers. Verify the destination and its fragment. Use Filament 6 links in comparisons.

End with **See also** and three to five links labelled by type. Choose the reader's next task, the underlying explanation, the relevant lookup and the test guide. Skip links already on the opening screen. A tutorial chapter ends with **Next**.

## Include samples from Shop

D69 gives a sample one ID across its source, page, preview and Go counterpart. Use the page's path within the edition without `.md`, followed by a slash and a descriptive kebab-case name, such as `forms/text-input/customer-email`. Use lowercase ASCII letters and digits separated by single hyphens.

Keep every existing `<page>/<n>` ID. The number records the sample's original position among **all** fences on the page, including commands and output. Never renumber it when content moves within a page. If a sample changes pages, coordinate its page prefix, both Shops, includes and scene references.

Put `//#region <id>` and `//#endregion <id>` on separate lines around exactly what the reader writes. Keep a list element's trailing comma inside its region. A region may show a whole file, a function or a chain. Leave setup used only by the example outside it, but give a test region every name its test uses, as the [test samples](#rust-sample-homes) do.

Give each Fumadocs directive one line in a paragraph of its own, with blank lines around it.

```md
::include[../../../rust/examples/shop/src/docs/forms/text_input.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="Ethan Carter’s form shows his name, email, phone and country."'}

::include[../../../rust/examples/shop/src/docs/forms/text_input.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}
```

The last `#` separates the page-relative file path from the region ID. The site strips the markers, dedents the region and takes its language from the extension unless `lang` overrides it. Rust reserves that override for rejected samples. Use only `lang` and `meta`, each at most once. Inside single-quoted `meta`, `title` names the file in the reader's app and `preview` supplies alt text. Quote those values once with double quotes. Use `’` for an apostrophe and avoid embedded double quotes.

No page contains a `rust` or `go` fence. Give other fences a language. Keep commands, configuration, frontend code and output in the page where appropriate. Check them with their own tools. Show only output you observed.

### Rust sample homes

Paths below start at `rust/examples/shop/`. Use snake_case for Rust module names, including `users_and_access` and `text_input`. Keep slugs in IDs and frozen paths.

| Sample | File | How it runs |
|---|---|---|
| Shop's own code or a definition another page imports | Its real model, migration, resource, widget, module, `src/testing.rs` or a test target of its own, such as `tests/panel_boots.rs` or `tests/mark_as_shipped.rs` | The app or its test owns the declaration. See [Shop's modules](shop.md#modules-that-pages-share). |
| A plugin crate's test on `halogen::testing::plugin_app` | `tests/plugin_crate.rs` | The target names nothing of `app`, whose authentication pages the plugin's application would refuse. |
| A variant of the reader's app | `src/docs/<section>/<page>.rs` | Declare the section in `src/docs.rs` and the page in `src/docs/<section>.rs`. Each variant is a `pub mod <descriptive_name>` in the library. |
| A test or a variant with an item Laravel for Rust discovers | `tests/docs/<section>/<page>.rs` | Wire the section and page into `tests/docs/main.rs` through `tests/docs/<section>.rs`. The `docs` integration target compiles these declarations and runs the tests. |
| A compiler rejection | `tests/compile_fail/<section>/<page>/<name>.rs` and its sibling `.stderr` | `tests/compile_fail.rs` runs trybuild, which builds each file as a binary, so the rejected code sits outside `#[test]`. |
| An API awaiting its phase | `samples/roadmap/<section>/<page>.rs` | Frozen under the page's `roadmap`. |
| A historic upgrade | `samples/upgrade/<guide>.rs` | Frozen as the releases wrote it. |

Keep the reader's private items private. The single `#[allow(dead_code)]` on `docs` in `src/lib.rs` covers unused examples. A plugin crate's sample that loads its `database/migrations` loads Shop's, which `src/app.rs` loads too, so its module takes `#[allow(clippy::duplicate_mod)]`. Expose a helper outside the region if a preview needs to call a private builder. Use `crate::` inside the library and `app::` in integration tests. A declaration in `tests/docs` that the reader writes in their app keeps `crate::models`, `crate::admin`, `crate::events` and `crate::stores`, which `tests/docs/main.rs` imports at its root. Shop's `rustfmt.toml` sets 90 columns. Run rustfmt and clippy over the compiled samples and inspect the markers after formatting.

Keep discovered variants in the test target so they stay out of the running app. These include `#[listener]`, `#[singleton]`, `#[bind]`, `#[command]`, `#[job]`, `#[schedule::tasks]`, `#[seeder]`, `#[config::section]`, `#[laravel::auth::page]`, events, notifications, workflows and features. Definitions that belong to Shop itself stay in their actual modules.

Use `#[laravel::test]` for application tests. Shop's `src/testing.rs` calls `refresh_database()` and `seed_once(crate::seeders::database)`. Exercise the actual resource. Start an Edit submission with all its required values, as `edit_of` does in `tests/docs/forms/key_value.rs`. When the page's own declaration differs from Shop's, the test names a function that serves a panel registering it, `#[laravel::test(app = with_status_column)]`, which returns `app::testing::create_with(panel)`, the seeded shop serving that panel. The region opens on the module's imports and holds that function, with a doc comment telling the reader that a test of their app's own panel leaves out `app = ..`, so the reader sees every name the test uses. The seed fills every list, so a test that counts rows searches for the records it creates. A pure assertion can use `#[test]`.

Shop's library builds no tests, so a region with a test is a file of `tests/`. A sample that embeds files, such as a renderer crate's bundle, embeds a fixture under `tests/fixtures/`, as `tests/docs/extending/renderer_integration.rs` embeds `tests/fixtures/svelte/dist`.

### Compiler errors and upgrades

```md
::include[../../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}
```

The site labels the sample “Doesn't compile”. Put the compiler's error in a `text` block immediately after the include. The docs test compares lines beginning with `error` to the case's `.stderr`. Generate expected diagnostics with `TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail` on the CI toolchain, inspect the diff for the intended failure and rerun without the override. A nonempty `HALOGEN_SKIP_COMPILE_FAIL` skips trybuild.

Order guides by minor version, newest first after the index. For `upgrade/0-3`, the before code is in `tests/compile_fail/upgrade/v0_3/`. The after code compiles in `src/docs/upgrade/v0_3.rs`, the import test in `tests/docs/upgrade/v0_3.rs` and the origin migration in `database/migrations/`. When the next guide takes its place, freeze the outgoing guide's samples together. The historic `upgrade/0-2` includes only `samples/upgrade/0-2.rs` and names its releases in the opening. Nothing under `samples/` compiles. Both guides are Rust only. Write a Go guide for a release with a Go migration.

## Show a visible result

Put `preview` on a Rust include only when the option shows at rest. A required mark, counter, affix or badge qualifies. Saving, authorization, trimming, a hovered tooltip and a timeout need other evidence. Use paired light and dark screenshots for interaction states. The site draws each scene by region ID under its code.

Write one sentence of alt text ending in a period. Describe the visible labels and values, including only colours, icons and states you checked. A toast stays visible for inspection at the default bottom end. Verify empty fields before describing placeholders. Check narrow layouts before promising sidebars, vertical tabs or other options that depend on width.

### Match the include to its builder

In `tests/docs_previews.rs`, add one entry to `scenes()` for each previewed region. Call the builder the region shows. For `forms/text-input/1` the call is `form_scene(forms::text_input::usage::form(Form::new()))`. Only library samples under `src/` in these sections qualify.

| Section | Builder | What the reader sees |
|---|---|---|
| `forms`, `layouts` | `form_scene` | Edit with the first record's formatted states, or empty Create for an input with no records |
| `tables` | `list_scene` | The resource's list, empty when the table specifies an empty heading, description or icon |
| `infolists` | `infolist_scene` | View with the first record |
| `actions` | `action_scene` | The first action open, using the last record for a record action and no record for a resource action |
| `widgets` | `widget_scene` | Stats overview, single stat, array of stats or chart, including a `laravel::Result` around supported content |
| `notifications` | `notification_scene` | A toast built without sending it |
| `resources` | `resource_page_scene` | An explicit Index, Create, Edit or View with header actions. Edit takes the last record, View the first. |

For a free table or infolist builder, use `preview!` with the model, Shop policy and builder. Its resource resolves relationship names. Prepare widget content without a database query.

### Records and list state

`Sample` supplies JSON records, selected labels and loaded options. Extend the data a sample needs. Key relationship labels by field path, including `items.product_id` and `page.product.product_id`. Provide each selected label and the options a tree or relationship select loads. `entry_states` wraps repeatable items as `{ "values": …, "urls": {} }`. Check nested values yourself. The record check walks layouts until it reaches named components and checks the first row of a populated list.

`list_state` applies default filters, grouping and sort levels, breaks ties by ID and supplies query props, date groups and tab counts. Keep `keeps` and `in_tab` consistent with the server predicates. Use `chosen_query` for a specific user sort or grouping. Read the JSON before describing order, badges or an empty list.

Serialized records can't run record-dependent closures. An Edit form won't illustrate a Create default. Include fields that an expression reads. The frame has no live server. `packages/react/preview/client.ts` answers local select searches and the record modal's `actionModal` reload. It looks up the action and returns `footerActions` keyed by its `extraFooterActions` names. The renderer test checks the labelled buttons in the dialog, including **Restock and activate** beside **Add to stock** in `actions/modals/6`.

### Check the scene

Run `cargo test -p halogen-shop --test docs_previews` in `rust/`. The mapped IDs must equal the IDs included with `preview`. The test writes missing or changed `previews/<region>.json` files, removes obsolete files and fails on drift or missing record keys. Review the changes, rerun and keep the scenes with their pages.

Run `npm test --workspace @halogenhq/react -- previews` at the repository root. `packages/react/src/previews.test.tsx` draws each scene through `scenePage` and `SceneView`, waits for text and checks for unknown components and console errors. Check appearance separately in both themes at the poster widths of 286, 433 and 661 px. Allow for frame and card padding. Wait for code, fonts and animations to settle and use the frame's reported height.

## Write a Go page

Start from the Rust slug, title, type and ordered H2 and H3 anchors. Write Go's description, prose, tables and samples. A `†` in the outline means the procedure differs. Follow the framework's own steps for installation, package registration, testing or deployment. Describe each edition's mechanism in `reference/optional-features`. Where Go checks a declaration at boot, quote the error from `laravel.New`, including the problems `Register` joins with `errors.Join`.

Wait until every section holds in Go, including the setters, Shop models and `halogentest` helpers. List every unwritten counterpart once in `docs/go/known-missing.json` with its `page` and an unfinished `phase`. Give a `reason` naming the missing capability and task where useful. A `Rust only` page has neither a counterpart nor an entry. When publishing a Go page, remove its entry. Copy Rust's sidebar order and groups, keeping only written pages and sections and dropping empty separators. Title the root `Go` and keep Rust's section titles.

In `go/examples/shop/` mark the real file or put a variant in `docs/<section>/<page>/<dir>/`. Use the reader's package name and a package comment identifying the page. Separate variants into directories. Keep setup in a neighbouring `shop.go` outside the region. Include imports the reader needs. Run test samples in `_test.go` files with `tests.New(t)` for the seeded app.

Every Go region takes an ID included by the corresponding Rust page. Use a subset where appropriate. Go includes reuse the Rust scene by ID without a separate `preview`. Register each previewed Go sample in `tests/scenes`. The test compares the Go builder's JSON to the relevant part of the Rust scene.

| Sample | Compared value |
|---|---|
| Form or layout, table, infolist | `form`, `resource.table`, `infolist` respectively |
| Record action or modal input | `actions` or `form.components` |
| Resource page | `resource` and `headerActions` |
| Widget or notification | `data.preview` or `toasts` |

## Write a shared page

Use plain Markdown with no includes or live previews. Show JSON, TypeScript, TSX, JavaScript, CSS, server-independent shell commands, protocol exchanges or `text` output. Keep backend types and toolchains on edition pages.

For wire behaviour, check `contract/v1`, the contract README, both backends' types and `packages/core/src/contract.gen.ts`. Cover absence versus `null`, names, bounds and extension points. Check JavaScript against public package entries. Use generated component props from the contract or the component's `.schema.json`. Show actual requests and responses for protocols. Rewrite affected pages with the contract change.

## Page templates

### Landing page

Open `index.md` with the result and the first choice the reader faces. Give a small example if it clarifies that choice. Group links as the sidebar does, then link prerequisites and tests. Use `explanation` except for the tutorial opening (`tutorial`) and upgrade index (`how-to`).

### Tutorial chapter

Show the result in Shop with a screenshot. Under **Before you start**, link the preceding chapter. Give three to six steps named for outcomes. Each has a short instruction, a titled file or complete function and evidence from a screenshot, observed output or passing test. Finish with three to five outcomes under **What you built**, then **Next**.

Start with a fresh application and test only what the chapters build. Compare the result with the finished store in `getting-started/example-apps`. Use the store's own products, customers and orders throughout the docs. Reserve The Forge's magazine for the demo.

### How-to

State the outcome and prerequisites. Give the smallest complete solution with imports and a file title. Place later chains in context, such as the resource's `table`. Cover real variations, what gets checked when, exact rejections and remedies. Add symptom-based **Troubleshooting** if useful, then **See also**.

### Explanation

Explain why the subject matters. Develop three to six ideas. Under **Why it works this way**, describe the alternatives, Filament's approach and the reason for Halogen's choice. Use at most one diagram, with its source in the repository and equivalent steps or a table. Link the tasks and lookups that apply the idea.

### Component reference

Define the component in one sentence. Under **Usage**, show the smallest titled example in context and preview its visible effect. State **Binds to** and **Compiles only on** with bounds and a collapsed diagnostic, or **Checked at boot** with Go's error. Under **Options**, index every component-specific option.

| Option | Method | Takes | Does |
|---|---|---|---|
| Maximum length | `max_length` | `usize` | Rejects longer input and shows a counter. |

Link each option name to its H3 under a subject H2. Give the visible result, minimum chain, preview where applicable, constraints, rejections and API item link. Put an opt-out beside its option. Give callback types and typed arguments. Give a variant constructor a section or page. Link the family's basics page for common options. End with **Testing**, a sample and its guide, optional **Troubleshooting** and **See also**.

### Lookup and upgrade references

Open a lookup with one sentence and a table. Expand longer entries into a synopsis, flags and observed output. Give each diagnostic a searchable heading, verbatim message, one-sentence cause and code fix.

Estimate upgrade time for Shop and name what increases it. Link changes under **High impact**, **Medium impact** and **Low impact**. For each, give **Likelihood of impact**, **You're affected if**, **How you'll notice** with the exact diagnostic, and **What to do** with before and after samples.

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

Keep notes to two per page. Spend at most one on a Filament habit that could mislead. Reserve warnings for data loss, access mistakes or silent failures.

## Code and voice

Write to the developer in the second person. Use active verbs, present tense and contractions. Distinguish what you write from what the panel user sees. Name the actor, units, limits and denial. Keep one idea per sentence and one subject per paragraph. Read the first screen aloud.

Use typed columns, action types and explicit callback arguments. Propagate Rust errors with `?` and reserve `unwrap` and `expect` for tests. Await only async calls. In Go pass probe field pointers, return errors and put `ctx context.Context` first in callbacks that do I/O. Format Go with `gofmt`. Explain only non-obvious reasons in comments. Use Shiki emphasis sparingly. Keep tabs for alternatives and label each block for Markdown readers. Omit shell prompts and titles on commands. Separate output.

### Words and habits to avoid

Cut judgements about effort, sales claims, throat-clearing and repeated summaries. Replace praise with a result at a stated size. Give commands directly. Leave out release narration, rhetorical questions, stock comparisons, em dashes, jokes and exclamation marks. Use descriptive link text. State limits and where Filament leads.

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

Follow the [vocabulary and setter grammar](../halogen-components/references/vocabulary.md) and Filament 6's current names. Qualify the first mention of `TextInput::max_length`, then use `max_length`. Match each edition's spelling. Operation, expression, callback, ability and container size take `_on`, `_when`, `_with`, `_for` and `_from` in Rust and `On`, `When`, `Func`, `For` and `From` in Go. Preserve Laravel validation names.

Distinguish a record from its model, a layout component from the wire schema, a schema page from a custom page, and a renderer from a theme. Use “boot check”, “policy”, “ability”, “asset module” and “custom element” consistently. Name Laravel for Rust or Laravel for Go. Bold visible labels such as **Save**. Code-format keys (`Cmd+K`, `Ctrl+K`), commands, paths, types and values.

| Page | Words | When to split |
|---|---|---|
| Landing | 300–600 plus links | Keep the opening short |
| Tutorial chapter | 1,200–2,500 | Over six steps |
| How-to | 400–1,500 | Two independently searched tasks |
| Explanation | 800–2,000 | Two independent ideas |
| Component reference | 800–3,000 | Over 4,000, separate a variant |
| Lookup | As needed | Over 5,000, split by subject |
| Upgrade | As needed | One per release |

Aim for fewer than 20 words per sentence on average, at most five sentences per paragraph and a heading every 400 words. Keep a short answer short.

## Check the pages

Run Cargo in `rust/`. Start with `cargo test -p halogen-shop --test docs_pages`. This target uses pulldown-cmark and serde-saphyr without a database. It checks the following together.

- Each folder lists its pages and subfolders. The outline matches Rust's bands, section order, folder titles and page sets, including Shared's pages. Keep table rows unique and in sidebar order.
- Each page has a body and valid front matter with only the keys above. Related pages and prerequisites resolve. Go matches Rust's slugs, titles, types, filtered sidebars and ordered H2 and H3 anchors. The missing list and Rust-only marks account for every gap.
- All sets reject inline Rust and Go fences. Shared rejects includes. A Rust include names a region under its page in the specified Shop file. Every Rust region is included by its page, and no region under `src/` holds a test. Go includes resolve in Go Shop and every Go region has a Rust sample ID.
- Frozen samples match their page kind and phase rules. Rejected cases have diagnostics and quoted errors match. Each preview has nonempty alt text, an eligible source and a scene. The rejected words apply across all sets.
- Relative links and Markdown anchors resolve in the docs and the repository, crate, demo and Shop READMEs. Crate-relative links stay inside their crate. Repository `blob/main` links resolve in the checkout, including Markdown fragments. The Forge's coverage map links placed features to their pages.

Run the relevant targets as well.

| Command | Coverage |
|---|---|
| `cargo test -p halogen-shop --test docs` | Test samples and discovered declarations |
| `cargo test -p halogen-shop --test compile_fail` | Rejected programs and diagnostics |
| `cargo test -p halogen-shop --test docs_previews` | Named scenes, followed by the renderer check above |
| `cargo test -p halogen-shop --doc` | The repository and `rust/halogen` README fences included by `src/lib.rs` |

For the full Shop checks see [verification](shop.md#verification). In `go/examples/shop/` run `go vet ./...` and `go test ./...`, including scene comparisons.

The `docs` job in `.github/workflows/tests.yml` runs lychee with `lychee.toml` over the docs and READMEs. It remaps this repository's `blob/main` and `tree/main` URLs to the checkout. Regular runs are offline. The daily run checks the web too, excluding loopback and Halogen's published API documentation. The docs test owns anchors because lychee can't read the site's `[#id]` syntax.

## Site and agent contract

The site reads the latest release tag as `0.x` and the development branch as `main`. Readers choose an edition at `/docs`. An index uses the section URL, such as `/rust/docs/0.x/forms`. Use edition URLs in external links. The site offers no redirects from unversioned section paths.

The switcher keeps version, section, page and anchor. If the other edition lacks the page, it offers the section and the available page. Search covers the chosen edition and Shared. Keep sources plain Markdown without JSX. Use directives for callouts, cards and includes. The light or dark poster reserves the preview's resting height until the frame settles. Served Markdown carries both appearances in a `<picture>`.

| URL | Contents |
|---|---|
| `/llms.txt` | Edition and version choices, the Filament map and pointers to API documentation |
| `/llms.mdx/<edition>/docs/<version>/llms.txt` | One edition and version with Shared, descriptions and Markdown URLs |
| `/llms.mdx/<edition>/docs/<version>/llms-full.txt` | Those pages together with preview image links |
| `/llms.mdx<page URL>.md` | One processed page with title, description, canonical URL and absolute Markdown links |

Keep editions and versions separate. The site omits `roadmap`. Exact spellings, searchable errors and complete imports help both readers and agents. Teach combinations, policy behaviour and remedies in the guide. Leave full signatures, generics, bounds, feature gates, panics and errors to the API docs and link back from their summaries.
