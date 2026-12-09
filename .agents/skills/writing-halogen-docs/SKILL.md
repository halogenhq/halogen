---
name: writing-halogen-docs
description: Write Halogen documentation and its writing references as complete pages on every pass. Covers the approved outline, Shop samples and doctests, the samples' live previews and their scenes, front matter, navigation, templates, voice, links, reviews, code syncs and roadmap removal. Use for docs/, examples/shop/src/docs, the docs harness and this skill's references.
---

# Writing Halogen's docs

Write the guide in top-level `docs/`, beside the code it describes. The separate Fumadocs website at halogenhq.dev renders these pages for people and serves their Markdown and `llms.txt` for agents. Both audiences read the same documentation.

Use [outline.md](outline.md) to choose the page, its title, type, scope, order and research sources. Use [shop.md](shop.md) for the sample application's panel, models, columns, value types, policies, actions, widgets, logins and extension rules. This skill supplies the workflow, formats, templates, code conventions, previews, voice, checks and site contract.

## Every pass writes the whole page

Read the entire page and its sources before writing: public builders, handlers and tests for implemented behavior; phase specs and cited decisions for unbuilt APIs. Gather review findings and incoming changes, choose the template, and write from a blank file in that template's order. Preserve the useful meaning as one coherent account of the current state.

Apply this process to first drafts, reviews, code syncs, merge resolutions and removal of roadmap markings. `AGENTS.md` applies the same rule to skills, their writing references, READMEs, `SECURITY.md` and the bundled agent skill. Resolving conflict markers or correcting a few lines does not satisfy it.

Reviewers report findings for the writer to verify and fold into the next complete rewrite. Each later pass repeats the process. Do not insert a section, append a row or paragraph, or qualify an old sentence with a correction. Read the finished text for duplicated facts, sections outside the template's sequence, qualifications that should be one statement, and list or table entries in a different style.

Describe the page as if written for the first time. Keep history in git, `CHANGELOG.md` and upgrade guides. Exclude dated notes, “Update:” paragraphs and change descriptions using “now”, “new”, “no longer” or “previously”.

## Establish the facts and scope

Cover the whole roadmap in the present tense as available. For an unbuilt feature, take names, signatures, defaults, messages and limits from `roadmap/phases/*.md` and `roadmap/decisions.md`. Resolve an open point by reading the underlying code and cited decisions; do not invent an API. Keep availability and version labels out of the body. The hidden `roadmap` front matter records what the harness needs.

Verify implemented behavior against public code and tests. The outline's Source column preserves research provenance, including paths from the guide's Git history; the current `docs/` tree remains the documentation source. Verify external versions, APIs and features against primary sources under `AGENTS.md`. Locate the resolved Laravel for Rust docs with `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`.

Use Shop in `examples/shop`: products, categories, orders, order items, customers and users with `Role::Admin` or `Role::Staff`, plus the other models its guides need. Do not borrow The Forge's posts, meetups, venues or subscribers, or invent placeholder models such as `Foo`, `MyModel` and fictitious users. Extend Shop through [shop.md](shop.md) when data is missing. The tutorial begins with a fresh Laravel for Rust app and builds this store; its last chapter must agree with the finished application.

Follow the approved outline. Adding, moving or renaming a page requires the corresponding whole rewrite of the outline, explicit navigation and Shop sample attachment in the same change.

## Source files and front matter

Pages live at `docs/<section>/<slug>.md`. Sections are `getting-started`, `tutorial`, `core-concepts`, `resources`, `forms`, `tables`, `infolists`, `actions`, `dashboards-and-widgets`, `notifications`, `panels`, `users-and-access`, `realtime-and-collaboration`, `ai-and-apis`, `extending`, `testing`, `production`, `reference` and `project`. Use `index.md` only where the outline declares an opening page. Upgrade guides occupy `docs/project/upgrade/`.

Every outline page needs a body and complete front matter; empty stubs fail. Each folder's Fumadocs `meta.json` supplies its title and sidebar order:

```json
{"title": "Forms", "pages": ["index", "field-basics", "---Fields---", "text-input"]}
```

List each page stem and subfolder explicitly, with `---Label---` for the outline's bold subgroups. Do not use rest items (`...`), extracts or links. `docs/meta.json` orders the sections. Keep files, outline, navigation and Shop attachments aligned.

### Front matter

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

- `title` becomes the site's heading; begin the body without an H1. A reference uses the API name without backticks. Quote a title starting with `#` or `@`, or containing `: `.
- `description` is one standalone sentence of at most 25 words, required on every page. It becomes the search snippet, the `llms.txt` note and an agent's first summary.
- `type` is `tutorial`, `how-to`, `concept` or `reference`.
- `related` names three to five pages, most useful first, as paths under `docs/` without `.md`.
- `prerequisites` names the needed concept pages, rarely more than two.
- `filament` supplies the equivalent Filament 6 name where one exists. It, `related` and `prerequisites` accompany the Markdown for agents.
- `roadmap` names the phases behind a page's `rust,ignore` samples, as a one-line list such as `roadmap: [P55, P59]`. Use it only for unbuilt sample APIs.

These are the only keys; the docs test rejects any other. A live preview belongs to its sample's fence, not to the page. Write scalar keys on one line and `related` and `prerequisites` as block lists. The structural test reads front matter line by line.

### Samples that compile in Shop

Shop's library is `app`. Every page is attached through `pages!` in its section module under `examples/shop/src/docs/`, whose module name uses underscores:

```rust
TextInput = "docs/forms/text-input.md",
```

Add an attachment with any page beyond the outline. Samples are independent crates, so no block can rely on an earlier block's imports or declarations.

| Sample | Fence | Required setup |
|---|---|---|
| Application code | `rust,standalone_crate` | Hidden `# use app::*;` makes `crate::models::Product` resolve; hidden `# fn main() {}` is needed when the sample only declares items. |
| Test code | `rust,no_run,test_harness` | Import from `app::`, as a file under `tests/` would. |
| Deliberately rejected code | `rust,compile_fail,standalone_crate` | Obtain the quoted compiler error from a real compile. |
| Unbuilt API | `rust,ignore` | Match its phase spec and list that phase in `roadmap`. |

Title a file block with braces after the attributes: `rust,standalone_crate {title="src/admin/resources/products.rs"}` or `tsx {title="resources/js/components/rating-field.tsx"}`. The same block holds a sample's `preview`, described below: `{title="src/admin/resources/products.rs" preview="…"}`. rustdoc skips that attribute block. A bare `title="…"` silently removes a Rust sample from compilation, and so does a value holding a quote, escaped or not; the docs test rejects both, and any key other than `title` and `preview`. Give every fence a language, including `text` for output; rustdoc treats an unlabelled fence as Rust.

Hidden `# ` lines provide harness code such as `use app::*;` and `fn main() {}`. The site and served Markdown omit them. Keep imports and implementation that the reader must write visible. Shell, TOML, TSX, JSON and text are outside the compiler harness: verify them with their commands and tooling, and publish only command output you observed.

### Live previews under samples

A sample whose result is visible UI shows it live, right under its code. The site draws the sample's own component with the real React renderer and Halogen's default theme, light or dark as the reader's site is, and produces light and dark PNGs for Markdown, `llms.txt` and readers without JavaScript. The sample asks for it in its fence:

````md
```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An Order number input with a # prefix, holding 10263."}
````

Mark each sample whose option changes what the user sees: prefix and suffix, a placeholder on an empty value, helper text and hints, disabled and read-only states, inline labels, badges, colours, icons, formatting of money, dates and numbers, limits and wrapping, a search box, multiple values, layouts, sizes and descriptions. Leave unmarked what the eye can't see at rest: validation rules (a `required` asterisk or a character counter is visible), saving, trimming, authorization, server hooks and keyboard hints. Put no preview image or embed in the body; the attribute is the one way to show a live preview.

The alt text is one sentence, ending with a period, that describes the state the preview actually shows, with the sample record's real values and the labels as rendered: “A Featured column with a green check for the headphones and a red cross for the earbuds.” It holds no `"` or backslash, which would make rustdoc drop the sample, and none of the rejected words below. Write it from the rendered preview, and name only what a reader can see in it: a colour, a disabled state or an icon that the drawing doesn't show doesn't belong in the alt text.

#### What a preview draws

`examples/shop/build.rs` reads every page, counts its fenced code blocks from 1, and gives each previewed sample a scene named `<section>/<page>/<n>`, for the `n`th block: `forms/text-input/3`. It restores rustdoc's hidden lines (`# `, a lone `#`, and escaped `##`), parses the code with `syn` and generates modules in Cargo's `OUT_DIR`. The page's section picks what the scene draws:

| Section | Scene |
|---|---|
| `forms/` | The form on a Shop model's Edit page, with its first sample record and formatted field states; on a Create page with empty fields for a struct the sample declares with `derive(halogen::Input)` |
| `tables/` | The list page over the model's sample records |
| `infolists/` | The infolist on the View page of the model's first sample record |

The component comes from one of three shapes, so a sample needs no extra code to be previewed:

- a `#[halogen::resource]` impl with the section's builder, `form` or `infolist` (any resource for a list);
- a free builder function, shown or behind hidden lines: `fn form(form: Form<Product>) -> Form<Product>`, `fn table(table: Table<Order>) -> Table<Order>` or `fn infolist(infolist: Infolist<Order>) -> Infolist<Order>`;
- `fn main` with one statement, `let _ = <component>;` or `<component>;`, where the component is a field or layout component, a column or an entry.

A list's or an infolist's free function or component goes into a resource of its model with its Shop policy and empty other builders, so relationship columns and entries get the same relation names as in an application. The model of an expression is the path before the first column it names (`Product` in `IconColumn::new(Product::featured)`), so a column or an entry names its model's column first. A filter, a tab, an action, a policy or a panel isn't drawn by these scenes.

#### Sample records and limits

The `Sample` implementations in `examples/shop/tests/docs_previews.rs` supply a few records from Shop's seed in the shape the page receives. Extend that model's sample data when a real field, column or entry needs a value; don't add a column to a documentation sample to suit the preview. The scene test checks named components through layouts against the first record's top-level keys. A named container such as a repeater owns its nested values, so also inspect those values in the rendered result.

Relationship selections need `option_labels`, keyed by field path: `items.product_id` within a repeater, or `page.product.product_id` within a builder block. Supply the labels for the items' choices. Relationship and tree selects load the field's `options`, which the frame serves locally. A repeatable entry's items use the View page's entry states, `{ "values": …, "urls": {} }`.

A scene has no server or model instance. It shows the component at rest from its serialized schema and record values. Computed state such as `state`, `icon_using` or `default_with` doesn't run, and a `default` doesn't show on a model's Edit page; a sample whose option only those would show gets no preview. Visits are cancelled, and only selects' option requests have local answers: saves, live server hooks and other requests can't be shown, and neither can an open dropdown, a hovered tooltip or a validation message. Use a screenshot for such an interaction state. A scene also needs some text, because the renderer test waits for it, so a lone icon gets no preview. Form conditions evaluate against the fields in that form: `visible_when` on a column absent from the form hides the component as it does on Edit. A sample that can't show its option honestly stays unmarked; when the page needs a different sample to show it, that is a whole rewrite of the page.

Generate the committed scenes with:

```shell
cargo test -p halogen-shop --test docs_previews
```

The test calls each sample's builder and writes `examples/shop/previews/<section>/<page>/<n>.json`. It rewrites changed scenes, removes scenes whose samples lost their marker or moved, and fails that run so the diff is reviewed. Run it again after checking the files and include them with the page. `packages/react/src/previews.test.tsx` renders all committed scenes through the same `SceneView` that conformance uses; `packages/react/preview/` is the site's frame. The frontend and testing skills describe those halves.

### Structural checks, doctests and roadmap removal

Read `crates/halogen/tests/docs.rs` before changing the harness or any format it parses. Run the structural check and the affected doctests before a docs lane commits:

```shell
cargo test -p halogen --test docs
cargo test -p halogen-shop --doc
```

Filter doctests with `forms::` or `forms::TextInput` for a section or page. Changes that add, move or change a previewed sample also need the scene test and the renderer's preview test described above.

The structural check verifies:

- Each folder has a titled `meta.json`; pages and subfolders exist, are listed once, and entries are pages, folders or separators.
- Every page has a nonempty title, description and body and a recognized type, and no front-matter key outside the list above.
- A `preview` has nonempty alt text, sits on a compiled `rust,standalone_crate` sample of `forms/`, `tables/` or `infolists/`, and has its scene file under `examples/shop/previews/`.
- Relative links stay inside `docs/` and target existing files and anchors; absolute site paths are rejected. Images are outside this link check.
- Fences name languages; Rust attributes are rustdoc's, with `standalone_crate`, `test_harness` or `ignore`; an attribute block holds only `title` and `preview`, each once, in braces and without quotes inside.
- Every ignored Rust sample has a roadmap naming an unfinished phase in the Phases table of `roadmap/README.md`. Unknown phase IDs and roadmaps whose phases are all done fail.
- Prose, the front-matter title and description, and the previews' alt text contain none of the rejected words below.
- Every page is attached to Shop, checked README links resolve, and placed rows of The Forge's coverage map link to documentation.

Attachment is a structural check; Shop doctests perform compilation. When a phase ships, read its implementation and affected pages and rewrite each page whole in that change. Compile the applicable ignored samples, remove completed phase IDs, and remove `roadmap` when none remain. Do not do this as a fence or front-matter patch.

### Links and anchors

Use relative page paths with `.md`, such as `[Validate input](../forms/validation.md#text-rules)` and `[trim](#trim)`. They work on GitHub and in editors and are resolved by Fumadocs' `createRelativeLink` on the site. Do not use `/docs/forms/validation` in source.

Anchors follow GitHub: lowercase, remove punctuation, replace spaces with hyphens, and suffix repeated headings with `-1`, `-2` and so on. `### \`max_length\`` maps to `#max_length`; `## Select::relationship` maps to `#selectrelationship`. Keep an anchor already linked elsewhere with a custom ID when renaming its heading: `## Export some columns [#export-only-some-columns]`.

Use absolute URLs beyond `docs/`: repository code at `https://github.com/halogenhq/halogen/blob/main/…`, Rust items at `https://docs.rs/halogen/latest/halogen/…`, and versioned framework pages at `https://laravel.com/rust/docs/0.x/….md`. Filament 6.x links belong in comparison text only.

Link the first mention of a concept, page or API with its title or API name, preferably to a useful deep anchor. Avoid “here” and “this page”. How-tos link their APIs' references; references link the main how-to and testing guide; every page links its underlying concept. “See also” contains three to five type-labelled links such as “Reference: `ExportBulkAction`”, “Concept: Authorization” and “Testing: Test exports and imports”, excluding links already on the first screen.

## Templates

Keep each template's sequence. Explain what the user sees or gets, show the minimum code, state authorization, validation and logging guarantees including compiler and boot rejections, cover denial, errors and scale, then point to the next useful page. Scale the detail to the page.

For example, describe choosing a product category from a searchable list before showing `Select::relationship(Product::category_id, Category::name).searchable()`. Follow it with the verified resource scope, validation and search limit, and link the relationship-select task for detail.

### Tutorial chapter

```text
<one paragraph: what this adds to Shop and the end result>
<screenshot of that end state>

## Before you start
<one line: the preceding chapter and its code>
## <Step named by its outcome>
<one or two sentences>
<whole file or function that changes, with file title>
<screenshot, observed output or passing test>
<repeat for three to six steps>
## What you built
<three to five bullets naming what the reader did>
## Next
<one link to the next chapter>
```

Name outcomes, such as “The list shows the pending orders first”, and end each step visibly. Link explanations to concepts (“Why a policy runs on every read is in Authorization”) rather than explaining them in the chapter. Show complete files or functions and mark changed lines with Shiki's `// [!code ++]`, which remains a Rust comment. Compile chapters against Shop and match the last chapter to the application. Use a callout only for a step that can go wrong, such as a destructive migration.

### How-to guide

```text
<one sentence: the result and who needs it>
<optional screenshot>

Before you start: <one line linking required setup or concept>

## <First imperative step>
<minimum working code, with file title>
<one to three sentences: behavior and result>
## <Variation or next step>
<sections for actual reader needs>
## Troubleshooting
<optional H3 symptoms, each with cause and fix>
## See also
<three to five links labelled by type>
```

“Export the records a list shows to CSV or Excel, from the list or from a selection” is an opening result. Make the first block pasteable with visible imports. Later chains need prose locating them, such as “in the resource's `table`”. Use task headings that stand alone as links, such as “Export only some columns”. State what is checked and when, with exact boot errors. Limit “Coming from Filament” to one callout about a misleading habit.

### Concept

```text
<one paragraph: the subject and why it matters>

## <Idea>
<three to six sections, one idea each, with noun-phrase headings>
## Why it works this way
<choice, alternatives, Filament's approach and Halogen's reason>
## See also
<applying how-tos and named references>
```

Titles imply “About”: “Authorization”, “The schema”, “The life of a write”. State the idea in prose; code only illustrates it. Opinions and trade-offs belong here. Use at most one diagram, with a text source in the repository and equivalent steps or a table in Markdown.

An overview concept `index.md` stays under 600 words: purpose, one picture, one minimum example, the mental model in a few paragraphs, then every section page grouped under “Guides” and “Reference”. The tutorial introduction and upgrade index retain their declared tutorial and how-to types.

### Component reference

Use for fields, columns, entries, filters, layout components and widget kinds:

```text
<one sentence defining the component>

## Usage
<smallest sample in context, e.g. the resource's form, with file title and preview>
**Binds to:** <column types for fields, columns, entries and filters>
**Compiles only on:** <bounds; exact compiler error in a collapsed block>
## Options
| Method | Takes | Does |
<complete table, each method linked to its section>
<one link to shared family options>
## <Topic group>
### `method_name`
<one or two sentences: behavior and visible result>
<minimum builder chain, with a preview when its result is visible>
<constraints and boot rejections>
<docs.rs item link>
<repeat methods in topic groups>
## Testing
<one paragraph and sample linked to the testing guide>
## Troubleshooting
<optional>
## See also
```

For example: “`Select` is a field that picks one value, or several, from a list of options.” Use exact method names in code-font headings and a section for each method in the table. A variant constructor gets an H2 such as `## Select::relationship` or its own page. Put `without_trim` beside the option it disables.

A closure's table entry shows its argument type (`Fn(&Order) -> bool`) and its sample uses typed arguments. Shared options live once on the family's basics page. The Usage sample and each option sample with a visible result carry a live preview with state-specific alt text; use screenshots for interaction states a preview can't show.

### Lookup reference

For commands, configuration, events, boot errors and routes:

```text
<one sentence>
| Name | … | Description |
<one table for short entries>
## `make:halogen-resource`
<one section per entry needing detail>
<shell synopsis>
<flags table>
<example and observed output>
```

Give each boot or compiler error a short-named section. Quote its exact message in a code block, explain its cause in one sentence and show the fix as code, so searching the error reaches the remedy.

### Upgrade guide

```text
Estimated time: <minutes for Shop and what lengthens the work>.

## High impact
<linked changes>
## Medium impact
<linked changes>
## Low impact
<linked changes>
## <Change>
**Likelihood of impact:** High
**You're affected if:** <feature used>
**How you'll notice:** <verbatim compiler or boot error>
**What to do:** <before and after code>
```

Before 1.0 most breaking changes appear at compile time; quote those errors for search.

### Callouts

Use plain Markdown Fumadocs admonition directives:

```md
:::note
A fact the reader would miss and regret.
:::

:::warning
Data loss, a security consequence, or a step that fails silently.
:::

:::note[Coming from Filament]
An action takes an input struct that derives `halogen::Input`.
:::
```

| Callout | Purpose | Limit |
|---|---|---|
| `:::note` | A consequential fact | Two per page |
| `:::warning` | Data loss, security or silent failure | Only when true |
| `:::note[Coming from Filament]` | A misleading Filament habit | One per page |

Put useful advice in the prose. Do not use tips, infos or “good to know” callouts.

## Code conventions

- Compile all Rust samples in Shop, except spec-backed ignored APIs with a valid roadmap. Deliberate rejections use `compile_fail`; the site labels them “Doesn't compile”.
- Give file blocks app-root paths: `src/admin/resources/products.rs`, `src/models/order.rs`, `src/admin/actions/mark_as_shipped.rs`, `tests/smoke.rs`, `resources/js/components/rating-field.tsx`. Shell commands have neither titles nor `$` prompts; output is a separate block.
- Use Shop's names and add missing data models, columns or enums before using them.
- Show imports in the first sample and locate subsequent chains in prose. Include a signature when it teaches the type, such as `fn form(form: Form<Product>) -> Form<Product>`.
- Limit Shiki marks (`// [!code ++]`, `// [!code highlight]`) to a few per page where attention needs directing; agents also read them.
- Use typed columns, constructors and actions: `TextInput::new(Product::name)`, `hidden_on(Operation::Edit)`, `call_action::<MarkAsShipped>()`, never string columns or `make`.
- Show informative closure types, such as `|order: &Order| order.status.is_open()`. Avoid abbreviated names and inference that hides the lesson.
- Propagate application errors with `?`. Use `unwrap` and `expect` only in tests, where failure fails the test.
- Use async only for async APIs, and never await a builder.
- Follow rustfmt and keep samples within 90 columns for the site's content width. Comments explain non-obvious reasons rather than narrate code.
- For Rust and frontend pairs, define props in Rust first and then TSX, in separate titled blocks in writing order. Apply this to components, pages, themes, plugins and renderers. Tabs hold alternatives such as engines or operating systems; served Markdown labels each tab's block.
- Follow visible behavior with the sample's live preview, or a screenshot in light and dark for an interaction state. Show test output when it teaches something, such as a readable failure.

## Voice and terms

Write developer to developer: second person, present tense, active voice and contractions. Describe the panel and what users see. Prefer exact APIs, messages, units and measurements to adjectives; remove claims without evidence. Keep one idea per sentence and one subject per paragraph. Describe the current state, roadmap features included, with real limits and the places where Filament leads.

### Words and tells to avoid

| Avoid | Reason | Write instead |
|---|---|---|
| simply, just, easy, easily, quickly, effortless, straightforward | Judges effort | Delete |
| powerful, seamless, robust, flexible, blazing, cutting-edge, game-changing, supercharge, unlock, elevate, leverage, utilize, empower | No concrete claim | A measured fact, e.g. response time at a stated list size |
| please, please note, note that, it's worth noting, keep in mind | Filler | State the fact |
| “Let's”, “we'll”, “In this guide, we will explore” | Delays the subject | Lead with the result |
| “It's not just X, it's Y”; “Whether you're X or Y”; “From X to Y” | Marketing rhythm | One plain claim |
| delve, crucial, vital, essential, comprehensive, ensure (as filler), landscape, realm | Vague emphasis | Concrete verbs |
| Habitual adjective triplets, three-part lists, em-dash chains, rhetorical questions, repeating closing summaries | Formulaic | The length and structure the content needs; stop at its end |
| “out of the box”, “under the hood”, “magic” | Conceals behavior | “with no code of yours”, “Halogen runs…” |
| now, new, no longer, previously, currently, at the moment, coming soon, planned, “Update:” | History or availability | The current behavior |
| Exclamation marks, emojis, jokes | Distraction | Omit |
| “click here”, “this link” | Unsearchable destination | The page title |

Read the opening screen aloud. Rewrite a launch-post opening before handing it off.

### Words the docs test rejects

Keep this exact heading and the following `text` fence, with one entry per line: `crates/halogen/tests/docs.rs` parses them. The test matches whole words and phrases case-insensitively in body prose, the title, the description and the fences' preview alt text. It omits body code spans, the code inside fences, link targets and HTML comments; other front-matter keys are not scanned. These entries are the style rules' strict subset with no useful prose use here.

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

### Names

Use Filament 6 shared names in Rust form: Panel, Resource, Page, Cluster, Field, Column, Filter, Action, Bulk action, Infolist, Entry, Widget, Relation manager, Render hook, Plugin, Theme, Tenant, Global search, Simple resource and Nested resource. Exclude deprecated names. Constructors are `new`, options are snake_case, actions are types, predicates start with `is_`, `has_`, `can_` or `should_`, and opt-outs with `without_`.

Qualify the first prose mention of an option in code font (`TextInput::max_length`); then use `max_length`. Name the type `Select` and the concept “a select” or “the field”. Define terms once in the glossary:

| Term | Meaning | Avoid |
|---|---|---|
| the schema | Versioned JSON from panel to renderer | “the config”, “the JSON”, “Filament schema” |
| layout component | `Section`, `Grid`, `Tabs` and peers | “schema component”, Filament's term |
| schema page | Page composed in Rust from fields, tables and widgets | “settings page”, only one use |
| custom page | Page drawn by your component | |
| renderer | Frontend drawing the schema, e.g. `halogen-react` | “the frontend”, “the theme” |
| asset module | Built JavaScript module registering components | “bundle”, “plugin JS” |
| custom element | Standard web component every renderer hosts | Repeating “web component”; explain once |
| boot check | Checks when the app starts | “validation”, “startup check” |
| policy, ability | Framework authorization types and methods | “permissions”, except role-based rights in prose |
| record, model | A row and its Rust type | “entity”, “object” |
| the user, the panel user | Person using the panel | “the admin”, except the Admin role |
| you, your application | Developer and app | Internal “the host” |
| Laravel for Rust, `laravel-rust` | Framework and crate | “Laravel” alone, “laravel-rust framework” |

Match UI labels exactly in bold, including capitalization: **Save**, **New product**, **Mark as shipped**. Keys are `Cmd+K` / `Ctrl+K`. Code-format paths, commands, types and values.

### Length targets

| Page | Target | Split threshold |
|---|---|---|
| Overview | 300–600 words plus links | Keep short |
| Tutorial chapter | 1,200–2,500 words | More than six steps |
| How-to | 400–1,500 words | Two separately searched tasks |
| Concept | 800–2,000 words | Two independent ideas |
| Component reference | Usually 800–3,000 words, by option count | Over 4,000: separate a variant, e.g. relationship selects |
| Lookup reference | The list's required length | Over 5,000: split by group |
| Upgrade guide | The release's required length | Never |

Average under 20 words per sentence, at most five sentences per paragraph, and at least one heading per 400 words. Coordinate any split with outline and navigation.

## Site, agents and generated reference

### One source and its presentation

The site consumes `docs/` from the latest release tag and `main`, at `/docs/<section>/<page>` and `/docs/main/<section>/<page>`. Switching versions preserves the page. People, agents and tests share the source.

Keep Markdown plain, with no JSX. Callouts and cards are admonitions or directives, and previews are fence attributes that the site resolves. Source on GitHub must make sense by itself; site navigation and search surround the same prose. The site draws each live preview under its sample with the frame and the committed scenes above, showing the light or dark PNG until the frame has drawn, and the served Markdown places both PNGs there in a `<picture>`.

### Agent endpoints

Follow Fumadocs' documented LLM features:

- `/llms.txt` for the release and `/docs/main/llms.txt` for `main`, in llmstxt.org format. Opening instructions tell agents to match `Cargo.lock`, use the Filament map rather than translate PHP method by method, consult docs.rs for signatures, and append `.md` to page URLs. A page's note is its description.
- `/llms-full.txt` and section equivalents let an agent load Forms without Production.
- Every page has `<page>.md` and `Accept: text/markdown` on its URL, produced from processed source, not HTML conversion.
- Served Markdown opens with `title`, `description`, `type`, `related`, `prerequisites` and `filament`, followed by version and index. Do not render `roadmap`.

Exact API headings, verbatim searchable errors, visible first-sample imports, shared options stated once, alternative-only tabs, stable anchors and standalone descriptions help both audiences. Keep the Filament map as an explicit name-mapping page.

### Guide and docs.rs

| docs.rs | Guide |
|---|---|
| Every public signature, bound, generic and feature gate | Behavior for the panel user, with preview |
| One-line item summaries and short direct examples | Uses, combinations, boot checks and policy behavior |
| Module introduction and guide link | Tasks, concepts and tutorials |
| Applicable `# Panics` and `# Errors` | Symptom-based troubleshooting |

End each option's reference section with its docs.rs item, e.g. `https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_length`. End a public builder's rustdoc with its guide link and give the crate root a linked guide module map. Option tables show short types such as `impl Into<String>` and `Fn(&Order) -> bool`; full bounds belong in docs.rs.

Verify the schema reference against `halogen-schema` and generated `packages/core/src/schema.gen.ts`, and the JavaScript reference against public package entries. They are maintained Markdown pages, not generated tables, and changes to their contracts require complete rewrites.
