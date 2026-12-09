---
name: writing-halogen-docs
description: Write and rewrite Halogen documentation as whole pages, including every review, code sync, merge resolution and roadmap removal. Covers docs/ structure, templates, voice, links, Rust samples compiled in examples/shop, the docs harness and extensions to Shop. Use for docs/ pages, examples/shop/src/docs, crates/halogen/tests/docs.rs and this skill's writing references.
---

# Writing Halogen's docs

Halogen's documentation lives in top-level `docs/`, versioned with the code. People and coding agents read the same pages. The Fumadocs site at halogenhq.dev lives in a separate repository and renders that source; its Markdown and `llms.txt` serve agents without a second set of documentation.

Read [outline.md](outline.md) for the approved pages, their order, titles, types, purposes and research sources. Read [shop.md](shop.md) for the app that supplies the samples: its panel, models, columns, value types, policies, actions, widgets, logins and extension rules. This file defines the writing workflow, file formats, harness, templates, code conventions, voice and site contract.

## Write a page whole on every pass

Every change to a page is a complete rewrite. This applies when the page is first written, when a review finds something wrong, when its code changes, when a merge conflicts on it, and when a feature ships and its roadmap marking comes off. It also applies to these skill files, READMEs, `SECURITY.md` and the bundled agent skill, as `AGENTS.md` requires.

For each pass, read the entire page and the code it documents, including the builders, handlers and tests. For an unbuilt API, read its phase spec and the decisions it cites. Choose the page's template, gather the facts and findings, then write the file again from a blank file, top to bottom in the template's order, as one voice. Preserve useful content and incoming changes by meaning, rather than carrying old sentences around a correction. A merge resolution follows this same process; removing conflict markers is not a rewrite.

A reviewer reports findings and does not edit the page. The writer checks those findings against the sources and folds them into a complete rewrite. A later review or code sync starts this process again.

Editing lines in place, inserting a section or appending a table row is a patch. Redo a patch as a whole rewrite. Read the result for these signs:

- A sentence qualifies the sentence before it instead of stating the complete fact once.
- A section sits outside the template's order.
- A fact appears twice.
- A list or table ends with an item in a different style from the rest.

The finished page describes the current state as if written for the first time. Keep history in git, `CHANGELOG.md` and the upgrade guides. Do not add dated notes, appended explanations or “Update:” paragraphs, or use “now”, “new”, “no longer” or “previously” to describe a change.

## Sources and scope

Document the whole roadmap as available. Describe every feature in the present tense, including features whose implementation waits on a phase. For those features, follow `roadmap/phases/*.md` and `roadmap/decisions.md` exactly for names, signatures, defaults, messages and limits. If a spec leaves something open, read the code it builds on and the cited decisions; do not invent an API. Keep availability and version marks out of the prose. The only roadmap marking is the hidden `roadmap` front matter used by the harness.

For shipped behavior, verify the public API in the builders, handlers and tests. `docs/` is the documentation source; the outline's Source column preserves research provenance, including paths from the guide's Git history. Verify external versions, APIs and features against primary sources as `AGENTS.md` requires. Use the resolved Laravel for Rust documentation located by `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`.

Samples use Shop, the store in `examples/shop`: products, categories, orders, order items, customers and users with `Role::Admin` or `Role::Staff`. Use its other models where the guide needs them. Never use The Forge's posts, meetups, venues or subscribers, or placeholders such as `Foo`, `MyModel` and invented users. Extend Shop under [shop.md](shop.md) when a sample needs data it lacks.

The tutorial starts with a fresh Laravel for Rust app and builds Shop. Its final chapter ends at the app's finished state, with code that agrees with `examples/shop`.

Follow the outline rather than another framework's guide. Do not invent, move or rename a page independently of it. A page beyond the approved outline requires a coherent rewrite of the outline, its folder's navigation and its sample attachment in the same change.

## Files and navigation

The sections are `getting-started`, `tutorial`, `core-concepts`, `resources`, `forms`, `tables`, `infolists`, `actions`, `dashboards-and-widgets`, `notifications`, `panels`, `users-and-access`, `realtime-and-collaboration`, `ai-and-apis`, `extending`, `testing`, `production`, `reference` and `project`. Files are `docs/<section>/<slug>.md`. An opening page, where the outline has one, is `index.md`. The nested folder is `docs/project/upgrade/`.

Every outline page exists and has a body and complete front matter. Empty stubs do not pass the docs test.

Each folder has a Fumadocs `meta.json` with a title and an explicit sidebar order:

```json
{"title": "Forms", "pages": ["index", "field-basics", "---Fields---", "text-input"]}
```

List every page by its file stem and every subfolder by name. Use `---Label---` separators for the outline's bold subgroups. Do not use rest items (`...`), extracts or links. `docs/meta.json` orders the sections. Keep the outline, files, navigation and Shop attachments in agreement.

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

- `title` supplies the site's heading. Start the body below it, without an H1. Reference titles use the API name without backticks. Quote titles beginning with `#` or `@`, or containing `: `.
- `description` is required on every page: one sentence, at most 25 words, understandable alone. It supplies the search snippet, `llms.txt` note and the summary an agent reads first.
- `type` is `tutorial`, `how-to`, `concept` or `reference`.
- `related` lists three to five useful pages, most useful first, as paths under `docs/` without `.md`.
- `prerequisites` lists the concept pages needed to read this page, rarely more than two.
- `filament` names the equivalent Filament 6 concept when there is one. It, `related` and `prerequisites` accompany the Markdown served to agents.
- `roadmap` belongs only on a page with samples of unbuilt APIs. Use a one-line list such as `roadmap: [P55, P59]` for the phases its `rust,ignore` samples wait on.

Write scalar keys on one line and `related` and `prerequisites` as block lists. The test parses `title`, `description`, `type` and `roadmap` line by line.

### Compiling samples in Shop

Every page is attached to Shop's library crate, `app`. Each section's module in `examples/shop/src/docs/`, with underscores in its name, lists pages through `pages!`:

```rust
TextInput = "docs/forms/text-input.md",
```

Attach a page added beyond the outline in the same change. Each sample compiles as its own crate, so application paths resolve independently of other samples.

| Sample | Fence | Shape |
|---|---|---|
| Application code | `rust,standalone_crate` | Begin with hidden `# use app::*;` so `crate::models::Product` resolves; add hidden `# fn main() {}` when the sample only declares items. |
| A test | `rust,no_run,test_harness` | Import from `app::`, as in a file under `tests/`. |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` | Obtain the error quoted on the page from a real compile. |
| An unbuilt API | `rust,ignore` | Follow the phase spec exactly and name its phase in the page's `roadmap`. |

Put a file title in braces after the fence attributes: `rust,standalone_crate {title="src/admin/resources/products.rs"}`. Apply the same syntax to other languages, such as `tsx {title="resources/js/components/rating-field.tsx"}`. rustdoc treats the braces as an attribute block and skips the title. A bare `title="…"` makes rustdoc silently drop a Rust sample; the docs test rejects it. Give every fence a language, including `text` for output, because rustdoc treats an unlabelled fence as Rust.

Hidden `# ` lines supply the sample harness, such as `use app::*;` and `fn main() {}`. The site and served Markdown hide them. Show the imports and code the reader has to write; do not hide part of the implementation.

Shell, TOML, TSX, JSON and text blocks do not compile in this harness. Verify them by running the relevant commands and tooling. Published command output must be output you observed.

### Checks and roadmap removal

Read `crates/halogen/tests/docs.rs` when changing the harness or this skill's parsed formats. Run:

```shell
cargo test -p halogen --test docs
cargo test -p halogen-shop --doc
```

For a section or page, filter the second command with `forms::` or `forms::TextInput`. Both the structural check and the affected doctests pass before a docs lane commits.

The docs test checks these properties:

- Each folder has a titled `meta.json`; its pages and subfolders exist, are explicitly listed once, and its entries are pages, folders or separators.
- Every page has a nonempty `title`, `description` and body, and a valid `type`.
- Relative page links resolve within `docs/`, with anchors that exist. Page links cannot be absolute site paths. Images are excluded from this link check.
- Fences name a language; Rust samples use recognized rustdoc attributes and carry `standalone_crate`, `test_harness` or `ignore`. File titles use braces.
- An ignored Rust sample has a `roadmap` naming at least one phase that is not `done` in the Phases table of `roadmap/README.md`. Unknown IDs fail, as does a roadmap whose phases are all done.
- Page prose, titles and descriptions contain none of the parsed rejected words below.
- Every page is attached in `examples/shop/src/docs/`.
- The checked READMEs' links resolve, and placed rows of The Forge's coverage map link to documentation.

The structural test checks attachment, not compilation; Shop's doctests compile the samples. When a phase ships, read each affected page and the implementation, then rewrite the whole page in that phase's change. Convert its applicable ignored samples into compiled samples and remove the completed phase from `roadmap`. Remove the key when no phase remains. Do not perform this as a fence or front-matter patch.

### Links and anchors

Link between pages with relative file paths including `.md`: `[Validate input](../forms/validation.md#text-rules)` or `[trim](#trim)`. These work on GitHub and in editors; the site resolves them with Fumadocs' `createRelativeLink`. Do not write site paths such as `/docs/forms/validation`.

Use GitHub anchors: lowercase headings, punctuation removed, spaces replaced by hyphens, repeats suffixed `-1`, `-2` and so on. `### \`max_length\`` becomes `#max_length`; `## Select::relationship` becomes `#selectrelationship`. Preserve an anchor that existing links target when rewriting its heading, with a custom ID such as `## Export some columns [#export-only-some-columns]`.

Links out of `docs/` use absolute URLs. Repository code uses `https://github.com/halogenhq/halogen/blob/main/…`; Rust items use `https://docs.rs/halogen/latest/halogen/…`; Laravel for Rust uses versioned pages such as `https://laravel.com/rust/docs/0.x/….md`. Link Filament 6.x documentation only from comparison text.

Link the first mention of a concept, page or API, using its title or API name as the label. Prefer a useful deep anchor. Never label a link “here” or “this page”. A how-to links to the references for the APIs it uses; a reference links to its main how-to and testing guide; every page links to its underlying concept. “See also” has three to five links labelled by type, such as “Reference: `ExportBulkAction`”, “Concept: Authorization” and “Testing: Test exports and imports”. Do not repeat links from the first screen there.

## Page templates

Use the template's sequence on every rewrite. Within it, describe a feature in this order, scaled to the page: what the panel user sees or gets; the minimal code; the authorization, validation and logging guarantees, including compiler and boot rejections; limits and behavior on denial, error or scale; where to go next.

For example, explain that the user picks a product's category from a searchable list, show `Select::relationship(Product::category_id, Category::name).searchable()`, then describe the resource scope, validation and server search limit verified in code. Link to relationship selects for the full task.

### Tutorial chapter

```text
<one paragraph: what the chapter adds to Shop and its end result>
<screenshot of the chapter's end state>

## Before you start
<one line: the preceding chapter and the code it ends with>
## <Step as an outcome>
<one or two sentences>
<code with a file title: the whole file or function that changes>
<visible result: screenshot, terminal output or passing test>
<repeat for three to six steps>
## What you built
<three to five bullets naming things the reader did>
## Next
<one link to the following chapter>
```

Name steps by outcomes, such as “The list shows the pending orders first”, and end each with something visible. Link explanations to concepts: “Why a policy runs on every read is in Authorization.” Keep explanation out of the chapter itself. Show complete files or functions; mark changed lines with `// [!code ++]`, Shiki notation that remains a Rust comment. Compile each chapter's samples against Shop and keep the last chapter's code in agreement with the app. Use no callouts except a warning about a step that can go wrong, such as a destructive migration.

### How-to guide

```text
<one sentence: the result and who needs it>
<optional screenshot of the result>

Before you start: <one line linking the concept or setup required>

## <First step, imperative>
<minimal working code, with its file title>
<one to three sentences: behavior and visible result>
## <Variation or next step>
<as many sections as the task needs, each a real reader need>
## Troubleshooting
<optional: each H3 names a symptom, followed by cause and fix>
## See also
<three to five links, labelled by type>
```

An opening sentence can be “Export the records a list shows to CSV or Excel, from the list or from a selection.” The first code block works when pasted, with visible imports. Later blocks may show a builder chain if the prose says where it belongs, such as “in the resource's `table`”. Use imperative task headings, such as “Export only some columns”; each H2 must make sense when linked on its own. State what is checked and when, including the exact boot error for a rejected configuration. Use at most one “Coming from Filament” callout, where a Filament habit would mislead.

### Concept

```text
<one paragraph: the subject and why it matters to the reader>

## <Idea>
<three to six sections, each one idea with a noun-phrase heading>
## Why it works this way
<design choice, alternatives, Filament's approach and why Halogen differs>
## See also
<how-to guides that apply the idea and references it names>
```

Titles take an implicit “About”: “Authorization”, “The schema”, “The life of a write”. Code illustrates the idea; it cannot be the only statement of it. Use at most one diagram, from a text source in the repository, with the same content expressed as steps or a table in Markdown. Put opinions and trade-offs in concepts.

An overview concept `index.md` is under 600 words: the area's purpose, one picture, one minimal example, the mental model in a few paragraphs, then links to every page in the section grouped as “Guides” and “Reference”. The tutorial introduction and upgrade index follow their declared tutorial and how-to types.

### Component reference

Use this template for fields, columns, entries, filters, layout components and widget kinds.

```text
<one sentence defining the component>
<preview in light and dark>

## Usage
<smallest sample in context, such as the resource's form, with a file title>
**Binds to:** <column types, for fields, columns, entries and filters>
**Compiles only on:** <constraints; exact compiler error in a collapsed block>
## Options
| Method | Takes | Does |
<complete table: each method links to its section>
<one link to the family's shared options, without repeating their table>
## <Topic group>
### `method_name`
<one or two sentences: behavior and visible result>
<smallest builder chain demonstrating the method>
<constraints, including boot rejections>
<docs.rs item link>
<repeat methods within their topic groups>
## Testing
<one paragraph and one sample, linked to the testing guide>
## Troubleshooting
<optional>
## See also
```

An opening sentence can be “`Select` is a field that picks one value, or several, from a list of options.” Name method headings exactly, in code font: `### \`searchable\``. Give a variant constructor an H2 such as `## Select::relationship`, or its own page. Every option in the table has a method section, and method headings name the API exactly. Put opt-outs such as `without_trim` beside their corresponding options.

Show closure argument types in the table, such as `Fn(&Order) -> bool`, and typed arguments in the sample. Keep shared options on the family's basics page and link once. Generate previews with the real renderer in light and dark, with alt text describing the state shown.

### Lookup reference

For commands, configuration, events, boot errors and routes:

```text
<one sentence>
| Name | … | Description |
<one table when entries are short>
## `make:halogen-resource`
<one section per entry needing more detail>
<shell synopsis>
<flags table>
<example and observed output>
```

Give each boot or compiler error its own section under a short name. Quote the message verbatim in a code block, state the cause in one sentence and show the fix as code. A reader searching the error must land on its remedy.

### Upgrade guide

```text
Estimated time: <minutes for Shop and what makes an application take longer>.

## High impact
<linked list of changes>
## Medium impact
<linked list of changes>
## Low impact
<linked list of changes>
## <Change>
**Likelihood of impact:** High
**You're affected if:** <feature used>
**How you'll notice:** <verbatim compiler or boot error>
**What to do:** <before and after code>
```

Before 1.0, most breaking changes surface as compile errors. Quote them so a search leads to the fix.

### Callouts

Use Fumadocs admonition directives, keeping the source plain Markdown:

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

| Callout | Use | Limit |
|---|---|---|
| `:::note` | A consequential fact, rather than an aside | Two per page |
| `:::warning` | Data loss, security consequences or silent failures | Only when true |
| `:::note[Coming from Filament]` | A Filament habit that misleads in Halogen | One per page |

Do not use tips, infos or “good to know” callouts. Put useful advice in the text.

## Code conventions

- Compile every Rust sample as a Shop doctest, except spec-backed `rust,ignore` samples with a valid roadmap. Use `compile_fail` for deliberate compiler rejections; the site labels these “Doesn't compile”.
- Title blocks that belong in files with paths from the app root: `src/admin/resources/products.rs`, `src/models/order.rs`, `src/admin/actions/mark_as_shipped.rs`, `tests/smoke.rs`, `resources/js/components/rating-field.tsx`. Shell commands have no title or `$` prompt. Show output separately.
- Use Shop's names. Add missing models, columns or enums to Shop before using them in samples.
- Show imports in the first sample. Later chains need prose identifying their location. Show the enclosing signature when it teaches something, such as `fn form(form: Form<Product>) -> Form<Product>`.
- Use Shiki marks such as `// [!code ++]` and `// [!code highlight]` only to direct attention to a change, a few per page at most. Agents read the comments too.
- Write the typed API: `TextInput::new(Product::name)`, `hidden_on(Operation::Edit)`, `call_action::<MarkAsShipped>()`. Do not replace typed columns with strings or constructors with `make`.
- Type closure arguments where they teach the reader: `|order: &Order| order.status.is_open()`. Avoid abbreviated arguments and inference that conceals the type.
- Propagate application errors with `?`. Reserve `unwrap` and `expect` for tests, where a failure is the test's failure.
- Use `async` only for async APIs; never await a builder.
- Follow rustfmt style and keep samples within 90 columns so they fit the site's content column.
- Comment only on a non-obvious reason, rather than narrating the code.
- For features with Rust and frontend halves, show Rust first to define the props, followed by TSX, in separate titled blocks in writing order. This includes custom components, pages, themes, plugins and renderers. Tabs are only for alternatives such as database engines and operating systems; the served Markdown turns each tab into a labelled block.
- Follow code that changes visible behavior with a preview or screenshot in light and dark. Show test output only when it teaches something, such as a readable failure.

## Voice and terminology

Write as a developer explaining a tool to another developer: second person, present tense, active voice and contractions. Describe what the panel does and what users see. Prefer measurable facts, units, exact API names and real messages to adjectives. Cut claims that cannot be shown. Use one idea per sentence and one subject per paragraph. Describe the current state, including roadmap features, while stating real limits and the areas where Filament leads.

### Words and tells to avoid

| Avoid | Reason | Write instead |
|---|---|---|
| simply, just, easy, easily, quickly, effortless, straightforward | Judges the reader's effort | Delete the word |
| powerful, seamless, robust, flexible, blazing, cutting-edge, game-changing, supercharge, unlock, elevate, leverage, utilize, empower | Makes no concrete claim | A measured fact, such as a list's response time at a stated size |
| please, please note, note that, it's worth noting, keep in mind | Filler | State the fact |
| “Let's”, “we'll”, “In this guide, we will explore” | Delays the subject | Start with the result |
| “It's not just X, it's Y”; “Whether you're X or Y”; “From X to Y” | Marketing rhythm | One plain claim |
| delve, crucial, vital, essential, comprehensive, ensure (as filler), landscape, realm | Vague emphasis | Concrete verbs |
| Habitual adjective triplets, three-part lists, em-dash chains, rhetorical questions, closing summaries that repeat the page | Formulaic structure | Use the length and structure the content needs; stop when it ends |
| “out of the box”, “under the hood”, “magic” | Hides the behavior | “with no code of yours”, “Halogen runs…” |
| now, new, no longer, previously, currently, at the moment, coming soon, planned, “Update:” | Describes history or availability | Describe the current behavior |
| Exclamation marks, emojis, jokes | Distracts from the task | Omit |
| “click here”, “this link” | Gives no searchable destination | The page title |

Read the first screen aloud before handing off a page. Rewrite it if it sounds like a launch post.

### Words the docs test rejects

The test reads the following `text` block under this exact heading, one entry per line. Preserve that format. It rejects these whole words or phrases case-insensitively in page prose, titles and descriptions. Code spans, fenced code, link targets and HTML comments are excluded. Other front-matter keys are not scanned. This is the strict subset of the style rules with no useful prose use in these docs.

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

Use Filament 6 names for shared concepts in Rust form: Panel, Resource, Page, Cluster, Field, Column, Filter, Action, Bulk action, Infolist, Entry, Widget, Relation manager, Render hook, Plugin, Theme, Tenant, Global search, Simple resource and Nested resource. Avoid names Filament deprecated. Constructors are `new`, options snake_case methods, actions types, predicates begin with `is_`, `has_`, `can_` or `should_`, and opt-outs with `without_`.

An option's first prose mention is qualified and in code font (`TextInput::max_length`), then uses its method name (`max_length`). A component is its type (`Select`); the concept is plain text (“a select”, “the field”). Define Halogen's terms once in the glossary and use them consistently:

| Term | Meaning | Avoid |
|---|---|---|
| the schema | Versioned JSON sent by the panel to the renderer | “the config”, “the JSON”, “Filament schema” |
| layout component | `Section`, `Grid`, `Tabs` and peers | “schema component”, Filament's name for them |
| schema page | A page composed in Rust from fields, tables and widgets | “settings page”, which is one use |
| custom page | A page drawn by your own component | |
| renderer | The frontend that draws the schema, such as `halogen-react` | “the frontend”, “the theme” |
| asset module | A built JavaScript module registering components with the renderer | “bundle”, “plugin JS” |
| custom element | A standard web component hosted by every renderer | Repeated “web component”; explain the equivalence once |
| boot check | Checks made when the app starts | “validation”, “startup check” |
| policy, ability | Laravel for Rust's authorization types and methods | “permissions”, except for role-based rights in prose |
| record, model | A row and its Rust type | “entity”, “object” |
| the user, the panel user | The person using the panel | “the admin”, unless naming the Admin role |
| you, your application | The developer and their app | “the host”, an internal term |
| Laravel for Rust, `laravel-rust` | The framework and its crate | “Laravel” alone, “laravel-rust framework” |

Match UI text exactly, capitalized and bold: **Save**, **New product**, **Mark as shipped**. Write keys as `Cmd+K` / `Ctrl+K`. Put file paths, commands, types and values in code font.

### Length targets

| Page type | Target | Split when |
|---|---|---|
| Overview | 300–600 words plus links | Keep it short |
| Tutorial chapter | 1,200–2,500 words | More than six steps |
| How-to | 400–1,500 words | Two tasks that readers search for separately |
| Concept | 800–2,000 words | Two independent ideas |
| Component reference | Usually 800–3,000 words, according to the options | Over 4,000 words: separate a variant, such as relationship selects |
| Lookup reference | As long as the list requires | Over 5,000 words: split by group |
| Upgrade guide | As long as the release requires | Never |

Average fewer than 20 words per sentence. Keep paragraphs to five sentences at most and include a heading at least every 400 words. Coordinate splits with the outline and navigation.

## The site, agents and docs.rs

### One source

The site contract uses `docs/` from the latest release tag and `main`, with routes `/docs/<section>/<page>` and `/docs/main/<section>/<page>`. A version switcher preserves the page. Humans, agents and the docs test consume the same source.

Keep pages plain Markdown without JSX. Use admonitions for callouts; previews and cards come from front matter or directives resolved by the site. Source read on GitHub must remain understandable. The site adds previews, navigation and search around the content without forking its prose.

### Agent endpoints

Use Fumadocs' documented LLM features for the site's serving contract:

- `/llms.txt` for the latest release and `/docs/main/llms.txt` for `main`, in llmstxt.org's format. The opening instructions tell agents to match `Cargo.lock`, use the Filament map rather than translate PHP method by method, consult docs.rs for signatures and append `.md` to a page URL. Each page's note is its `description`.
- `/llms-full.txt` and section equivalents, allowing an agent to load Forms without Production.
- `<page>.md` for every page and `Accept: text/markdown` on its URL, produced from processed source rather than converted HTML.
- The served Markdown begins with `title`, `description`, `type`, `related`, `prerequisites` and `filament`, followed by the version and index. Keep `roadmap` out of the rendered content.

Exact API headings, searchable verbatim errors, visible imports in first samples, shared options stated once, tabs only for alternatives, stable anchors and independent descriptions help people and agents alike. Keep the Filament map as a page so a port has an explicit name map.

### Guide and generated reference

Use docs.rs for signatures from the code and the guide for behavior and tasks.

| docs.rs | Guide |
|---|---|
| Every public item, signature, bound, generic and feature gate | What an option does for the panel user, with a preview |
| One-line item summaries and short direct examples | When to use it, combinations, boot checks and policy behavior |
| Module introduction and guide link | Tasks, concepts and tutorials |
| Applicable `# Panics` and `# Errors` | Troubleshooting by symptom |

End each reference option section with a docs.rs item link, such as `https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_length`. End a public builder type's rustdoc with its guide reference link; give the crate root a module map linking to the guide. In options tables, show short argument types such as `impl Into<String>` or `Fn(&Order) -> bool`; leave full bounds to docs.rs.

The schema reference describes `halogen-schema` and the generated `packages/core/src/schema.gen.ts`; the JavaScript reference lists the package exports. Verify both against the generated types and public entries. These Markdown references are maintained pages, rather than automatically generated tables, and require a whole rewrite when their documented contract changes.
