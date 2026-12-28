---
name: writing-halogen-docs
description: Write or review Halogen's docs. Covers the voice, how detailed a page is, demos, each language's rendering, Shop samples, navigation, diagnostics and upgrade guides. Use when changing a page, its samples or its previews, or when checking links and examples.
---

# Write Halogen docs

Halogen's docs read like Laravel's. A developer who has never seen a method can read one short paragraph, copy the code under it and know what they will get. [Select](../../../docs/forms/select.md) is the model for a component's page. Read it before you write.

**Every pass starts with a blank file.** Read the old page, each backend's code and the tests first. Then write the whole page as one account of how the feature works. Never patch or append, including during review, a code change or conflict resolution.

## Voice

Talk to one developer, the way you would explain it at their desk.

- Say what the reader wants to do, name the method that does it, end with a colon and show the code: "If the list is long, you may group related options under a heading using the `option_groups` method:".
- Use "you may", "If you…", "By default…", "Sometimes…" and "For example…". Prefer them to bare commands.
- One idea in a sentence. Most sentences have 10 to 20 words. A paragraph has one to three sentences.
- Use the plain word: "shows", "saves", "checks", "runs on the server". Explain a term the first time it appears.
- Say "your team" or "the user" for the person in the panel and "you" for the developer.
- Give the reason when a rule looks odd: "Why both? When someone opens a record to edit it, they haven't searched for anything yet."

| Write | Not |
|---|---|
| Each option has a value and a label. Your team sees the label, and only the value is saved. | Supply value and label pairs. |
| To keep the order your team chooses, use the `reorderable` method: | Persist selection ordering via `reorderable`. |
| By default, a request may send up to 500 values. | Requests are bounded at 500 values. |

Write in the present tense. Never use "now", "new", "no longer" or "previously" for a change in Halogen. Leave out sales claims, summaries of what the reader has just read and any judgement of effort, such as "simply" or "easily". Avoid em dashes.

## How much to say

A reader should never need the source to use a public method.

- **Explain every method that an application calls**, in a sentence, with a sample. Methods that work alike, such as `prefix` and `suffix`, may share a section and one sample. A method that several builders share is explained once, on the page for that family, and linked from the others.
- For each one say what it does, its default, and what the user sees. Add when to use it, and the mistake to avoid, if they aren't obvious.
- Give the hard parts a complete example: relationships, authorization, validation, modals, tests. Show the file, the imports and what the result looks like.
- Say what happens on the server when it matters: what is checked on save, who is refused, what a query costs.
- Put a warning at an option that can expose or lose data, and say how to use it safely.
- Never hide content in `<details>`, and never leave a method only in a table.

Check a fact in each backend before writing it. Describe a difference between them in a language block.

## The shape of a page

| Page | Shape |
|---|---|
| Component or feature | `## Introduction`: what it is, the smallest sample with its demo, what is saved or shown. Then a heading for each task, from common to rare, then customizing. `## Available methods` ends the page with a table of every method on it. |
| Section introduction (`index.md`) | What the section is for, a first working example with its demo, the ideas a reader needs for the other pages, then where to go next. |
| Guide | What you will build, what you need, then each step with its code and how to check it. Put a failure beside the step that causes it. |
| Tutorial chapter | Start from the last chapter's Shop. Name each step for what appears on screen. Show the complete change, its result and the next chapter. |
| Reference | One searchable heading or row for each item, with an example of its use. |
| Upgrade guide | One page for each minor, for the languages that had a release before it. Open with the time it takes and a list of changes by impact. For each change give who is affected, the code before and after, and how to check. |

- Name a heading for the task: "Grouping options", "Searching on the server". Use sentence case.
- In an upgrade guide, make a migration with `make:migration` and give the file's body. Never write a date in its name: migrations run in name order, so a fixed date can run before the migration that creates the table, and `migrate` then fails on every empty database.
- Keep to H2 and H3. Under a heading, write a sentence before any code or table.
- A page answers one subject. If it grows past about 2,500 words, look for a second subject in it.
- In `## Available methods`, write `Option | Rust | Go | PHP | Does`. A reader gets `Option | Method | Does` with their language's names, and no row whose cell is empty for them. Keep a method's variants and its opt-out on one row. Leave the cell empty where a language has no such method.
- Any table may have a column for each language, headed `Rust`, `Go` and `PHP`. In the other columns, put a name that differs between the languages in [spans](#language-blocks-and-spans).

## Demos

Put a demo right under the code of every method that changes what the user sees. Show the state that the method is about: the list open, the filters open, the modal open, the error on the field, the column's cells.

- Two methods that look the same share a demo. A method with nothing to see, such as a delay or a limit, has none.
- Show only the field, column or widget in question, with enough around it to make sense. Never draw a whole form to show one field.
- Choose values that make the effect obvious. A demo of grouping needs two groups.

See [live previews](shop.md#live-previews) for how to make one.

## Files and navigation

`docs/meta.json` orders the sections and each folder's `meta.json` orders its pages, with a title and separators such as `---Available fields---`. List each page once, without its extension. A section's first page, `index.md`, has the section's title, which search and the browser's tab show, and `index` in the folder's `meta.json` is the word that the menu shows for it, such as "Introduction".

Write `docs/<section>/<page>.md` once for every language. `scripts/docs-pages.mjs` renders it for Rust, Go and PHP. `docs/shared` is the guide for building a renderer. Its pages name no backend language, so they have no language blocks, includes, previews or `api`.

If an entire page differs between the languages, use `<page>.rust.md`, `<page>.go.md` and `<page>.php.md` with the same title and type.

`docs/known-missing.json` lists what a language doesn't have yet, each with its `language`, its `page` and the roadmap `task` that writes it. With `section`, the ID of a heading, only that section waits. The language's rendering leaves out a page or a section that is listed, and a link to it keeps its text alone. When you write one, take off its entry. A language has no guide to its first release or to one before it, and those need no entry: `guidesFrom` in `scripts/docs-pages.mjs` holds the first.

### Front matter

```yaml
---
title: Select
description: Let your team choose one or more options from a list.
type: reference
related:
  - forms/relationship-select
  - forms/validation
filament: Select
api:
  rust: halogen::form::Select
  go: halogenhq.dev/halogen/form.Select
---
```

`title` is the page's H1, and its name in the menu unless the folder's `meta.json` has an `index` for it. `description` is one sentence for search. `type` is `tutorial`, `how-to`, `explanation` or `reference`. `related` and `prerequisites` take paths from the docs root. `filament` names the equivalent Filament concept and `api` each language's item. Leave out unused keys.

### Language blocks and spans

```md
You may add a search box using the :rust[`searchable`]:go[`Searchable`]:php[`searchable`] method:

:::go
Pass the constants in the order you want to show them.
:::
```

Use adjacent spans for names and short phrases. Use blocks for sentences, lists and steps that differ. Keep H2 and H3 headings outside blocks, since every rendering needs the same headings in the same order. In an upgrade guide, put a section that not every language needs whole in a block of each language that does, its heading included. Never write one that says there is nothing to change. Put a `:::warning` inside a longer fence, such as `::::go`. Never nest language directives.

### Renderers

A page's address names its language and never the renderer. Where the frontend code differs, the page shows a tab for each renderer. `scripts/docs-pages.mjs` writes the tabs for every public package of `packages/` that has `stubs/`, so adding a renderer changes no page. With one renderer there is no tab.

- Write "your component", "the panel's renderer" and "the renderer's package" in the text. Name a renderer only where it is the subject.
- [Include frontend code](#frontend-samples) that uses a renderer.
- In a command or a stylesheet, write `{renderer}` for its name, as in `cargo add halogen-{renderer}`.
- Never say that a language or a renderer is planned, in progress or unreleased. A page or a section that a language lacks is left out through `known-missing.json`.

Read every rendering with `read(source(page, language), language)` from `scripts/docs-pages.mjs`. Each must read as if it were written for that language alone.

### Links

- Link by relative filename, such as `../widgets/stats.md#comparing-periods`. Link a prerequisite where the reader needs it.
- Fumadocs makes an ID of a heading: lowercase words joined by hyphens. Set one that must stay with `## Comparing periods [#ranges]`.
- Link a repository file with `https://github.com/halogenhq/halogen/blob/main/<file>`.
- Outside the docs, link a page as `https://halogenhq.dev/<language>/docs/0.x/<section>/<page>#<id>`, without the language for `shared`.
- When a slug or an ID changes, search the whole repository for it.

## Samples

Include Rust, Go and PHP from the [three Shops](shop.md#sample-files), one after the other. Never type a Rust, Go or PHP fence on a page. Commands, configuration, output and code that every renderer shares stay in fences.

```md
::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/5]{meta='title="src/admin/resources/customers.rs" preview="An open Country select with its countries under North America and Europe."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/5]{meta='title="admin/customer_forms.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/5]{meta='title="app/Admin/CustomerResource.php"'}
```

- `title` is the file in the reader's application. `preview` is the demo's alt text, only on the Rust include. The other languages show the same demo, so their samples declare the same thing. Describe the labels and values it shows.
- Show the few lines that matter. Show a whole resource only where the reader needs all of it.
- A sample that adds a method to a panel starts after the line that picks the renderer, and shows only the methods. Show the whole panel where the reader writes the file for the first time.
- Mark a rejected Rust case with `lang="rust,compile_fail"` and quote its `.stderr` in a `text` fence.

### Frontend samples

Keep a component, its registration and the packages it needs in `packages/<renderer>/samples/<page>/`, laid out as the reader's `resources/js/`. Every renderer has a file of the same name, with its own extension:

```md
::include[../../packages/{renderer}/samples/widgets/index/halogen/components/packing-line.{ext}]{meta='title="resources/js/halogen/components/packing-line.{ext}"'}
```

Write `{renderer}` and `{ext}` as they are. `npm run test:docs` names each sample that a renderer lacks and each file that no page includes. `npm run types:check --workspace @halogenhq/react` checks the types. A sample that imports a component's props reads them from Rust Shop's `resources/js/halogen`, so add its JSON Schema there and run `npm run props:types`.

## Check the pages

Run `npm run test:docs`. It checks navigation, front matter, directives, headings, regions, diagnostics, demos and links. Run the [checks for the samples](shop.md#checks) you changed. Leave the search copies that `scripts/docs.mjs` builds to CI.
