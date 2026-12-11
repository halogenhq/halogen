---
name: writing-halogen-docs
description: Write complete Halogen documentation pages and writing references. Covers the two editions (Rust and Go) and the shared section, the approved outline, front matter and navigation, language-neutral headings, page templates per type, landing pages and See also links, Shop samples and per-sample live previews, Go pages and their regions of Go Shop, shared pages, voice, links, doctests, the docs test's checks, reviews and roadmap removal. Use for docs/, rust/examples/shop/src/docs, the docs harness and this skill's references.
---

# Writing Halogen's documentation

Halogen's documentation is three sets, as Laravel's own docs are two editions (D63):

| Set | Source | Site URL |
|---|---|---|
| The Rust edition | `docs/rust/<section>/<page>.md` | `/rust/docs/<version>/<section>/<page>` |
| The Go edition | `docs/go/<section>/<page>.md` | `/go/docs/<version>/<section>/<page>` |
| The shared section | `docs/shared/<page>.md` | `/docs/<version>/shared/<page>` |

The version is `0.x` for the latest release and `main` for the development line. The two editions have the same sections, slugs, titles, headings and sidebar order; the Rust edition holds every page of the outline, and the Go edition only the pages whose Go counterpart is written and verified, with every other page that has a Go edition in `docs/go/known-missing.json`. The shared pages hold what both editions share, written once, with no Rust or Go, and both editions' sidebars list them. The Fumadocs site at halogenhq.dev renders the three sets for people and serves the same source as Markdown and `llms.txt` for agents, so one account works for both readers.

Read [outline.md](outline.md) for the approved pages, their titles, types, groups, Go marks, sources and scope, and where each old page's content sits. Read [shop.md](shop.md) for Shop's panel, models, policies, actions, widgets, logins and extension rules, and for Go Shop beside it. This file governs how to research, write, illustrate and check the pages. Use `halogen-frontend` for the preview frame and `testing-halogen` for its verification.

The Rust samples compile in Shop, `rust/examples/shop`, a member of the Cargo workspace in `rust/`, where every `cargo` command on this page runs; `npm` commands run at the repository's root. The Go samples are regions of Go Shop's files, `go/examples/shop`, a nested Go module that `go build`, `go vet` and `go test` check in CI.

## Write from a blank file on every pass

Read the entire page and the sources that establish its behaviour. Gather review findings and code changes before choosing the page's template and writing it top to bottom from a blank file. Preserve useful meaning in a coherent description of the current state.

Repeat that process for a first draft, a review, a code sync, a merge resolution or the removal of roadmap markings. Don't insert corrections beside old statements, append paragraphs or rows, or resolve a conflict by keeping fragments from both sides. Reviewers report findings; the writer verifies them and folds them into a complete rewrite. Read the result for duplicated facts, misplaced sections and inconsistent lists.

`AGENTS.md` applies this rule to skills and their references, READMEs, `SECURITY.md` and the bundled skill too. History belongs in git, `CHANGELOG.md` and the upgrade guides. Write as if the page were written for the first time: no dated notes, “Update:” paragraphs, or change descriptions using “now”, “new”, “no longer” or “previously”.

## Establish behaviour and scope

Describe the whole roadmap in the present tense as available. Implemented facts come from public builders, handlers and tests. For unbuilt APIs, read the owning phase under `roadmap/phases/` and its decisions in `roadmap/decisions.md`; resolve uncertain names, signatures, defaults, messages and limits before writing. Don't invent an API or put availability labels in the body. Hidden `roadmap` front matter identifies the samples that the harness can't compile yet. The Go edition is the exception: a Go page documents only what Go's module does when it's written, as [Write a Go page](#write-a-go-page) says.

Follow `AGENTS.md` for external primary sources. The outline's From column names the pages at commit `1ae687901` that feed each page; read them with `git show 1ae687901:docs/<page>.md` as material, never as text to keep. Find the resolved Laravel for Rust documentation with `node ../.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`, run in `rust/` because it reads `cargo metadata`; Laravel for Go's is the `docs/` directory of the module that `go list -m -f '{{.Dir}}' go.laravel.com` prints, run in `go/`.

Use Shop: products, categories, orders, order items, customers and users with `Role::Admin` or `Role::Staff`, together with the models its guides need. Keep The Forge's magazine domain out of these samples. Don't introduce `Foo`, `MyModel` or fictitious users. Extend missing store data under [shop.md](shop.md). The tutorial starts from a fresh Laravel application and finishes a defined store workflow; Shop and The Forge (`getting-started/example-apps`) compares its result with the finished Shop, and the testing chapter tests what the chapters built, never features copied in from the finished app.

Choose pages from the outline. Adding, moving, renaming or retitling a page changes the outline, the page, its folder's `meta.json` and its Shop attachment in the same change, with each affected writing reference rewritten whole.

### Features of the phases after 1.0

AI access, OAuth and enterprise access (P54), the MCP server (P55), the assistant (P56), dev-time MCP for coding agents (P57) and the HTTP API (P59) come after 1.0 (D53), and the Go edition gains each with its phase. Their content lives on their own pages, the pages that the outline lists under APIs and AI, the MCP, HTTP API and assistant test guides, Build with coding agents and One panel, three interfaces. A page that every edition needs holds no H2 or H3 about them: a policy page, an account page, an action guide, the events, routes and commands references and the testing reference keep their headings to what every edition has, and link the integration's page in their prose where a reader needs it. The Go page then has its Rust page's headings before those phases land, and a table row or a sentence that only Rust can write stays a row or a sentence of the Rust page, which its Go page writes for Go.

## The three sets

**An edition page** documents a task, a concept or an API in one language. Everything a reader of that language does or writes is on it: the declarations, the commands, the tests, the deployment. The Rust page and its Go page cover the same subject with the same headings in the same order, so a reader who switches editions keeps their place.

**A shared page** documents what is the same in both editions: the wire contract (`contract/v1` and its README), the renderer's and the browser's contracts, the frontend guides, the client protocols and the project's policies. Its samples are JSON, TypeScript, TSX, JavaScript, CSS, shell commands that name no server toolchain (`npm`, `curl`, an MCP client's), protocol exchanges and `text` output, never Rust or Go. It describes what the contract and the browser do, never a language's types. A subject with a server half and a browser half is two pages: the server's declaration, typed props, registration and packaging on the edition page, and the component, element or theme in Shared; each links the other.

**Choosing the set.** A page goes to Shared only when neither edition would write a word of it differently. Anything with a server declaration, a test, a command of the server's toolchain or a deployment step is an edition page.

## Files, navigation and metadata

Pages use `docs/rust/<section>/<slug>.md`, `docs/go/<section>/<slug>.md` and `docs/shared/<slug>.md`. Every section opens with `index.md`. The Rust edition's sections, in sidebar order, are getting-started, tutorial, concepts, panels, resources, pages, forms, layouts, tables, infolists, actions, widgets, notifications, users-and-access, tenancy, realtime, integrations, extending, plugins, testing, deployment, reference and upgrade.

Each folder has a titled Fumadocs `meta.json` that lists its written pages in the outline's order and groups, with no rest items (`...`), extracts or links. An edition's own `meta.json` lists its sections under the outline's bands; the Go edition's lists only the sections it has pages in. The site appends the shared section to both editions' sidebars.

```json
{"title": "Forms", "pages": ["index", "---Guides---", "validation", "---Reference---", "field-basics", "---Fields---", "text-input"]}
```

Every page of the outline is written in the Rust edition and listed. A page added to the outline lands in the same change as its file, its `meta.json` entry and its Shop attachment, so the outline never names a page that doesn't exist. No page is an empty stub.

Every page has front matter:

```yaml
---
title: TextInput
description: A field for one line of text, a number, an email, a URL or a password.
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

`title` is the outline's title and supplies the site heading, so begin the body without an H1. Reference titles use API names without backticks. Quote titles beginning with `#` or `@`, or containing `: `. `description` is a standalone sentence of at most 25 words, used by search, `llms.txt` and agents. `type` is the outline's: `tutorial`, `how-to`, `explanation` or `reference`.

List three to five `related` pages, most useful first, and the explanation pages a reader needs as `prerequisites`, rarely more than two. An entry is a page's path in its edition without `.md` (`forms/validation`), a section for its landing page (`forms`), or `shared/<page>` for a shared page. The docs test looks an edition entry up in the Rust edition, which holds every page, and the site resolves it in the reader's edition, so a Go page may name a page whose Go page isn't written yet. A shared page names an edition page the same way. Supply the Filament 6 equivalent as `filament` where one exists. An unbuilt sample also needs a one-line list such as `roadmap: [P55, P59]`, naming its unfinished phases; a Go page never has one, since it documents only what Go does.

These are the only accepted keys. Write scalars on one line and `related` and `prerequisites` as block lists; the harness reads them line by line. A preview is an attribute of a sample's fence.

## Headings

H2 and H3 headings name their subject in words, never in an API's spelling: “Maximum length”, “Search limits”, “Creating related records”, not `max_length`. A Rust page and its Go page have the same H2 and H3 anchors in the same order, so the switcher lands on the same section; the docs test compares them. The exact method of each edition lives in the page's option table and prose: the Rust page writes `TextInput::max_length`, the Go page `MaxLength`. A heading that only one edition could write, such as a feature of a phase after 1.0, sits on that feature's own page, as [Features of the phases after 1.0](#features-of-the-phases-after-10) says.

Use task headings that stand alone as links on a how-to (“Export the selected records”), noun phrases on an explanation (“Why policies run on every read”) and outcome headings on a tutorial chapter (“The list shows the pending orders first”). Preserve an established anchor when renaming a heading with an explicit ID: `## Export some columns [#export-only-some-columns]`. The same ID keeps a Go heading on its Rust page's anchor where Go's words differ, as the Go edition's `## Run the Go checks [#run-the-rust-checks]` does. H4 headings are free to differ between editions and aren't anchors the switcher keeps.

## Rust samples

Attach each Rust page through `pages!` in its section's module under `rust/examples/shop/src/docs/`, named with underscores (`users_and_access.rs`). The path is relative to the repository's root:

```rust
TextInput = "docs/rust/forms/text-input.md",
```

Every sample is a separate crate and supplies its own imports and declarations.

| Purpose | Fence | Setup |
|---|---|---|
| Application code | `rust,standalone_crate` | Hidden `# use app::*;` resolves `crate::models`; add hidden `# fn main() {}` for item-only samples. |
| Tests | `rust,no_run,test_harness` | Import `app::` as an application test would. |
| Deliberate compiler rejection | `rust,compile_fail,standalone_crate` | Obtain any quoted diagnostic from a real compilation. |
| Unbuilt API | `rust,ignore` | Match its phase spec and name that phase in `roadmap`. |
| A historic upgrade guide's sample | `rust,ignore` | Every Rust sample of a guide older than the newest, with no `roadmap`. |

Place file titles and preview alt text in braces after the language and Rust attributes:

````md
```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An Order number input with a # prefix, holding 10263."}
````

Only `title` and `preview` are accepted, each once. Neither value may contain a double quote (`"`) or a backslash, including escaped quotes. A bare `title="…"` or an embedded quote can make rustdoc silently drop the sample. Name a language on every fence, including `text` for output; rustdoc treats an unlabelled fence as Rust.

Hidden `# ` lines supply harness setup. A lone `#` becomes an empty line and escaped `##` becomes `#`. The site and served Markdown omit harness lines, but imports and implementation a reader must write stay visible. Verify shell, TOML, TSX, JSON and output with their own tools; publish only output you observed.

## Show the sample's visible result

Mark a Rust sample with `preview="<alt>"` when its option can be seen in the preview at rest. The site draws that sample's schema through the real React renderer in Halogen's default light or dark theme, immediately beneath its code. Light and dark PNG posters of the same scene stand in until the frame is at rest and serve Markdown, `llms.txt` and readers without JavaScript. Don't add a separate image or embed for a live preview.

Visible options include affixes, placeholders on empty fields, helper text, hints, disabled and read-only states, inline labels, badges, colours, icons, money, date and number formatting, limits, wrapping, search boxes, multiple values, sizes, descriptions and layouts. Saving, trimming, authorization, server hooks and validation rules have no visible result at rest; a required mark or character counter does. Keyboard hints and interaction-only states don't warrant a live preview.

### Section and sample shapes

`rust/examples/shop/build.rs` reads the Rust edition and counts every fenced code block of a page from 1. A preview on block 3 of `docs/rust/forms/text-input.md` produces `rust/examples/shop/previews/forms/text-input/3.json`, named `forms/text-input/3`. It restores hidden lines, parses the sample with `syn` and generates modules in Cargo's `OUT_DIR`. The section determines the scene kind and which declarations it reads:

| Section | Sample shape | Result |
|---|---|---|
| `forms/`, `layouts/` | A `#[halogen::resource]` impl with `form`, a free `fn form(..) -> Form<Model>`, or one field or layout expression in `main` | Edit form on the model's first sample record, with formatted field states; a locally declared `halogen::Input` struct has no records and shows an empty Create form. |
| `tables/` | Any resource impl, a free `fn table(..) -> Table<Model>`, or one column expression in `main` | List over that model's sample records, with its applied state. |
| `infolists/` | Resource impl with `infolist`, a free `fn infolist(..) -> Infolist<Model>`, or one entry expression in `main` | View infolist over the first sample record. |
| `actions/` | First `impl Action<R> for A` or `impl ResourceAction<R> for A` | Header with that action's modal or confirmation opened through its trigger behaviour; record actions use the last sample record, resource actions use the list header. |
| `widgets/` | A free function returning `StatsOverviewWidget`, `Stat` or `ChartWidget` content, including supported arrays and results | Dashboard widget with serialized content and data. |
| `resources/` | A `#[halogen::resource]` impl | Whole Index, Create, Edit or View page with schema and page-header actions. |
| `notifications/` | First `Notification::new(..)` builder chain | The notification's toast before delivery. |

For the first three kinds, a component expression is the only statement in `main`, either `let _ = <component>;` or `<component>;`. Free table and infolist builders and column and entry expressions are placed in a generated resource with the model's Shop policy and empty other builders, so relationship names resolve. A free builder names its model in its return type; an expression names it in the first `Model::column` path it uses. Put that model's column first.

A resource page is selected in this order: `infolist` or `view_header_actions` selects View; `edit_header_actions` selects Edit; `create_header_actions` selects Create. Otherwise the page decides: `resources/view-page` selects View, `resources/edit-page` Edit and `resources/create-page` Create, and other resource samples select Index. View uses the first record; Edit uses the last, an order awaiting shipment for Shop's order actions. Create starts empty. A resource sample that shows Index can't illustrate an option that appears only on its form.

Widget content must be built without a database query. The content adapter accepts stats overviews, charts, individual stats, stat arrays and their supported `laravel::Result` wrappers; the extractor identifies free-function return types containing `StatsOverviewWidget`, `Stat` or `ChartWidget`. A database-backed `Widget::content`, a table widget or a panel's configuration has no matching preview kind.

Notification extraction stops before `send`, `send_to_database` or `broadcast`; the preview delivers nothing. Build from literals or plain function parameters. Referenced parameters may be `String`, `&str`, `&'static str`, `i32`, `i64`, `u32`, `u64`, `usize` or `bool` and receive `Default::default()`. A referenced local computed by the function, a record, a user or `self` can't be supplied. A request-derived resource URL is such a local; don't mark that sample merely because its notification builder can be found.

### Records, list state and honest alt text

`Sample` implementations in `rust/examples/shop/tests/docs_previews.rs` provide seed-derived records, relationship labels and loaded options. Extend those values when a real sample needs them; don't add unrelated columns to the sample builder to accommodate the harness. Relationship labels are keyed by field path, such as `items.product_id` or `page.product.product_id`. Supply each item's selected labels and the options that relationship and tree selects load. Repeatable entry items use View states shaped as `{ "values": …, "urls": {} }`.

Lists reflect the server's answer: default sort and subsequent levels, default group, default filters and badge counts. A scene may choose a resting state after a user sort or group selection through `chosen_query`. The test filters and orders the records, supplies the query, groups and tab counts, and uses empty records when a table explicitly words its empty state. Keep the scene-specific filter and tab predicates faithful to the sample; this is prepared data, not a running server. Read the generated scene before describing its order, groups, counts or emptiness.

Alt text is one sentence ending with a period, describing what the rendered preview shows with Shop's real records and rendered labels. For example: “A Featured column with a green check for the headphones and a red cross for the earbuds.” Verify every claimed colour, icon, disabled state and value in the drawing. Write a toast's alt text for its resting appearance at the default bottom-end position; a preview makes it persistent for inspection, so it can't demonstrate a timeout. Don't describe a later interaction, animation or expiry. The rejected words below also apply to alt text.

The docs column follows Fumadocs' layout ranges: 286px at its narrowest below `md`, 433px from `md` to `xl`, 661px from `xl`, and at most 898px. The site takes each preview's poster and reserved height at the narrowest column of each range, and the frame's 1.5rem padding and any card padding leave less room for container queries. An option visible only from a 48rem or 56rem container, or the `md` viewport, shows at best in the widest columns and never in a poster, so it gets no preview. This includes section asides, wide filter placement and vertical tabs. Keep the sample for the option without a preview marker; don't label the narrow fallback as if it showed the option.

Scenes have serialized data rather than live model instances. Record-dependent `computed`, `icon_with`, `default_with` and similar closures don't run. A `default` doesn't show on a model's Edit form. A form's expressions read only the fields present in that form; a `visible_when` referencing an absent field hides its component as it does on Edit. A sample whose option needs those unavailable values stays unmarked.

Visits are cancelled and only select-option requests have local answers. Saves, server hooks, hovered tooltips, open dropdowns and validation interactions need another form of evidence, such as light and dark screenshots. Action scenes explicitly open their modal; that supported kind doesn't make arbitrary interactions previewable. Every scene needs some text because the renderer test waits for it; a lone icon has no preview.

If a sample can't show its option, omit its marker. When a different sample is needed to teach that option, read the page again and rewrite it whole from a blank file. Never patch the sample, alt text or neighbouring prose into an otherwise retained page.

### Generate and verify

Generate the scenes in `rust/`:

```shell
cargo test -p halogen-shop --test docs_previews
```

Then render them at the repository's root:

```shell
npm test --workspace @halogenhq/react -- previews
```

The Rust test calls each marked sample's builder, writes missing or changed scenes, removes obsolete scenes and fails on drift. Review the generated diff and run it again. It also checks named fields, columns and entries through layouts against record keys; named containers own their nested values, which need visual inspection. Empty Create forms, actions, widgets and toasts are outside that missing-value check. Commit reviewed scenes with their pages. Adding or removing a fence before a marked sample renumbers its scene, so a rewrite keeps the page's fences in place or regenerates its scenes. A fence that moves to another page takes its scene and any Go Shop region with it, under the ID of its place on the new page.

`packages/react/src/previews.test.tsx` renders all committed scenes through `preview/scene.tsx`'s `scenePage` and `SceneView`, shared with conformance and the frame in `packages/react/preview/`. It catches unknown components and console errors; it doesn't prove appearance. Inspect screenshots at the 286, 433 and 661px columns the posters use, captured once the frame reports it is at rest (nothing loading, fonts in, transitions ended) and sized to the document height it posts, as the site sizes its iframe.

## Write a Go page

A Go page is the Rust page written for Go. Start from the Rust page's structure, never from a blank outline of your own:

- Keep the title, the type and the H2 and H3 headings in their order, with their anchors: where Go's words for a heading differ, keep the Rust anchor with an explicit ID, as [Headings](#headings) shows. Write the description, the prose and the tables for Go, with Go's spellings from the vocabulary (`.agents/skills/halogen-components/references/vocabulary.md`): `form.NewTextInput(&p.Name)`, `XOn`, `XWhen`, `XFunc`, `XFor`, `XFrom`.
- On a page marked † in the outline, follow the Rust page's headings but write each step as Go does it: `go get`, the options in `bootstrap/app.go`, a package's `Register`, `laravel dev`, `tests.New`, Go's deployment. Laravel for Go's own docs are the model.
- Where Go checks at boot what Rust's compiler checks, say so where the Rust page names the compile error, with the exact boot error: the text that `laravel.New` returns, every problem that the panel's `Register` found joined with `errors.Join`.
- Link in the body only the Go pages that are written and the shared pages. The docs test resolves every link on disk, so a link to an unwritten Go page fails it; choose the next page among those the Go edition has, as the written Go pages' See also sections do.
- Write a Go page only when every section of it is true in Go and its samples compile. A section waits on every piece it shows: the builders and setters that its samples and its option table name, the Go Shop models that its samples declare over and the `halogentest` helpers that its tests call. Never publish a placeholder, a translated page for an API Go lacks, or a note that a section doesn't apply: until the whole page holds, the page stays in `docs/go/known-missing.json` with the phase that writes it, P70 for a page of v1 and its own phase for a page of a phase after 1.0.
- Writing a page takes it off that list and adds it to its section's `meta.json` in the Go edition, in the outline's order and groups. A section's first Go page brings the section's folder, its titled `meta.json` and the section's entry in `docs/go/meta.json` under its band.
- The historic upgrade guides are Rust's, which the outline's Go column marks `Rust only`; such a page has neither a Go page nor a known-missing entry. A Go guide exists only for a release with a real Go migration, and a later guide of a release with none takes the mark. `reference/optional-features` documents Go's own mechanism, never a counterpart of Cargo features.

### Go samples are regions of Go Shop

Go has no Markdown doctests, so a Go sample is code of Go Shop that the page includes, never code typed into the page. Each Go sample translates one Rust sample and carries that sample's ID, its scene name: the Rust page's path in its edition without `.md` and the fence's place among the page's fenced code blocks, from 1, as `rust/examples/shop/build.rs` counts them. Only a `rust` fence's ID names a region. The second block of `docs/rust/getting-started/installation.md`, the application's options, is `getting-started/installation/2`.

A sample has one of two homes, by whether Shop runs it:

- **Shop's own code** is a region of the Go Shop file that holds it. `bootstrap/app.go`'s options, which list Halogen's commands and the panel, are the region `getting-started/installation/2`.
- **A variant that Shop doesn't run**, such as an admin-only access ability, is a package of its own under `go/examples/shop/docs/<section>/<page>/<dir>/`. `<dir>` is the directory that a reader's application holds the file in (`admin`, `policies`, `tests`), or a word for the variant when the page shows several of one file: `users-and-access/panel-access` holds `policies/`, `reason/` and `development/`, three packages named `policies`. The package keeps the reader's package name, and its package comment names the page it serves.

The region's markers name the ID and enclose what the reader writes, imports included:

```go {title="go/examples/shop/docs/getting-started/installation/policies/admin.go"}
// Package policies holds the admin-only access ability of the Go edition's
// page "Install Halogen" (docs/go/getting-started/installation.md).
package policies

//#region getting-started/installation/5
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the shop's admins into the panel.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion getting-started/installation/5
```

The Go page includes the region in the Rust sample's place with Fumadocs' include directive. Its path is relative to the page, its fragment after the last `#` is the ID, and its `meta` titles the block with the file's path in the reader's application, never in Go Shop:

```md
::include[../../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}
```

Fumadocs' `remarkInclude` (`packages/core/src/mdx-plugins/remark-include.ts` in fumadocs) splits the specifier at its last `#`, draws the region as a code block in the file's language, dedented and without its markers, and fails the site's build when the file or the region is missing. A test's sample is a region of a `_test.go` file of Go Shop, which `go test` runs; Shop's `tests.New(t)` boots the application on its seed and fails the test with every problem that the panel's `Register` returns. Shell commands, configuration, JSON and output stay fences of the page, as on the Rust page.

A Go page's sample IDs are its Rust page's, and every region of Go Shop carries the ID of a Rust sample. Adding or removing a fence on the Rust page renumbers the IDs after it, so the change that renumbers them renames Go Shop's regions too, and the docs test fails until it does.

A Go sample has no `preview` of its own: the Rust scene of its ID stands for both editions. Go Shop's scene test, `go/examples/shop/tests/scenes`, comes with the first Go sample whose Rust sample is previewed. It builds each such sample with the Go builders, as builder parity builds a corpus case, and compares what they produce, the form, the table, the infolist, the resource, the action, the widget or the toast, with the same part of the Rust scene in `rust/examples/shop/previews`. The scene's records, options and props are Rust Shop's sample data, which both editions share.

## Write a shared page

Write a shared page from the contract, the browser's behaviour and the project's policies, as one text for both editions. A wire page shows the JSON a backend emits and a renderer reads, and states absent versus `null`, naming rules, bounds and extension points from `contract/v1` and its README. A frontend page shows TSX, TypeScript, JavaScript or CSS, with the props' types generated from the contract or a component's `.schema.json`. A protocol page shows requests and responses.

When a sentence needs the server, link the edition page that owns it rather than writing it. Link an edition page by its Rust path (`../rust/extending/custom-components.md`); the site sends the reader to the edition they chose. Shared pages have no Shop attachment and no preview.

## The docs test

Read `rust/halogen/tests/docs.rs` before changing any format it parses. Before completing a docs change, run in `rust/`:

```shell
cargo test -p halogen --test docs
cargo test -p halogen-shop --doc
```

Filter doctests by section or item, such as `forms::` or `forms::TextInput`. Changed preview samples also require scene generation and the renderer test above. A change to Go Shop runs `go vet ./...` and `go test ./...` in `go/examples/shop`, on SQLite in memory when `DATABASE_URL` is unset, or on the PostgreSQL database it names.

The structural test checks:

- **The outline.** Every page of the Rust edition and the shared set is an outline page, and every outline page is written; a page's type is its row's; and each `meta.json` lists the pages in the outline's order and groups, the edition's own under its bands. It reads the outline's bands (`## Band`), section headings (`` ### Title · `folder` ``) and the first five columns of each table.
- **Go mirrors Rust.** Go's pages are Rust pages, in the same sections and sidebar order; every Rust page without a Go page is in `docs/go/known-missing.json`, which lists no other page and names a phase of `roadmap/README.md` that isn't done, unless the outline's Go column marks it `Rust only`, which no Go page and no entry may name; and a Go page's H2 and H3 anchors equal its Rust page's, in order.
- **Go samples are Go Shop's regions.** A Go page types no `go` or `rust` sample. Each `::include[<file>#<id>]` on it names a file of Go Shop that holds a region opened by `//#region <id>` and closed by `//#endregion <id>`, and the ID is a Rust sample's of the same page: `<page>/<n>`, its `n`th fence a `rust` one. Every region of Go Shop carries a Rust sample's ID, so a renumbered Rust page fails the test until Go Shop's regions follow.
- **Shared pages hold no Rust or Go fence.**
- **Every page:** titled navigation; existing pages and folders listed once; required front matter, known types and keys, `related` and `prerequisites` that name pages; nonempty bodies; relative links and anchors that resolve; language-labelled fences with rustdoc attributes and valid title and preview blocks; preview markers only on compiled `rust,standalone_crate` samples (never `compile_fail`) of the Rust edition's eight previewed sections, each with its committed scene; ignored samples only on pages whose `roadmap` names unfinished phases, and every Rust sample of a historic upgrade guide ignored, with no `roadmap`; no rejected word in prose, title, description or alt text; every Rust page attached to Shop; the checked READMEs' links; and the Forge coverage map's rows linking their pages.

Compilation belongs to Shop's doctests and Go Shop's build: the docs test reads Go Shop's regions without compiling them, and Go Shop's scene test holds the previewed Go samples to their Rust scenes.

When a phase ships, read the implementation and rewrite the affected pages whole in the same change. Compile their applicable ignored samples, remove finished phase IDs and omit `roadmap` when none remain. Removing a marker or changing a fence alone isn't a docs rewrite. When a Go wave ships, write the Go pages whose every section it makes true, and leave the rest in `docs/go/known-missing.json`.

## Links

Use relative `.md` links within the docs, such as `[Validate input](../forms/validation.md#text-rules)` or `[trim](#trim)`. Between sets, link up through `docs/`: a Rust page links a shared page as `../../shared/glossary.md`, and a shared page links a Rust page as `../rust/forms/validation.md`. Fumadocs resolves them with `createRelativeLink`; they also work in editors and on GitHub. Absolute site paths such as `/rust/docs/0.x/forms/validation` are rejected. An edition page links only its own edition and the shared set, and a Go page only the Go pages that are written.

Anchors follow GitHub: lowercase, strip punctuation, replace spaces with hyphens and suffix duplicate headings with `-1`, `-2`, and so on. `### Maximum length` gives `#maximum-length`.

External links use absolute URLs: repository files at `https://github.com/halogenhq/halogen/blob/main/…` with their full path from the repository's root (`rust/examples/demo/README.md`, `rust/halogen/src/…`), Rust items at `https://docs.rs/halogen/latest/halogen/…`, Go items at `https://pkg.go.dev/halogenhq.dev/halogen/…`, and each edition's framework docs at `https://laravel.com/rust/docs/0.x/<page>` or `https://laravel.com/go/docs/0.x/<page>`. Link the framework's human-readable HTML pages, optionally with a `#anchor` verified on the destination; never its `.md` URLs, which serve raw Markdown for agents. Agents establish framework facts from the Markdown the framework ships; readers follow the HTML links. Filament 6 links belong in comparisons.

Link a concept or API on first mention, using its title or name and a useful deep anchor. How-tos link their API references; references link their main task and testing guide; every page links its underlying explanation. Avoid “here” and “this page”.

### See also

End every page but a tutorial chapter with “See also”: three to five type-labelled links chosen by the reader's next action, never by nearness in the sidebar, and excluding links already on the first screen. Label each with its type: “How-to: Select parents and related records from a tree”, “Reference: Select”, “Explanation: Policies and record scopes”, “Testing: Test forms”. A component reference links its principal task, its family's shared options and its test guide; it doesn't repeat the task's procedure. A tutorial chapter ends with “Next” instead.

## Page templates

Choose the template of the page's type and keep its sequence. Lead with the result a user sees, then the minimum code, guarantees and rejections, denial, error and scale behaviour, and the next useful page.

### Landing page

Every section opens with `index.md`, under 600 words: what the section helps the reader accomplish, the choice the reader makes first (which page kind, which delivery, which extension point), one small example or result where it helps, then the section's pages listed under **Guides** and **Reference** as the sidebar groups them, and links to its prerequisites and its test guide. Its type is `explanation`, except the tutorial's opening chapter (`tutorial`) and the upgrade guides' index (`how-to`).

### Tutorial chapter

Open with what the chapter adds to Shop and a screenshot of the result. Follow with “Before you start” linking the previous chapter, then three to six outcome-named steps. Each step has one or two sentences, a whole changed file or function with a file title, and a screenshot, observed output or passing test. Finish with “What you built” (three to five outcomes) and “Next” (the next chapter).

Link explanations instead of teaching them again. Shiki `// [!code ++]` can mark changed lines while remaining a Rust or Go comment. Match the finished chapter to Shop. A callout belongs only where a step can go wrong, such as a destructive migration.

### How-to

Open with the task's result, such as exporting the listed or selected records to CSV or Excel. State prerequisites, then show the minimum complete solution with visible imports and a titled application file. Follow with sections for the real variations and next steps, an optional symptom-based “Troubleshooting”, and “See also”. Later chains need prose locating them, such as “in the resource's `table`”. State what is checked and when, with exact boot errors.

### Explanation

Open with the subject and why it matters. Develop three to six ideas under noun-phrase headings; include “Why it works this way” for the choice, the alternatives, Filament's approach and Halogen's reason. Finish with the how-tos and references that apply it. Titles name the subject (“Policies and record scopes”, “The life of a write”). Code illustrates an idea. Use at most one diagram, with a repository text source and equivalent Markdown steps or table.

### Component reference

Begin with one defining sentence. “Usage” supplies the smallest contextual sample with a file title and a preview when visible, then **Binds to:** with column types and **Compiles only on:** with bounds and a collapsed exact diagnostic (on a Go page, **Checked at boot:** with the exact boot error). “Options” is a complete table of the component's options:

| Option | Method | Takes | Does |
|---|---|---|---|
| [Maximum length](#maximum-length) | `max_length` | `usize` | Refuses longer input and shows a counter. |

The Option cell names the subject and links its section; the Method cell is this edition's spelling. Follow the table with a link to the family's shared options.

Group the option sections by topic under neutral H2 headings (“Numbers”, “Look”), each option an H3 named for its subject (“Maximum length”). Each gives the behaviour and visible result, the minimum chain with its applicable preview, its constraints and boot rejections, then its API item link (docs.rs or pkg.go.dev). A variant constructor gets an H2 named for the variant (“Relationship options”) or its own page. Keep an opt-out beside the option it disables. Closure entries in the table name types such as `Fn(&Order) -> bool`, and samples show typed arguments. State shared options once on the family's basics page.

Finish with “Testing” (a paragraph and sample linked to its guide), an optional “Troubleshooting”, then “See also”. Every option in the table has a section. Use screenshots for interaction states that scenes don't support.

### Lookup and upgrade references

A lookup opens with one sentence and a table for short entries. Entries needing detail get a heading named for the command or subject, a synopsis, a flags table and an observed example or output. Give searchable compiler and boot errors short-named sections, verbatim code blocks, a one-sentence cause and a code fix; the diagnostics pages split the catalogue by area as the outline does.

An upgrade guide opens with estimated minutes for Shop and what lengthens the work. List linked changes under “High impact”, “Medium impact” and “Low impact”, then detail each change with **Likelihood of impact**, **You're affected if**, **How you'll notice** (verbatim compiler or boot error) and **What to do** (before and after code). Before 1.0 most breaking changes appear at compilation; preserve their searchable diagnostics, copied from a real compilation.

Only the newest guide compiles its samples: its code of the release before is `compile_fail`, and its code of the release it leads to compiles in Shop. A guide older than the newest is historic. Its samples are the code of releases that the crate has moved past, so they stay as they were written, each Rust fence `rust,ignore` and the page without a `roadmap`, since no phase brings them back; its opening says that they compile against the releases it leads from and to. The guide that a release adds turns the one before it historic in the same change, and the docs test checks both rules (`a_historic_upgrade_guide_ignores_its_samples`).

### Callouts

Use Markdown Fumadocs admonitions:

```md
:::note
A consequential fact the reader could miss.
:::

:::warning
A step that can lose data, compromise access or fail silently.
:::

:::note[Coming from Filament]
An action takes an input struct that derives `halogen::Input`.
:::
```

Limit notes to two per page and the Filament comparison to one misleading habit. Warnings require a real consequence. Put ordinary advice in prose; omit tips, infos and “good to know” boxes.

## Code and voice

Use app-root file titles, relative to the application's own root as a reader's project has it: `src/admin/resources/products.rs`, `src/models/order.rs`, `src/admin/actions/mark_as_shipped.rs`, `tests/smoke.rs`, `resources/js/components/rating-field.tsx` in Rust, and `admin/products.go`, `policies/admin.go`, `bootstrap/app.go`, `tests/panel_test.go` in Go. Shell commands have neither titles nor `$` prompts; output has a separate block. The site labels `compile_fail` samples “Doesn't compile”.

Show imports in the first sample and give enough prose context for later chains. Include signatures that teach types. Use typed columns, constructors and action types: `TextInput::new(Product::name)`, `hidden_on(Operation::Edit)`, `call_action::<MarkAsShipped>()`. Show informative closure arguments such as `|order: &Order| order.status.is_open()`. Propagate application errors with `?`; reserve `unwrap` and `expect` for tests. Use async only for async APIs and never await builders. A Go sample takes its fields as pointers into the probe (`form.NewToggle(&p.Featured)`), returns errors rather than panicking, and takes `ctx context.Context` first in a callback that does I/O.

Follow rustfmt and fit Rust samples within 90 columns; Go Shop's regions are `gofmt`'s. Comments explain non-obvious reasons. Use only a few Shiki attention marks per page. For a server and frontend pair, define the server's props first on the edition page and the TSX in Shared. Tabs present alternatives such as engines or operating systems, and served Markdown labels each block. Follow visible behaviour with a live preview or light and dark interaction screenshots; show test output when it teaches a readable outcome.

Write developer to developer in second person, present tense, active voice and contractions. Describe the panel user and their result with exact APIs, messages, units and limits. Use one idea per sentence and one subject per paragraph. Replace adjectives and unsupported claims with evidence; state limits and the places where Filament leads.

### Words and tells to avoid

| Avoid | Reason | Write instead |
|---|---|---|
| simply, just, easy, easily, quickly, effortless, straightforward | Judges effort | Delete |
| powerful, seamless, robust, flexible, blazing, cutting-edge, game-changing, supercharge, unlock, elevate, leverage, utilize, empower | No concrete claim | A measured fact at a stated size |
| please, please note, note that, it's worth noting, keep in mind | Filler | State the fact |
| “Let's”, “we'll”, “In this guide, we will explore” | Delays the subject | Lead with the result |
| “It's not just X, it's Y”; “Whether you're X or Y”; “From X to Y” | Marketing rhythm | One plain claim |
| delve, crucial, vital, essential, comprehensive, ensure (as filler), landscape, realm | Vague emphasis | Concrete verbs |
| Habitual adjective triplets, three-part lists, em-dash chains, rhetorical questions, repeating summaries | Formulaic | The structure the content needs |
| “out of the box”, “under the hood”, “magic” | Conceals behaviour | “with no code of yours”, “Halogen runs…” |
| now, new, no longer, previously, currently, at the moment, coming soon, planned, “Update:” | History or availability | The current behaviour |
| Exclamation marks, emojis, jokes | Distraction | Omit |
| “click here”, “this link” | Unsearchable destination | The destination title |

Read the opening screen aloud and rewrite a launch-post opening before handing it off.

### Words the docs test rejects

Keep this heading and its following `text` fence in this exact format, one entry per line: `rust/halogen/tests/docs.rs` parses them. It matches whole words and phrases case-insensitively in body prose, title, description and preview alt text. Body code spans, fence contents, link targets, HTML comments and other metadata are excluded. The list is the strict subset with no useful prose use here.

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

Use Filament 6's shared names, excluding deprecated ones: Panel, Resource, Page, Cluster, Field, Column, Filter, Action, Bulk action, Infolist, Entry, Widget, Relation manager, Render hook, Plugin, Theme, Tenant, Global search, Simple resource and Nested resource. The `halogen-components` skill's [vocabulary](../halogen-components/references/vocabulary.md) holds the one meaning of each term, the words never used for it, and the setter grammar in both languages; a page names each option exactly as its edition's builder spells it.

In Rust, constructors use `new`, and `with_` starts only a constructor. Options are snake_case and actions are types. Predicates start with `is_`, `has_`, `can_` or `should_`, and opt-outs with `without_`. A setter's suffix names what it takes: `hidden_on(Operation::Edit)` an operation, `visible_when(..)` an expression, `default_with(|order: &Order| ..)` a closure, `visible_for(..)` a policy's ability and `visible_from(ContainerSize::Md)` a container size. Lifecycle hooks start with `on_`, `before_` or `after_`, as `after_state_updated` does. In Go, constructors are `NewX` in the builder's area package and the setters are `X`, `WithoutX`, `XOn`, `XWhen`, `XFunc`, `XFor` and `XFrom`. Laravel's validation names, such as `required_with`, keep Laravel's meaning in both.

Qualify an option's first mention in code font (`TextInput::max_length`), then shorten to `max_length`. The type is `Select`; the concept is “a select” or “the field”. Define vocabulary in the glossary:

| Term | Meaning | Avoid |
|---|---|---|
| the schema | Versioned panel-to-renderer JSON | config, Filament schema |
| layout component | Section, Grid, Tabs and peers | schema component |
| schema page | Page composed on the server | settings page as the category |
| custom page | Page drawn by your component | |
| renderer | Frontend drawing the schema | theme |
| asset module | Built JavaScript registering components | bundle, plugin JS |
| custom element | Standard web component, explained once | Repeated web component |
| boot check | Checks as the app starts | validation, startup check |
| policy, ability | Framework authorization types and methods | permissions except role rights |
| record, model | Row and its type | entity, object |
| the user, the panel user | Person using the panel | admin except the role |
| you, your application | Developer and app | host |
| edition | Halogen for one Laravel edition, Rust's or Go's | version, flavour |
| Laravel for Rust, `laravel-rust`; Laravel for Go | The frameworks and their packages | Laravel alone |

Match visible UI labels in bold (**Save**, **New product**, **Mark as shipped**) and keys as `Cmd+K` / `Ctrl+K`. Code-format commands, paths, types and values.

| Page | Target | Split when |
|---|---|---|
| Landing page | 300–600 words plus links | Keep short |
| Tutorial chapter | 1,200–2,500 words | More than six steps |
| How-to | 400–1,500 words | Two independently searched tasks |
| Explanation | 800–2,000 words | Two independent ideas |
| Component reference | Usually 800–3,000 words | Over 4,000: separate a variant |
| Lookup reference | What the list needs | Over 5,000: group into pages |
| Upgrade guide | What the release needs | Never |

Average under 20 words per sentence, at most five sentences per paragraph and a heading per 400 words. A short page that answers one searched task stays short. Coordinate splits with the outline.

## Site and agent contract

The site, built in its own repository, reads the latest release's tag and `main`. It serves each edition at `/<edition>/docs/<version>/<section>/<page>` and the shared pages at `/docs/<version>/shared/<page>`, with `0.x` the latest release and `main` the development line; a section's opening page is the section's URL, `/rust/docs/0.x/forms`, and `/docs` is the hub where a reader picks an edition. Old URLs have no redirects, so a link from outside the docs (a README, a crate's documentation, the bundled skill) names its page's URL in this form. The edition switcher keeps the version, section, slug and heading anchor; when the other edition lacks the page it says so and offers that edition's section and the page it has. Search covers the chosen edition and the shared section. Keep source plain Markdown without JSX; callouts, cards and includes use directives and previews use fence attributes. GitHub readers must understand the source without the site chrome. A live preview shows the PNG poster for the reader's layout range in a box of its resting height, then swaps in the frame once the scene is at rest; served Markdown supplies both appearances in a `<picture>`.

Agents read the same pages through Fumadocs' LLM features, generated from processed Markdown rather than HTML:

| URL | Holds |
|---|---|
| `/llms.txt` | How the docs split into editions, versions and shared pages, with each edition's versions linked: read the version the application's lock file resolves to, port Filament through the edition's name map rather than method by method, and read signatures on docs.rs |
| `/llms.mdx/<edition>/docs/<version>/llms.txt` | One version of one edition, its shared pages included, in llmstxt.org format with each page's description and Markdown URL |
| `/llms.mdx/<edition>/docs/<version>/llms-full.txt` | Every page of that version in one file, with its previews' image links |
| `/llms.mdx<page URL>.md` | One page's Markdown, such as `/llms.mdx/rust/docs/0.x/forms/text-input.md`, opening with its title, its description and its page URL, with absolute links to other pages' Markdown |

No file holds two editions or two versions, so an agent never reads two versions' APIs side by side. The `roadmap` front matter isn't served.

Exact API names in option tables, neutral headings, searchable errors, visible first-sample imports, shared options stated once, alternative-only tabs, stable anchors and standalone descriptions serve both audiences. Keep the Filament map explicit.

Public signatures, bounds, generics, feature gates and applicable `# Panics` and `# Errors` belong in docs.rs, and Go's in its package documentation. Their item summaries, short examples, module introductions and module maps link the guide. The guide teaches user behaviour, combinations, boot checks, policy behaviour, tasks and troubleshooting with previews. End option sections at their API item, such as `https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_length`. Short table types such as `impl Into<String>` belong in the guide; full bounds belong in the API docs.

Check the shared wire pages against the contract (`contract/v1`), each edition's types and the generated `packages/core/src/contract.gen.ts`, and the JavaScript references against the public package entries. A contract change rewrites these pages whole.
