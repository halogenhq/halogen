---
name: writing-halogen-docs
description: Write complete Halogen documentation pages and writing references. Covers the approved outline, Shop samples, per-sample live previews and supported scene shapes, front matter, navigation, templates, voice, links, doctests, reviews and roadmap removal. Use for docs/, rust/examples/shop/src/docs, the docs harness and this skill's references.
---

# Writing Halogen's documentation

The guide lives in top-level `docs/`. The Fumadocs site at halogenhq.dev renders it for people and serves the same source as Markdown and `llms.txt` for agents. Write one account that works for both readers.

Read [outline.md](outline.md) for the approved pages, titles, types, scope, sidebar order and research provenance. Read [shop.md](shop.md) for Shop's panel, models, typed columns, policies, actions, widgets, logins and extension rules. This file governs how to research, write, illustrate and check those pages. Use `halogen-frontend` for the preview frame and `testing-halogen` for its verification.

The guide's sources sit in two places. The pages are Markdown under `docs/` at the repository's root. Their Rust samples compile in Shop, `rust/examples/shop`, a member of the Cargo workspace in `rust/`, where every `cargo` command on this page runs; `npm` commands run at the repository's root.

## Write from a blank file on every pass

Read the entire page and the sources that establish its behavior. Gather review findings and code changes before choosing the page's template and writing it top to bottom from a blank file. Preserve useful meaning in a coherent description of the current state.

Repeat that process for a first draft, review, code sync, merge resolution or removal of roadmap markings. Do not insert corrections beside old statements, append paragraphs or rows, or resolve a conflict by keeping fragments from both sides. Reviewers report findings; the writer verifies them and folds them into a complete rewrite. Read the result for duplicated facts, misplaced sections and inconsistent lists.

`AGENTS.md` applies this rule to skills and their references, READMEs, `SECURITY.md` and the bundled skill too. History belongs in git, `CHANGELOG.md` and upgrade guides. Write as if the page were written for the first time: no dated notes, “Update:” paragraphs, or change descriptions using “now”, “new”, “no longer” or “previously”.

## Establish behavior and scope

Describe the whole roadmap in the present tense as available. Implemented facts come from public builders, handlers and tests. For unbuilt APIs, read the owning phase under `roadmap/phases/` and its decisions in `roadmap/decisions.md`; resolve uncertain names, signatures, defaults, messages and limits before writing. Do not invent an API or put availability labels in the body. Hidden `roadmap` front matter identifies samples that the harness cannot compile.

Follow `AGENTS.md` for external primary sources. The outline's Source column records provenance, including paths from Git history; the current `docs/` tree is the guide source. Find the resolved framework documentation with `node ../.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`, run in `rust/` because it reads `cargo metadata`.

Use Shop in `rust/examples/shop`, whose library is `app`: products, categories, orders, order items, customers and users with `Role::Admin` or `Role::Staff`, together with the models its guides need. Keep The Forge's magazine domain out of these samples. Do not introduce `Foo`, `MyModel` or fictitious users. Extend missing store data under [shop.md](shop.md). The tutorial starts from a fresh Laravel for Rust application and ends at the finished Shop app.

Choose pages from the outline. Adding, moving or renaming a page keeps the outline, explicit navigation and Shop attachment in agreement in the same change, with each affected writing reference rewritten whole.

## Files, navigation and metadata

Pages use `docs/<section>/<slug>.md`; only outline-declared opening pages use `index.md`. Sections are getting-started, tutorial, core-concepts, resources, forms, tables, infolists, actions, dashboards-and-widgets, notifications, panels, users-and-access, realtime-and-collaboration, ai-and-apis, extending, testing, production, reference and project. Upgrade guides live in `docs/project/upgrade/`.

Each folder has a titled Fumadocs `meta.json` with every page stem and subfolder listed once in sidebar order. Use separators such as `---Fields---` for the outline's bold subgroups. Do not use rest items (`...`), extracts or links. `docs/meta.json` orders the sections. No outline page may be an empty stub.

```json
{"title": "Forms", "pages": ["index", "field-basics", "---Fields---", "text-input"]}
```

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

`title` supplies the site heading, so begin the body without an H1. Reference titles use API names without backticks. Quote titles beginning with `#` or `@`, or containing `: `. `description` is a standalone sentence of at most 25 words, used by search, `llms.txt` and agents. `type` is tutorial, how-to, concept or reference.

List three to five `related` paths, most useful first, under `docs/` without `.md`. `prerequisites` identifies the concept pages a reader needs, rarely more than two. Supply the Filament 6 equivalent as `filament` where one exists. These keys accompany served Markdown. An unbuilt sample also needs a one-line list such as `roadmap: [P55, P59]`, naming its unfinished phases.

These are the only accepted keys. Write scalars on one line and `related` and `prerequisites` as block lists; the harness reads them line by line. A preview is an attribute of a sample's fence.

## Compile samples in Shop

Attach each page through `pages!` in its section module under `rust/examples/shop/src/docs/`; section module names use underscores. A page beyond the outline also needs an attachment. Its path is relative to the repository's root, where `docs/` lives:

```rust
TextInput = "docs/forms/text-input.md",
```

Every sample is a separate crate and supplies its own imports and declarations.

| Purpose | Fence | Setup |
|---|---|---|
| Application code | `rust,standalone_crate` | Hidden `# use app::*;` resolves `crate::models`; add hidden `# fn main() {}` for item-only samples. |
| Tests | `rust,no_run,test_harness` | Import `app::` as an application test would. |
| Deliberate compiler rejection | `rust,compile_fail,standalone_crate` | Obtain any quoted diagnostic from a real compilation. |
| Unbuilt API | `rust,ignore` | Match its phase spec and name that phase in `roadmap`. |

Place file titles and preview alt text in braces after the language and Rust attributes:

````md
```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An Order number input with a # prefix, holding 10263."}
````

Only `title` and `preview` are accepted, each once. Neither value may contain a double quote (`"`) or a backslash, including escaped quotes. A bare `title="…"` or an embedded quote can make rustdoc silently drop the sample. Name a language on every fence, including `text` for output; rustdoc treats an unlabelled fence as Rust.

Hidden `# ` lines supply harness setup. A lone `#` becomes an empty line and escaped `##` becomes `#`. The site and served Markdown omit harness lines, but imports and implementation a reader must write stay visible. Verify shell, TOML, TSX, JSON and output with their own tools; publish only output you observed.

## Show the sample's visible result

Mark a sample with `preview="<alt>"` when its option can be seen in the preview at rest. The site draws that sample's schema through the real React renderer in Halogen's default light or dark theme, immediately beneath its code. Light and dark PNG posters of the same scene stand in until the frame is at rest and serve Markdown, `llms.txt` and readers without JavaScript. Do not add a separate image or embed for a live preview.

Visible options include affixes, placeholders on empty fields, helper text, hints, disabled and read-only states, inline labels, badges, colours, icons, money/date/number formatting, limits, wrapping, search boxes, multiple values, sizes, descriptions and layouts. Saving, trimming, authorization, server hooks and validation rules have no visible result at rest; a required mark or character counter does. Keyboard hints and interaction-only states do not warrant a live preview.

### Section and sample shapes

`rust/examples/shop/build.rs` counts every fenced code block from 1. A preview on block 3 of `docs/forms/text-input.md` produces `rust/examples/shop/previews/forms/text-input/3.json`, named `forms/text-input/3`. It restores hidden lines, parses the sample with `syn` and generates modules in Cargo's `OUT_DIR`. The section determines the scene kind and which declarations it reads:

| Section | Sample shape | Result |
|---|---|---|
| `forms/` | A `#[halogen::resource]` impl with `form`, a free `fn form(..) -> Form<Model>`, or one field/layout expression in `main` | Edit form on the model's first sample record, with formatted field states; a locally declared `halogen::Input` struct has no records and shows an empty Create form. |
| `tables/` | Any resource impl, a free `fn table(..) -> Table<Model>`, or one column expression in `main` | List over that model's sample records, with its applied state. |
| `infolists/` | Resource impl with `infolist`, a free `fn infolist(..) -> Infolist<Model>`, or one entry expression in `main` | View infolist over the first sample record. |
| `actions/` | First `impl Action<R> for A` or `impl ResourceAction<R> for A` | Header with that action's modal or confirmation opened through its trigger behavior; record actions use the last sample record, resource actions use the list header. |
| `dashboards-and-widgets/` | A free function returning `StatsOverviewWidget`, `Stat` or `ChartWidget` content, including supported arrays/results | Dashboard widget with serialized content and data. |
| `resources/` | A `#[halogen::resource]` impl | Whole Index, Create, Edit or View page with schema and page-header actions. |
| `notifications/` | First `Notification::new(..)` builder chain | The notification's toast before delivery. |

For the first three kinds, a component expression is the only statement in `main`, either `let _ = <component>;` or `<component>;`. Free table/infolist builders and column/entry expressions are placed in a generated resource with the model's Shop policy and empty other builders, allowing relationship names to resolve. A free builder names its model in its return type; an expression names it in the first `Model::column` path it uses. Put that model's column first.

A resource page is selected in this order: `infolist` or `view_header_actions` selects View; `edit_header_actions` selects Edit; `create_header_actions` selects Create. Otherwise `resources/view-page` selects View, `resources/create-and-edit-pages` selects Edit, and other resource samples select Index. View uses the first record; Edit uses the last, an order awaiting shipment for Shop's order actions. Create starts empty. A resource sample that shows Index cannot illustrate an option that appears only on its form.

Widget content must be built without a database query. The content adapter accepts stats overviews, charts, individual stats, stat arrays and their supported `laravel::Result` wrappers; the extractor identifies free-function return types containing `StatsOverviewWidget`, `Stat` or `ChartWidget`. A database-backed `Widget::content`, table widget or panel configuration has no matching preview kind.

Notification extraction stops before `send`, `send_to_database` or `broadcast`; the preview doesn't deliver anything. Build from literals or plain function parameters. Referenced parameters may be `String`, `&str`, `&'static str`, `i32`, `i64`, `u32`, `u64`, `usize` or `bool` and receive `Default::default()`. A referenced local computed by the function, record, user or `self` cannot be supplied. A request-derived resource URL is such a local; do not mark that sample merely because its notification builder can be found.

### Records, list state and honest alt text

`Sample` implementations in `rust/examples/shop/tests/docs_previews.rs` provide seed-derived records, relationship labels and loaded options. Extend those values when a real sample needs them; do not add unrelated columns to the sample builder to accommodate the harness. Relationship labels are keyed by field path, such as `items.product_id` or `page.product.product_id`. Supply each item's selected labels and the options relationship/tree selects load. Repeatable entry items use View states shaped as `{ "values": …, "urls": {} }`.

Lists reflect the server's answer: default sort and subsequent levels, default group, default filters and badge counts. A scene may choose a resting state after a user sort or group selection through `chosen_query`. The test filters and orders the records, supplies query/groups/tabCounts and uses empty records when a table explicitly words its empty state. Keep the scene-specific filter and tab predicates faithful to the sample; this is prepared data, not a running server. Read the generated scene before describing its order, groups, counts or emptiness.

Alt text is one sentence ending with a period, describing what the rendered preview shows with Shop's real records and rendered labels. For example: “A Featured column with a green check for the headphones and a red cross for the earbuds.” Verify every claimed colour, icon, disabled state and value in the drawing. Write a toast's alt text for its resting appearance at the default bottom-end position; a preview makes it persistent for inspection, so it cannot demonstrate a timeout. Do not describe a later interaction, animation or expiry. The rejected words below also apply to alt text.

The docs column follows Fumadocs' layout ranges: 286px at its narrowest below `md`, 433px from `md` to `xl`, 661px from `xl`, and at most 898px. The site takes each preview's poster and reserved height at the narrowest column of each range, and the frame's 1.5rem padding and any card padding leave less room for container queries. An option visible only from a 48rem or 56rem container, or the `md` viewport, shows at best in the widest columns and never in a poster, so it gets no preview. This includes section asides, wide filter placement and vertical tabs. Keep the sample for the option without a preview marker; do not label the narrow fallback as if it showed the option.

Scenes have serialized data rather than live model instances. Record-dependent `computed`, `icon_with`, `default_with` and similar closures do not run. A `default` doesn't show on a model's Edit form. A form's expressions read only the fields present in that form; a `visible_when` referencing an absent field hides its component as it does on Edit. A sample whose option needs those unavailable values stays unmarked.

Visits are cancelled and only select-option requests have local answers. Saves, server hooks, hovered tooltips, open dropdowns and validation interactions need another form of evidence, such as light and dark screenshots. Action scenes explicitly open their modal; that supported kind does not make arbitrary interactions previewable. Every scene needs some text because the renderer test waits for it; a lone icon has no preview.

If a sample cannot show its option, omit its marker. When a different sample is needed to teach that option, read the page again and rewrite it whole from a blank file. Never patch the sample, alt text or neighboring prose into an otherwise retained page.

### Generate and verify

Generate the scenes in `rust/`:

```shell
cargo test -p halogen-shop --test docs_previews
```

Then render them at the repository's root:

```shell
npm test --workspace @halogenhq/react -- previews
```

The Rust test calls each marked sample's builder, writes missing/changed scenes, removes obsolete scenes and fails on drift. Review the generated diff and run it again. It also checks named fields, columns and entries through layouts against record keys; named containers own their nested values, which need visual inspection. Empty Create forms, actions, widgets and toasts are outside that missing-value check. Include reviewed scenes with their sample pages.

`packages/react/src/previews.test.tsx` renders all committed scenes through `preview/scene.tsx`'s `scenePage` and `SceneView`, shared with conformance and the frame in `packages/react/preview/`. It catches unknown components and console errors; it does not prove appearance. Inspect screenshots at the 286, 433 and 661px columns the posters use, captured once the frame reports it is at rest (nothing loading, fonts in, transitions ended) and sized to the document height it posts, as the site sizes its iframe.

## Structural checks and completed phases

Read `rust/halogen/tests/docs.rs` before changing any format it parses. Before completing a docs lane run, in `rust/`:

```shell
cargo test -p halogen --test docs
cargo test -p halogen-shop --doc
```

Filter doctests by section or item, such as `forms::` or `forms::TextInput`. Changed preview samples also require scene generation and the renderer test above.

The structural test checks titled navigation, existing pages and folders listed once, required front matter and nonempty bodies, recognized types and keys, relative links and anchors, language-labelled fences, rustdoc attributes and valid title/preview blocks. Preview markers require nonempty alt text on compiled `rust,standalone_crate` samples, never `compile_fail`, within the seven sections above, and a committed scene. It rejects unsupported ignored samples, unknown/done roadmap phases, rejected prose and alt text, missing Shop attachments, broken checked README links and Forge coverage rows without documentation links. Compilation belongs to Shop doctests.

When a phase ships, read the implementation and rewrite affected pages whole in the same change. Compile their applicable ignored samples, remove finished phase IDs and omit `roadmap` when none remain. Removing a marker or changing a fence alone is not a docs rewrite.

## Links

Use relative `.md` links within the guide, such as `[Validate input](../forms/validation.md#text-rules)` or `[trim](#trim)`. Fumadocs resolves them with `createRelativeLink`; they also work in editors and GitHub. Absolute site paths such as `/docs/forms/validation` are rejected.

Anchors follow GitHub: lowercase, strip punctuation, replace spaces with hyphens and suffix duplicate headings with `-1`, `-2`, and so on. `### \`max_length\`` gives `#max_length`; `## Select::relationship` gives `#selectrelationship`. Preserve an established anchor when renaming a heading with an explicit ID: `## Export some columns [#export-only-some-columns]`.

External links use absolute URLs: repository files at `https://github.com/halogenhq/halogen/blob/main/…` with their full path from the repository's root (`rust/examples/demo/README.md`, `rust/halogen/src/…`), public items at `https://docs.rs/halogen/latest/halogen/…`, and versioned Laravel for Rust framework docs at `https://laravel.com/rust/docs/0.x/<page>`. Links from user documentation to framework documentation must use these human-readable HTML pages, optionally followed by a `#anchor` verified to exist on the destination page. Never use framework `.md` URLs in reader-facing links: they serve raw Markdown for agents. Agents establish framework facts from the Markdown resolved by `docs-path.mjs` in `rust/`; readers follow the HTML links. Filament 6 links belong in comparisons.

Link a concept or API on first mention, using its title/name and a useful deep anchor. How-tos link API references; references link the main task and testing guide; every page links its underlying concept. End with three to five type-labelled “See also” links, such as “Reference: `ExportBulkAction`”, excluding links already on the first screen. Avoid “here” and “this page”.

## Page templates

Choose a template and keep its sequence. Lead with the result a user sees, then minimum code, guarantees and rejections, denial/error/scale behavior and the next useful page. For a relationship select, explain choosing a category before the builder, then its verified scope, validation and search limit.

### Tutorial chapter

Open with what the chapter adds to Shop and a screenshot of the result. Follow with “Before you start” linking the previous chapter, then three to six outcome-named steps. Each step has one or two sentences, a whole changed file or function with a file title, and a screenshot, observed output or passing test. Finish with “What you built” (three to five outcomes) and “Next” (the next chapter).

Use headings such as “The list shows the pending orders first”. Link concept explanations instead of teaching them again. Shiki `// [!code ++]` can mark changed lines while remaining a Rust comment. Match the finished chapter to Shop. A callout belongs only where a step can go wrong, such as a destructive migration.

### How-to

Open with the task's result, such as exporting the listed or selected records to CSV or Excel. State prerequisites, then show the minimum complete solution with visible imports and a titled application file. Follow with sections for actual variations or next steps, optional symptom-based “Troubleshooting”, and “See also”. Later chains need prose locating them, such as “in the resource's `table`”. Use task headings that can stand alone as links. State what is checked and when, with exact boot errors.

### Concept

Open with the subject and why it matters. Develop three to six ideas under noun-phrase headings; include “Why it works this way” for the choice, alternatives, Filament's approach and Halogen's reason. Finish with applying how-tos and references in “See also”. Titles imply “About”, such as “Authorization” or “The life of a write”. Code illustrates an idea. Use at most one diagram, with a repository text source and equivalent Markdown steps/table.

An overview concept `index.md` stays under 600 words: purpose, one picture, minimum example, mental model and every section page grouped under “Guides” and “Reference”. Keep the tutorial introduction's and upgrade index's declared tutorial/how-to types.

### Component reference

Begin with one defining sentence. “Usage” supplies the smallest contextual sample with file title and a preview when visible, then **Binds to:** with column types and **Compiles only on:** with bounds and a collapsed exact diagnostic. “Options” is a complete Method/Takes/Does table linking each method to its section, followed by a link to shared family options.

Group option sections by topic, with `### \`method_name\`` headings. Each gives behavior and visible result, minimum chain and applicable preview, constraints/boot rejections, then its docs.rs item link. A variant constructor gets an H2 such as `## Select::relationship` or its own page. Keep `without_trim` beside the option it disables. Closure table entries name types such as `Fn(&Order) -> bool` and samples show typed arguments. State shared options once on the family basics page.

Finish with “Testing” (a paragraph and sample linked to its guide), optional “Troubleshooting”, then “See also”. Every method in the table has a section. Use screenshots for interaction states unsupported by live scenes.

### Lookup and upgrade references

A lookup opens with one sentence and a table for short entries. Entries needing detail get an API/command-named heading, synopsis, flags table and observed example/output. Give searchable compiler/boot errors short-named sections, verbatim code blocks, a one-sentence cause and a code fix.

An upgrade guide opens with estimated minutes for Shop and what lengthens the work. List linked changes under “High impact”, “Medium impact” and “Low impact”, then detail each change with **Likelihood of impact**, **You're affected if**, **How you'll notice** (verbatim compiler/boot error) and **What to do** (before/after code). Before 1.0 most breaking changes appear at compilation; preserve their searchable diagnostics.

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

Use app-root file titles, relative to the application's own root as a reader's project has it: `src/admin/resources/products.rs`, `src/models/order.rs`, `src/admin/actions/mark_as_shipped.rs`, `tests/smoke.rs`, `resources/js/components/rating-field.tsx`. Shell commands have neither titles nor `$` prompts; output has a separate block. The site labels `compile_fail` samples “Doesn't compile”.

Show imports in the first sample and give enough prose context for later chains. Include signatures that teach types. Use typed columns, constructors and action types: `TextInput::new(Product::name)`, `hidden_on(Operation::Edit)`, `call_action::<MarkAsShipped>()`. Show informative closure arguments such as `|order: &Order| order.status.is_open()`. Propagate application errors with `?`; reserve `unwrap`/`expect` for tests. Use async only for async APIs and never await builders.

Follow rustfmt and fit samples within 90 columns. Comments explain non-obvious reasons. Use only a few Shiki attention marks per page. For Rust/frontend pairs, define Rust props first and then TSX in separate titled blocks. Tabs present alternatives such as engines or operating systems, and served Markdown labels each block. Follow visible behavior with a live preview or light/dark interaction screenshots; show test output when it teaches a readable outcome.

Write developer to developer in second person, present tense, active voice and contractions. Describe the panel user and their result with exact APIs, messages, units and limits. Use one idea per sentence and one subject per paragraph. Replace adjectives and unsupported claims with evidence; state limits and places where Filament leads.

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
| “out of the box”, “under the hood”, “magic” | Conceals behavior | “with no code of yours”, “Halogen runs…” |
| now, new, no longer, previously, currently, at the moment, coming soon, planned, “Update:” | History or availability | The current behavior |
| Exclamation marks, emojis, jokes | Distraction | Omit |
| “click here”, “this link” | Unsearchable destination | The destination title |

Read the opening screen aloud and rewrite a launch-post opening before handing it off.

### Words the docs test rejects

Keep this heading and its following `text` fence in this exact format, one entry per line: `rust/halogen/tests/docs.rs` parses them. It matches whole words/phrases case-insensitively in body prose, title, description and preview alt text. Body code spans, fence contents, link targets, HTML comments and other metadata are excluded. The list is the strict subset with no useful prose use here.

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

Use Filament 6 shared names in Rust form, excluding deprecated names: Panel, Resource, Page, Cluster, Field, Column, Filter, Action, Bulk action, Infolist, Entry, Widget, Relation manager, Render hook, Plugin, Theme, Tenant, Global search, Simple resource and Nested resource. Constructors use `new`, and `with_` starts only a constructor. Options are snake_case and actions are types. Predicates start with `is_`, `has_`, `can_` or `should_`, and opt-outs with `without_`.

A setter's suffix names what it takes: `hidden_on(Operation::Edit)` an operation, `visible_when(..)` an expression, `default_with(|order: &Order| ..)` a closure, `visible_for(..)` a policy's ability and `visible_from(ContainerSize::Md)` a container size. Lifecycle hooks start with `on_`, `before_` or `after_`, as `after_state_updated` does. Laravel's validation names, such as `required_with`, keep Laravel's meaning. The `halogen-components` skill's [vocabulary](../halogen-components/references/vocabulary.md) holds the whole grammar; a page names each option exactly as the builder spells it.

Qualify an option's first mention in code font (`TextInput::max_length`), then shorten to `max_length`. The type is `Select`; the concept is “a select” or “the field”. Define vocabulary in the glossary:

| Term | Meaning | Avoid |
|---|---|---|
| the schema | Versioned panel-to-renderer JSON | config, Filament schema |
| layout component | Section, Grid, Tabs and peers | schema component |
| schema page | Page composed in Rust | settings page as the category |
| custom page | Page drawn by your component | |
| renderer | Frontend drawing the schema | theme |
| asset module | Built JavaScript registering components | bundle, plugin JS |
| custom element | Standard web component, explained once | Repeated web component |
| boot check | Checks as the app starts | validation, startup check |
| policy, ability | Framework authorization types/methods | permissions except role rights |
| record, model | Row and its Rust type | entity, object |
| the user, the panel user | Person using the panel | admin except the role |
| you, your application | Developer and app | host |
| Laravel for Rust, `laravel-rust` | Framework and crate | Laravel alone, laravel-rust framework |

Match visible UI labels in bold (**Save**, **New product**, **Mark as shipped**) and keys as `Cmd+K` / `Ctrl+K`. Code-format commands, paths, types and values.

| Page | Target | Split when |
|---|---|---|
| Overview | 300–600 words plus links | Keep short |
| Tutorial chapter | 1,200–2,500 words | More than six steps |
| How-to | 400–1,500 words | Two independently searched tasks |
| Concept | 800–2,000 words | Two independent ideas |
| Component reference | Usually 800–3,000 words | Over 4,000: separate a variant |
| Lookup reference | What the list needs | Over 5,000: group into pages |
| Upgrade guide | What the release needs | Never |

Average under 20 words per sentence, at most five sentences per paragraph and a heading per 400 words. Coordinate splits with navigation and the outline.

## Site and agent contract

The site reads the latest release tag and `main`, serving `/docs/<section>/<page>` and `/docs/main/<section>/<page>`. Version switches preserve the page. Keep source plain Markdown without JSX; callouts/cards use directives and previews use fence attributes. GitHub readers must understand the source without the site chrome. A live preview shows the PNG poster for the reader's layout range in a box of its resting height, then swaps in the frame once the scene is at rest; served Markdown supplies both appearances in a `<picture>`.

Follow Fumadocs' LLM features: release `/llms.txt` and `/docs/main/llms.txt` use llmstxt.org format and page descriptions. Opening instructions tell agents to match their application's `Cargo.lock`, use the Filament name map rather than translate PHP method by method, consult docs.rs for signatures and append `.md` to page URLs. Supply `/llms-full.txt` and section equivalents. Pages support `<page>.md` and `Accept: text/markdown`, generated from processed Markdown rather than HTML. Served metadata opens with title, description, type, related, prerequisites and filament, followed by version/index; omit roadmap.

Exact API headings, searchable errors, visible first-sample imports, shared options stated once, alternative-only tabs, stable anchors and standalone descriptions serve both audiences. Keep the Filament map explicit.

Public signatures, bounds, generics, feature gates and applicable `# Panics`/`# Errors` belong in docs.rs. Its item summaries, short examples, module introductions and crate module map link the guide. The guide teaches user behavior, combinations, boot checks, policy behavior, tasks and troubleshooting with previews. End option sections at their docs.rs item, such as `https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_length`, and public builder rustdoc at its guide link. Short table types such as `impl Into<String>` belong in the guide; full bounds belong in docs.rs.

Check the maintained schema reference against the contract (`contract/v1`), the Rust types and the generated `packages/core/src/contract.gen.ts`, and the JavaScript reference against public package entries. Contract changes require whole-page rewrites of these references.
