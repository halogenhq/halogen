---
name: writing-halogen-docs
description: Writes and rewrites pages of Halogen's documentation in docs/ — the getting-started pages, the tutorial that builds Shop, concepts, how-to guides and one reference page per component — with their front matter, their place in each folder's meta.json, their Rust samples compiled as doctests of examples/shop (rust,ignore and a roadmap list for what isn't built), their links, callouts and voice, and the additions to Shop's models, migrations and resources that a page needs. Use for any page under docs/, for the docs harness in examples/shop/src/docs and crates/halogen/tests/docs.rs, and when a docs lane extends Shop.
---

# Writing Halogen's docs

Halogen has one set of docs, written for people. Coding agents read the same pages, through the site's `llms.txt` and the Markdown of each page, so nothing is written twice. The pages live in `docs/` at the repository's root, versioned with the code, and the site at halogenhq.dev (Fumadocs, in its own repository) renders them.

Three files in this skill hold the rest:

- [outline.md](outline.md): every page, by section, with its file, title, type, purpose and source. It is the approved structure. Don't invent pages, move them or rename them; a page beyond it goes into the outline and its folder's `meta.json` in the same change.
- [shop.md](shop.md): Shop's models, columns, enums, resources, actions, widgets, policies and logins, so that samples name real things, and the rule for extending Shop.
- This file: the decisions, the files and the harness, the page templates, the code conventions, the style guide, and how the docs serve agents.

## The decisions every page follows

- **The whole roadmap is documented as available.** Every feature in `roadmap/` is written in the present tense, as what Halogen does. An unbuilt feature is written from its phase spec (`roadmap/phases/*.md`) and the decisions it cites (`roadmap/decisions.md`), exactly as specified: the names, signatures, defaults, messages and limits the spec gives. Where the spec leaves something open, read the code it builds on and the decisions; don't invent an API the spec doesn't name. The prose carries no "coming soon", "planned", "not yet available", roadmap marks or version marks. The only trace of the roadmap is the page's `roadmap` front matter, which the site never shows.
- **Samples use Shop**, the store of `examples/shop`: `Product`, `Category`, `Order`, `OrderItem`, `Customer`, `User` with `Role::Admin` and `Role::Staff`. Never The Forge's domain (posts, meetups, venues, subscribers), and never `Foo`, `MyModel` or made-up users. A page that needs something Shop lacks extends Shop under [shop.md](shop.md)'s rule.
- **The tutorial builds Shop.** Its chapters start from a new Laravel for Rust app and end at `examples/shop`'s finished state, so its last chapter's code is Shop's code.
- **The structure is [outline.md](outline.md)**, not Laravel's, Filament's or the old guide's.
- **A page is written whole.** Writing or changing a page means writing it top to bottom as one coherent text that describes Halogen as it is: no appended sections, no "Update:" notes, no "now", "new", "no longer" or "previously". History lives in git, `CHANGELOG.md` and the upgrade guides.
- **Verify shipped behavior in code.** Read the builders, handlers and tests for the documented API. The outline's source column records the original research references; top-level `docs/` is the documentation source. Read unbuilt APIs from the phase specs and decisions.

## Files

### Pages and folders

- One folder per section: `getting-started`, `tutorial`, `core-concepts`, `resources`, `forms`, `tables`, `infolists`, `actions`, `dashboards-and-widgets`, `notifications`, `panels`, `users-and-access`, `realtime-and-collaboration`, `ai-and-apis`, `extending`, `testing`, `production`, `reference`, `project`. A page is `docs/<section>/<slug>.md`; a section's opening page is its `index.md`. `docs/project/upgrade/` is the one nested folder.
- Each folder has a `meta.json` in Fumadocs' documented format: `{"title": "Forms", "pages": ["index", "field-basics", "---Fields---", "text-input"]}`. `pages` lists every page (file name without `.md`) and subfolder in the sidebar's order; `---Label---` is a separator, used for the outline's bold subgroups. Rest items (`...`), extracts and links aren't used, so the order is always explicit. `docs/meta.json` orders the sections.
- Every page of the outline exists. A page nobody has written yet is a stub: front matter with `title` and `type` and no body. Writing it means replacing the whole file.

### Front matter

```yaml
---
title: TextInput
description: A field for one line of text, a number, an email, a URL or a password.
type: reference
related:
  - forms/field-basics
  - forms/validation
prerequisites:
  - forms
filament: TextInput
roadmap: [P49]
preview: A customer's form with name, email, phone and country inputs, filled in for Ethan Carter.
---
```

- `title`: the page's title, which the site renders as its heading, so the body starts below it without an H1. Reference pages are titled by the API name without backticks. Quote a title that starts with `#` or `@` or holds `: `.
- `description`: one sentence of at most 25 words, standing alone. It is the search snippet, the `llms.txt` line and the summary an agent reads first. Required on every written page.
- `type`: `tutorial`, `how-to`, `concept` or `reference`.
- `related`: three to five pages, most useful first, as paths under `docs/` without `.md`. `prerequisites`: the concept pages the reader needs, rarely more than two. `filament`: the Filament 6 name when there is one. All three go into the Markdown served to agents.
- `roadmap`: only on a page with `rust,ignore` samples, as a one-line list of the phase IDs those samples wait on (`roadmap: [P55, P59]`). See the harness below.
- `preview`: only on a reference page of `forms/`, `tables/` or `infolists/`, as the alt text of the live preview that the site draws from the page's first sample: one sentence that describes the state shown, quoted when it holds `: `. See [Previews](#previews).

Write each key on one line (`related` and `prerequisites` as block lists); the docs test reads `title`, `description`, `type` and `roadmap` line by line.

### Samples compile in Shop

Every page is attached to Shop's crate, so its Rust samples compile as doctests against Shop's models: each section's module, `examples/shop/src/docs/<section>.rs` (with underscores), lists its pages as `TextInput = "docs/forms/text-input.md",`. The outline's pages are attached already; a page added beyond the outline is attached in the same change. Each Rust sample is a crate of its own:

| Sample | Fence | Shape |
|---|---|---|
| The reader's code | `rust,standalone_crate` | Starts with a hidden `# use app::*;`, so `crate::models::Product` resolves; ends with a hidden `# fn main() {}` when it only declares items. |
| A test | `rust,no_run,test_harness` | Imports from `app::`, as a file under `tests/` does. |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` | Its error text on the page comes from a real compile. |
| An API that isn't built | `rust,ignore` | Written exactly as its phase spec gives it; the page's front matter lists the phase. |

A sample's file goes in braces after the attributes, `rust,standalone_crate {title="src/admin/resources/products.rs"}`, and the same on every other fence (`tsx {title="resources/js/components/rating-field.tsx"}`). rustdoc reads the braces as its attribute block and skips the `title`; a bare `title="…"` on a Rust fence makes rustdoc drop the sample without a word, and the docs test rejects it.

Hidden lines (`# `) carry the `use app::*;` and the `fn main() {}`; the site and the served Markdown hide them. Show the `use` lines the reader needs, but hide nothing a reader would have to write.

Shell, TOML, TSX, JSON and text blocks aren't compiled. Keep them true by running them: a command's output on the page is the output you saw.

### Previews

A component's reference page shows the component live, drawn by the real React renderer in Halogen's default theme, light and dark, and the site turns it into a light and a dark PNG for the page's Markdown, `llms.txt` and readers without JavaScript. Nothing goes into the body: the page's `preview` key asks for it, and the site places it under the opening paragraph.

- **What it draws.** The page's first `rust,standalone_crate` sample, compiled as written, with its builder called: the resource's form on its Edit page for `forms/`, its list page for `tables/`, its infolist for `infolists/`. A free `form` function works as it is, and a free `infolist` function goes into a resource of its model, so its relationship entries find their relations. A list needs the sample's `#[halogen::resource]`.
- **The data.** The records are Shop's, in the `Sample` impls of `examples/shop/tests/docs_previews.rs`: a few of the seed's customers, products, orders and categories as the page receives them. A relationship select's chosen label comes from the model's `option_labels`, keyed by the field's path (`items.product_id` in a repeater, `page.product.product_id` in a builder's block, with the labels of the items' choices), and a relationship or tree select's options from its `options`, which the preview frame answers its requests with. A repeatable entry's items are entry states, `{ "values": …, "urls": {} }`, as the View page sends them. Every field, column and entry the preview shows needs a value there, or the test fails and names it; add the column's value to the model's `Sample`, never a column to the sample for the preview's sake. A computed state (`state`, `icon_using`) needs a model instance and doesn't show.
- **The scene.** `cargo test -p halogen-shop --test docs_previews` writes `examples/shop/previews/<section>/<page>.json` and fails when it changed. Commit the file with the page. `examples/shop/build.rs` finds the samples, and `@halogenhq/react`'s preview frame (`packages/react/preview/`) draws them.
- **Limits.** A preview shows the component at rest, in the record's state; a state such as an open calendar is a screenshot's job. A component that a condition hides shows only when the condition holds for the form's own fields, so a `visible_when` on a column the form has no field for hides it in the preview as on the Edit page; such a page needs its first sample changed before it gets a `preview`.

### The docs test

`cargo test -p halogen --test docs` checks `docs/`:

- every page in a `meta.json` exists, every page and folder is in its folder's `meta.json`, and each `meta.json` holds only pages, folders and separators;
- every page has a `title` and a valid `type`, and every page with a body has a `description`;
- every page with a `preview` is a page of `forms/`, `tables/` or `infolists/` whose scene is in `examples/shop/previews/`;
- every relative link resolves to a file inside `docs/`, and its anchor to a heading of that file;
- every Rust sample is `standalone_crate`, `test_harness` or `ignore`, its attributes are rustdoc's own, and a `title` sits in braces;
- **no Rust sample is ignored unless its page's `roadmap` names a phase that isn't `done`** in the Phases table of `roadmap/README.md`; a `roadmap` whose phases are all done fails, and so does an unknown phase ID. When a phase lands, its pages' `rust,ignore` samples become compiled samples and the phase leaves their `roadmap`, in the phase's own change;
- no word or phrase from the list under [Words the docs test rejects](#words-the-docs-test-rejects) appears in the prose;
- every page under `docs/` is attached in `examples/shop/src/docs/`.

`cargo test -p halogen-shop --doc` compiles the samples: `--doc forms::` one section's, `--doc forms::TextInput` one page's. Both commands pass before a lane commits.

### Links

- **Between pages:** a relative path to the file, with `.md` and an anchor when it helps: `[Validate input](../forms/validation.md#text-rules)`, `[trim](#trim)`. They work on GitHub and in an editor, the docs test checks them, and the site resolves them with Fumadocs' documented `createRelativeLink`. Never a site URL such as `/docs/forms/validation`.
- **Anchors** are GitHub's: the heading in lowercase, punctuation dropped, spaces as hyphens, a repeat suffixed `-1`. `### \`max_length\`` is `#max_length`, `## Select::relationship` is `#selectrelationship`. A heading that external links point at keeps its anchor through a rewrite with a custom ID: `## Export some columns [#export-only-some-columns]`.
- **Out of `docs/`:** absolute URLs. Code in the repository: `https://github.com/halogenhq/halogen/blob/main/…`. Rust items: `https://docs.rs/halogen/latest/halogen/…`. Laravel for Rust: its versioned docs, `https://laravel.com/rust/docs/0.x/….md`. Filament's 6.x docs, and only from comparison text.

## Page templates

### Tutorial chapter

```
<one paragraph: what this chapter adds to Shop and what you'll see at the end>
<screenshot of the end state of this chapter>

## Before you start          one line: the previous chapter, and where its code ends
## <Step as an outcome>       3 to 6 steps
<one or two sentences>
<code block with the file as title, the whole of what changes>
<what you see now: a screenshot, a terminal output, or a passing test>
## What you built             3 to 5 bullets, each a thing the reader did
## Next                       one link: the next chapter
```

- Steps are outcomes ("The list shows the pending orders first"), and each ends with a visible result.
- Explanation stays out. A sentence that starts to explain becomes a link to the concept page: "Why a policy runs on every read is in [Authorization](../core-concepts/authorization.md)."
- Show whole files or whole functions, marking changed lines with `// [!code ++]` (a Shiki notation, and a plain comment to the compiler).
- Every chapter's samples compile against Shop as doctests, and the last chapter's code is `examples/shop`'s.
- No callouts except a warning for a step that can go wrong (a migration that drops data).

### How-to guide

```
<one sentence: the result, for whom>   "Export the records a list shows to CSV or Excel, from the list or from a selection."
<optional screenshot of the result>

Before you start: <one line linking the concept or the setup it needs>

## <First step, imperative>
<the minimal working code, with its file as title>
<one to three sentences on what it does and what the user sees>
## <Variation or next step>      as many as the task needs, each a real variant readers ask for
## Troubleshooting               optional; each H3 a symptom in the reader's words, with cause and fix
## See also                      3 to 5 links, labelled by type
```

- The first code block works when pasted, with its `use` lines shown. Later blocks may show only the builder chain, but say where it goes ("in the resource's `table`").
- Headings are tasks in the imperative ("Export only some columns"), so search and the table of contents read as a list of things you can do. Each H2 stands alone when linked.
- State what's checked and when: "A queued action without database notifications fails at boot with: `…`".
- One "Coming from Filament" callout at most, where a Filament habit would mislead.

### Concept

```
<one paragraph: what this is about and why it matters to you>

## <Idea>                     3 to 6 sections, each one idea, titled as a noun phrase
## Why it works this way      the design choice, the alternatives, what Filament does and why Halogen differs
## See also                   the how-to guides that apply this, the reference pages it names
```

- Titles take an implicit "About": "Authorization", "The schema", "The life of a write".
- Code is illustration, never the only way the idea is stated.
- One diagram at most, drawn from a text source in the repository, with the same content in the Markdown as a list of steps or a table.
- Opinion and trade-offs belong here and only here.

**Overview pages** (a section's `index.md`) are concepts under 600 words: what the area is, one picture, one minimal example, the mental model in a few paragraphs, then links to every page of the section, grouped as "Guides" and "Reference".

### Reference: a component

For a field, column, entry, filter, layout component or widget kind.

```
<one sentence: what it is>       "`Select` is a field that picks one value, or several, from a list of options."
                                 the live preview goes here, from the `preview` key, never an image in the body

## Usage
<the smallest sample in context: the resource's `form`, titled src/admin/resources/products.rs>
**Binds to:** <column types>                    fields, columns, entries, filters
**Compiles only on:** <what the compiler rejects, with the error text in a collapsed block>
## Options
| Method | Takes | Does |                         every option, each Method cell linking to its section
`Select` also takes every [field option](field-basics.md).    one line, never the shared table again
## <Topic group>                 "Kinds of input", "Searching", "Several values", "Look"
### `searchable`                 one per method, heading = exact method name
<one or two sentences: what it does, what the user sees>
<the smallest builder chain that shows it>
<constraints: "Only on a list column.", "Fails at boot when…">
<docs.rs link>
## Testing                       one paragraph and one sample, linking to the testing guide
## Troubleshooting               optional
## See also
```

- Headings are API names in code font: `### \`searchable\``, never "Making the select searchable". A variant with another constructor gets its own H2 named by it (`## Select::relationship`) or its own page.
- The options table is complete: every method has a section, and every section heading is a method.
- A method that takes a closure says so in the table (`Fn(&Order) -> bool`), and its section shows the closure with typed arguments.
- Opt-outs (`without_trim`) sit beside the option they turn off.
- Shared options live on the family's basics page and are linked once, never repeated.
- The preview is generated from the page's first sample by the real renderer, light and dark, and its `preview` key is alt text that describes the state shown.

### Reference: a lookup page

For commands, configuration, events, boot errors and routes.

```
<one sentence>
| Name | … | Description |              one table when the entries are short
## `make:halogen-resource`              or one section per entry that needs flags, examples and output
<synopsis in a shell block>
<flags table>
<example and its output>
```

Boot errors and compiler errors get one section each, headed by a short name, with the message quoted verbatim in a code block, the cause in one sentence, and the fix as code. It is the page an agent lands on when it searches an error.

### Upgrade guide

```
Estimated time: <n> minutes for Shop; <what makes it longer for you>.
## High impact / ## Medium impact / ## Low impact     a linked list of changes under each
## <Change>
**Likelihood of impact:** High
**You're affected if:** <what you use>
**How you'll notice:** <the compiler or boot error, verbatim>
**What to do:** <before and after code>
```

Before 1.0 most breaks are compile errors, so "How you'll notice" lets a reader search the error and land on the fix.

### Callouts

Three kinds, in Fumadocs' admonition directive, so the source stays plain Markdown:

```md
:::note
A fact the reader would miss and regret.
:::

:::warning
Data loss, a security consequence, or a step that fails silently.
:::

:::note[Coming from Filament]
There's no `->form()` on an action: its input is a struct that derives `halogen::Input`.
:::
```

| Callout | Use for | Limit |
|---|---|---|
| `:::note` | A fact the reader would miss and regret, not an aside | Two per page |
| `:::warning` | Data loss, a security consequence, or a step that fails silently | Only when true |
| `:::note[Coming from Filament]` | A Filament habit that misleads in Halogen | One per page |

No tips, infos or "good to know". A tip worth reading belongs in the text.

## Code conventions

- **Truth.** Every Rust sample compiles as a doctest of Shop, or is a `rust,ignore` sample of an unbuilt API on a page whose `roadmap` names its phase. A sample that must fail to compile is `compile_fail`, and the site labels it "Doesn't compile".
- **Titles.** Every block that belongs in a file carries the file's path from the app's root as its title: `src/admin/resources/products.rs`, `src/models/order.rs`, `src/admin/actions/mark_as_shipped.rs`, `tests/smoke.rs`, `resources/js/components/rating-field.tsx`. Shell blocks have no title; they show the command alone, without a `$`, and the output, if shown, in a block of its own.
- **Domain.** Names come from Shop ([shop.md](shop.md)). A sample that needs a model, a column or an enum Shop lacks extends Shop first.
- **What to show.** The first sample of a page shows its `use` lines. Later samples may start at the builder (`TextInput::new(Product::sku).max_length(32)`), with the text saying where it goes. Show the function the code lives in when its signature teaches something (`fn form(form: Form<Product>) -> Form<Product>`), and only the chain when it doesn't.
- **Marks.** Shiki notations (`// [!code ++]`, `// [!code highlight]`) only where the reader needs to see a change, a few per page at most: agents read them too.
- **Rust idioms:**
  - Types and functions as Halogen names them: `TextInput::new(Product::name)`, `hidden_on(Operation::Edit)`, `call_action::<MarkAsShipped>()`. Never a string column name, never `make`.
  - Closures with typed arguments (`|order: &Order| order.status.is_open()`), never `|o| …` with inference hiding the type the reader needs to learn.
  - Errors propagate with `?` in application code; `unwrap` and `expect` only in tests, where a failure is the test's failure.
  - `async` only where the API is async; no `.await` on a builder.
  - rustfmt style, at most 90 columns, so the site's content column shows a sample without a scrollbar.
  - Comments only for a non-obvious why, never to narrate.
- **Both sides.** When a feature has a Rust half and a frontend half (custom components, custom pages, themes, plugins, renderers), show the Rust side first, because it defines the props, then the TSX side, each in its own titled block, in the order the reader writes them. Never tabs between them: they aren't alternatives. Tabs only for real alternatives (the database engine, the operating system), and in the served Markdown each tab becomes a labelled block.
- **Results.** After a sample that changes what the user sees, show it: a preview or screenshot, light and dark. After a test, show the output only when it teaches something, such as a readable failure.

## Cross-links

- Link the first mention of a concept, page or API on a page, and only the first.
- Link text is the destination's title or API name: "[`SelectFilter`](../tables/select-filter.md)", "[Authorize a resource](../resources/authorization.md)". Never "here" or "this page".
- Link deep, to the anchor.
- Every how-to links to the reference page of each API it uses; every reference page links to the how-to that uses it most and to its testing guide; every page links to the concept it rests on.
- "See also" holds three to five links labelled by type ("Reference: `ExportBulkAction`", "Concept: Authorization", "Testing: Test exports and imports"), and never repeats a link from the page's first screen.

## Style guide

### Voice

- **Plain, exact, human.** A developer explaining their tool to another developer: second person, present tense, active voice, contractions. "The list shows only the orders the policy lets the user see." Say what it does, not how good it is.
- **Facts before adjectives.** Numbers with units ("500 records", "10,000 rows", "under 240 KB gzipped"), real API names, the message a user sees. If a claim can't be measured or shown, cut it.
- **One idea per sentence; one subject per paragraph.** Two short sentences beat one with a chain of semicolons.
- **The current state, always.** Everything is described as what Halogen does, including what the roadmap holds.
- **Honest limits.** Say what a feature doesn't do, and where Filament leads. Readers trust docs that admit edges.

### Words and tells to avoid

| Avoid | Because | Write instead |
|---|---|---|
| simply, just, easy, easily, quickly, effortless, straightforward | Judges the reader's effort | Delete the word |
| powerful, seamless, robust, flexible, blazing, cutting-edge, game-changing, supercharge, unlock, elevate, leverage, utilize, empower | Buzzwords say nothing | The fact: "a list over a million rows answers in …" |
| please, please note, note that, it's worth noting, keep in mind | Filler | State the fact |
| "Let's", "we'll", "In this guide, we will explore" | Throat-clearing | Start with the result |
| "It's not just X, it's Y"; "Whether you're X or Y"; "From X to Y" | Marketing rhythm, an AI tell | One plain claim |
| delve, crucial, vital, essential, comprehensive, ensure (as filler), landscape, realm | AI vocabulary | Concrete verbs |
| Triplets of adjectives, three-part lists by habit, em-dash chains, rhetorical questions, a closing summary that repeats the page | AI structure | Lists as long as the content; end when the content ends |
| "out of the box", "under the hood", "magic" | Vague | "with no code of yours", "Halogen runs…" |
| now, new, no longer, previously, currently, at the moment, coming soon, planned, "Update:" | Describes history or the roadmap, not the current state | The current state |
| Exclamation marks, emojis, jokes | Noise | Nothing |
| "click here", "this link" | Inaccessible, unsearchable | The destination's title |

Before you commit a page, read its first screen aloud. If it sounds like a launch post, rewrite it.

### Words the docs test rejects

The docs test reads this list and fails a page whose prose (outside code spans, code blocks and link targets, front matter included) holds any entry as a whole word or phrase, in any case. It is the strict subset of the table above that never has an honest use in these docs.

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

### Terminology

- **Filament 6 names for shared concepts, in Rust form.** Panel, Resource, Page, Cluster, Field, Column, Filter, Action, Bulk action, Infolist, Entry, Widget, Relation manager, Render hook, Plugin, Theme, Tenant, Global search, Simple resource, Nested resource. Constructors are `new`; options are snake_case methods (`max_length`); actions are types (`call_action::<MarkAsShipped>()`); predicates start with `is_`, `has_`, `can_`, `should_`; opt-outs start with `without_`. Never a name Filament deprecated.
- **In prose,** an option is its method name in code font, qualified by its type on first mention in a page (`TextInput::max_length`, then `max_length`). A component is its type name (`Select`); the concept is plain words ("a select", "the field").
- **Halogen's own terms**, defined once in the glossary and used the same way everywhere:

| Term | Means | Don't call it |
|---|---|---|
| the schema | The versioned JSON that the panel sends the renderer | "the config", "the JSON", "Filament schema" |
| layout component | `Section`, `Grid`, `Tabs`… (Filament calls these schema components) | "schema component" |
| schema page | A page composed in Rust from fields, tables and widgets | "settings page" (one use of it) |
| custom page | A page drawn by your own component | |
| renderer | The frontend that draws the schema; `halogen-react` | "the frontend", "the theme" |
| asset module | A built JS module that registers components with the renderer | "bundle", "plugin JS" |
| custom element | A standard web component that every renderer hosts | "web component" (once, as an explanation) |
| boot check | What the panel verifies when the app starts | "validation", "startup check" |
| policy, ability | Laravel for Rust's authorization types and their methods | "permissions" (except for a user's role-based rights in prose) |
| record, model | A row, and its Rust type | "entity", "object" |
| the user, the panel user | Who uses the panel | "the admin" (an admin is a role: `Role::Admin`) |
| you, your application | The developer, their app | "the host" (an internal word) |
| Laravel for Rust, `laravel-rust` | The framework, the crate | "Laravel" alone, "laravel-rust framework" |

- **UI text** is bold and capitalised as it appears: **Save**, **New product**, **Mark as shipped**. Keys are `Cmd+K` / `Ctrl+K`.
- **File paths, commands, types and values** are in code font.

### How to describe a feature

In this order, in any page type, scaled to the page:

1. **What the panel user sees or gets**, in one sentence.
2. **The code** that does it, minimal.
3. **What Halogen guarantees**: what's authorised, validated and logged, and what the compiler and the boot check reject.
4. **Limits and edge cases**: numbers, what happens on denial, on error, at scale.
5. **Where to go next.**

In brief: "A user picks a product's category from a searchable list of category names. `Select::relationship(Product::category_id, Category::name).searchable()`. The options come from the category resource's scoped query, so a user sees only the categories they may view, and a key that isn't among them fails validation. The search runs on the server, 50 options at a time. See [Relationship selects](../forms/relationship-select.md)."

### Length targets

| Page type | Target | Split when |
|---|---|---|
| Overview | 300–600 words plus links | Never long |
| Tutorial chapter | 1,200–2,500 words | A chapter has more than six steps |
| How-to | 400–1,500 words | It covers two tasks a reader would search for separately |
| Concept | 800–2,000 words | It explains two independent ideas |
| Component reference | As the options need; most 800–3,000 | Over 4,000 words: split a variant, as `Select` and relationship selects |
| Lookup reference | As long as the list | Over 5,000 words: split by group |
| Upgrade guide | As the release needs | Never |

Sentences average under 20 words. Paragraphs run at most five sentences. A heading comes at least every 400 words.

## Agents and docs.rs

### One source, three readers

- **`docs/` is the source.** The site reads it at the latest release tag and at `main` (`/docs/<section>/<page>` and `/docs/main/<section>/<page>`, with a version switcher that keeps the page). Humans, agents and the docs test read the same files.
- **The source stays plain Markdown.** No JSX in pages. Callouts are `:::note`; previews and cards come from front matter or directives the site resolves. An agent reading the file on GitHub sees readable text everywhere.
- **The site never forks the text.** What only the site has (previews, the version switcher, search) is added around the content, never written into it.

### What the site serves agents

All from Fumadocs' documented LLM features:

- `/llms.txt` for the latest release and `/docs/main/llms.txt` for `main`, in llmstxt.org's format, opening with instructions: use the docs of the version in your `Cargo.lock`, don't translate Filament PHP method by method (see the Filament map), signatures are on docs.rs, append `.md` to any page URL. Each line's note is the page's `description`.
- `/llms-full.txt` and one per section, so an agent can load Forms without Production.
- `<page>.md` for every page, built from the processed source, and `Accept: text/markdown` on the page URL. Never HTML converted back.
- At the head of every `.md`: the front matter (`title`, `description`, `type`, `related`, `prerequisites`, `filament`), then a line naming the version and the index.

### Rules that help agents and don't hurt humans

- Exact API names as reference headings (`### \`searchable\``), so an agent that knows the method finds its section, and so does a human scanning the table of contents.
- Verbatim error messages for compile and boot errors, in code blocks, so matching an error string finds the fix.
- Self-contained samples: each page's first sample shows its `use` lines.
- No repetition: shared options on one page, linked.
- No tabs for things that aren't alternatives.
- Stable anchors: headings change only when the API changes, and a rewritten heading keeps its old anchor with a custom ID where links point at it.
- Descriptions that stand alone, because they are what `llms.txt` and search show.
- The Filament map as a page, so an agent asked to port a Filament resource has a table to work from.

### The guide and docs.rs

docs.rs is generated from the code, so it is never stale on signatures. The guide doesn't compete there.

| Belongs on docs.rs | Belongs in the guide |
|---|---|
| Every public item, its signature, bounds, generics, feature gates | What the option does for the panel user, with a preview |
| A one-line summary per item, and a short example where the item is used directly | When to use it, how it combines, what the boot check and policies do around it |
| Module docs: one paragraph and a link to the guide | Tasks, concepts, tutorials |
| `# Panics`, `# Errors` where they apply | Troubleshooting by symptom |

- **Guide to docs.rs:** each option section on a reference page ends with a link to its docs.rs item (`https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_length`).
- **docs.rs to guide:** each public builder type's rustdoc ends with a link to its reference page, and the crate root holds a module map with links into the guide.
- **No duplication:** the options table states an argument type in short form (`impl Into<String>`, `Fn(&Order) -> bool`) and nothing about bounds; docs.rs holds the full signature.

`halogen-schema`'s types and `@halogenhq/core`'s exports are the other generated reference: the schema and JavaScript reference pages render them from the generated `schema.gen.ts`, so they can't drift from the code.
