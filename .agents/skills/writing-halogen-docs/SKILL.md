---
name: writing-halogen-docs
description: Write or review Halogen docs, sidebar entries, Rust and Go renderings, Shop samples, diagnostics, live previews and upgrade guides. Use when changing a page or checking its links and examples.
---

# Write Halogen docs

**Every pass starts with a blank file.** Read the page and both renderings first. Gather the changes, then write the whole page as one account of how the feature works. Never patch or append, including during review, a code change or conflict resolution. Apply the same rule to the files listed in `AGENTS.md`.

Find the subject in the [outline](outline.md). Read the neighbouring pages, the declarations and the tests. Check defaults, limits, policy denials and diagnostics against each implementation. Use [Shop](shop.md) for the reader's application. Follow the [vocabulary](../halogen-components/references/vocabulary.md) and the version of Laravel each Shop resolves.

Write to the developer in the present tense. Never use "now", "new", "no longer" or "previously". Distinguish what you declare from what the panel user sees. Name the actor, the result and the remedy. Use **bold** for controls and code for commands, identifiers, paths and values. Cut sales claims, release narration, repeated summaries and judgements of effort. Avoid em dashes.

## One home for each kind of detail

| Detail | Where to put it |
|---|---|
| A component's effect, valid combinations and visible result | Its feature page or its heading on a family page |
| Shared options and naming | `forms/field-basics`, `tables/column-basics`, `infolists/entry-basics` and `forms/setters` |
| Signatures, bounds and full API lists | Link to docs.rs or pkg.go.dev from the relevant task. `reference/index` maps the packages. |
| Design choices and comparisons with Filament | One explanation per section |
| Security reasoning | `test-and-deploy/security`. Warn at an option that can expose or lose data. |
| Application tests and performance | `test-and-deploy`. Link measurements to The Forge's benchmark reports. |
| Wire names, absent values, nulls, protocols and renderer behaviour | `shared`. Check `contract/v1`, the backend types and the generated types in core. |

Keep edge cases and secondary examples in `<details>` with a descriptive `<summary>`. Use related pages in front matter for further reading. Link a prerequisite where the reader needs it.

## Page templates

Use these prose budgets as guides per rendering, counting tables and excluding samples. Stop as soon as the answer is complete.

| Page | Words | Shape |
|---|---:|---|
| Landing (`index.md`) | 300 to 600 | Start with the first choice, show a small example if useful and group links in sidebar order. |
| Feature or family reference | 500 typical, up to 1,200 | State the effect in one sentence. Show the smallest Shop example and its preview, then one options table. Add task headings only where a row needs more explanation. Give each component in a family its own searchable heading. |
| Lookup reference | Up to 1,200 | Lead with a table or a command. Group flags by task. Give a searchable diagnostic, its cause and the fix. Quote only observed output. |
| How-to | 800 | State the outcome and prerequisites. Give the shortest complete procedure with imports, file locations and a way to check the result. Cover failures beside the step that causes them. |
| Explanation | 1,200 | Start from a decision, follow a concrete request or record, explain the trade-offs and link the tasks. |
| Tutorial chapter | 1,500 | Start from the preceding chapter's Shop. Name steps for visible outcomes. Show complete changes, prove the result with output, a screenshot or a test and link the next chapter. |
| Upgrade guide (`how-to`) | 2,000 | One page per minor for both languages. Open with time and an impact index. Put compiler and boot changes in Before and After tables. For silent changes give impact, what to search for, the fix and verification. Keep the current minor and its predecessor in the sidebar. |

Use `Option | Rust | Go | Does` for options. Keep a setter's variants and opt-out on one row. Explain the effect once. See [Select](../../../docs/forms/select.md), [Stats](../../../docs/widgets/stats.md) and [Commands](../../../docs/reference/commands.md).

## Files and navigation

Write `docs/<section>/<page>.md` once. `scripts/docs-pages.mjs` renders it for Rust and Go. `docs/meta.json` orders the sections by band. Each folder's `meta.json` has a `title` and a `pages` list. List each child folder or page slug once, without a path or extension. Use `index` for the landing page and separators such as `---Guides---` for groups. Keep the outline in that order.

`docs/shared` has its own `meta.json` outside the user sidebar. Its pages name no backend language. Use plain Markdown with labelled fences for browser code, JSON or protocol exchanges. Omit language directives, variants, includes, previews and `api`.

If an entire page needs its own text in each language, use `<page>.rust.md` and `<page>.go.md`. Give each variant front matter with the same title and type. Omit language blocks and spans. List the slug once and leave out `<page>.md`. For a Rust page without a Go counterpart, record its `page` and `phase` in `docs/known-missing.json` under `missing`. An optional `reason` names the dependency. Omit numbered upgrade guides. Remove the entry when both languages have the page.

### Front matter

```yaml
---
title: Select
description: Offer fixed, grouped, dependent or searchable choices and store one value or a list.
type: reference
related:
  - forms/relationship-select
  - forms/checkbox-list
  - forms/expressions
  - forms/validation
filament: Select
api:
  rust: halogen::form::Select
  go: halogenhq.dev/halogen/form.Select
---
```

Supply a title for the site's H1, a one-sentence description for search and a `type` of `tutorial`, `how-to`, `explanation` or `reference`. Write a nonempty body. Keep the front matter valid for every reader.

- `related` and `prerequisites` take paths from the docs root without extensions. Use `forms` for its index and `shared/schema` for a shared page. Check each destination in every applicable language.
- `filament` names the equivalent Filament concept. `api` maps language names to their items. `roadmap` can list phase IDs. Omit unused keys.

### Language blocks and spans

```md
Call :rust[`searchable`]:go[`Searchable`] to filter the choices.

:::rust
Return a label for each value individually.
:::

:::go
Resolve the requested values together in `OptionLabelsFunc`.
:::
```

Use adjacent spans for spellings or short phrases. A bare `:rust` stays text. Use blocks for paragraphs, lists, tables, commands and entire procedures that differ, such as installation or test setup. Put opening and closing fences on their own lines. Around a `:::warning` callout use a longer outer fence, such as `::::go` closed by `::::`.

Keep language directives nonempty, without attributes, block labels or nested language directives. An include inside a block must match its language. Read both results for spacing, punctuation and complete instructions.

### Headings and links

Keep H2 and H3 headings outside blocks. Both renderings of one source need the same heading IDs through H3 in the same order. Fumadocs lowercases words, hyphenates spaces and drops punctuation such as colons. Repeats take `-1`, `-2` and so on. Set a stable ID explicitly, as in `## Compare periods [#ranges]`.

- Link by relative filename, such as `../widgets/stats.md#ranges`, `../shared/schema.md` or `#options`. A relative link to a variant selects the reader's suffix and keeps the fragment. Restrict a link that only one language has to its block or span.
- Link repository files from docs with `https://github.com/halogenhq/halogen/blob/main/<file>`. From Shop and The Forge use relative file links.
- For published links use `https://halogenhq.dev/<language>/docs/0.x/<section>/<page>#<anchor>` or `https://halogenhq.dev/docs/0.x/shared/schema`. Drop the page segment for an index. Use `main` for development links. Agent Markdown adds `/llms.mdx` before the path and `.md` before the fragment.
- Check the destination and heading in the reader's language. When a slug or ID changes, search for it in messages, tests, READMEs, the coverage map, skills, templates and workflows.

## Samples and previews

Include Rust and Go from the [two Shops](shop.md#sample-files). Keep commands, configuration, frontend code and output in labelled fences. Never type a Rust or Go fence on a page.

```md
::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/2]{meta='title="admin/widgets/stats.go"'}
```

Put each include on its own line between blank lines. Pair matching includes outside blocks. The last `#` separates the relative file path from the region. Each rendering keeps its own extension (`.rs` or `.go`) and files common to both. Within `meta`, `title` gives the file in the reader's app. Put `preview` only on the Rust library include. The renderer copies it to the matching region.

Mark a rejected Rust case with `lang="rust,compile_fail"`. Follow it with a `text` fence in the Rust block. Match every quoted error line to the case's `.stderr`. In Go quote the actual compiler or registration error in its own block.

Show a preview for a visible state at rest. Describe its labels and values in the alt text. Use tests for saves and denials. Map the region to its builder in both Shops and [check the frozen scene](shop.md#live-previews).

## Check the pages

Run `npm run test:docs` at the repository root. `scripts/docs-pages.test.mjs` checks navigation, front matter, language coverage, directives, heading order, regions, diagnostics, preview sources and scenes, relative links and anchors. It also checks selected READMEs and repository links to `blob/main`. Verify external URLs separately.

Inspect each rendering with `read(source(page, language), language)` from `scripts/docs-pages.mjs`. Follow failures to the source file and line. Run the [checks for the samples](shop.md#checks) you changed. CI runs the suites and lychee, and `scripts/docs.mjs` builds the search copies from the rendered pages and Shared with includes resolved. Leave those copies to CI.
