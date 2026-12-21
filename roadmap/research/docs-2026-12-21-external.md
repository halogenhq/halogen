# How the best framework docs are built, and what Halogen should take

Research for the restructure and rewrite of halogenhq.dev. Measured on 2026-12-21.

## Method

- Words are whitespace tokens after front matter and HTML comments. "Prose" drops fenced code blocks and Halogen's `::include[...]` sample directives. Pages under 40 words (nav stubs) are dropped from medians in the normalized run.
- Script: `the research folder's measure.py`. Raw results: `m-*.json` beside it.
- Halogen's samples come from Shop through `::include`, so its counts are almost all prose (code share 5%). Other sources inline their code (14% to 46%). Compare Halogen against the **prose** columns.
- Sources and commits:
  - Filament 6.x `e30644b8` and 5.x `1222f4974`: `.claude/references/filament-6.x/docs`, `packages/*/docs`
  - laravel/docs 13.x `003cfc0`: `ext/laravel-docs` (a local clone)
  - Laravel Rust `93222d0f`, Laravel Go `acdf46ef`: `.claude/references/laravel-{rust,go}-framework/docs`
  - Inertia 3: inertiajs/docs `f7304aa`, `ext/inertia-docs/v3`
  - shadcn/ui `b37b8de`: `.claude/references/ui/apps/v4/content/docs`
  - TanStack Table v9 `3535584`: `.claude/references/table/docs`
  - Refine `2352eb5`: `.claude/references/refine/documentation/docs`
  - React-Admin `8ffe498`: `.claude/references/react-admin/docs`
  - Svelte `584a292`: `ext/svelte/documentation/docs`
  - Tailwind (tailwindcss.com) `7f92c22`: `ext/tailwind/src/docs`
  - Tokio website `71cdb38`: `ext/tokio-website/content/tokio`
  - Diátaxis `6834e5d`: `ext/diataxis/source`
  - Stripe: live pages, https://docs.stripe.com/api/customers/create, https://docs.stripe.com/upgrades, https://docs.stripe.com/changelog
- `ext/` means `the research folder's ext/`.

## 1. Comparison

| Source                            | Nav sections / pages                                                                    | Words (prose)     | Median words (prose)               | p90   | Longest page                                      | Feature-page layout                                                                                                                                                                                               |
| --------------------------------- | --------------------------------------------------------------------------------------- | ----------------- | ---------------------------------- | ----- | ------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Halogen Rust**                  | 23 sections in 6 bands / 296                                                            | 324,876 (300,687) | 735 (700)                          | 2,187 | 9,883 `docs/rust/upgrade/0-4.md`                  | One sentence, sample + preview, "Binds to", options **table**, then an H3 per option with a docs.rs link line, Testing, See also                                                                                  |
| **Halogen Go**                    | 23 / 294                                                                                | 337,945 (318,323) | 845 (832)                          | 2,233 | 6,625 `docs/go/testing/reference.md`              | Same headings as Rust                                                                                                                                                                                             |
| **Halogen shared**                | 1 / 37                                                                                  | 58,401 (55,765)   | 1,374 (1,208)                      | 2,974 | 6,263 `docs/shared/pages.md`                      | Reference prose                                                                                                                                                                                                   |
| Filament 6.x                      | 20 top-level entries, 15 of them groups (7 package groups at `docs/04-_PACKAGES`) / 168 | 274,427 (216,736) | 1,005 (762)                        | 4,041 | 10,291 `packages/forms/docs/01-overview.md`       | `## Introduction`: one sentence, smallest code, screenshot. Then one H2 per setter ("Setting the HTML input type"), each code + screenshot + shared `<UtilityInjection>` note. No options table, no API reference |
| Laravel 13.x                      | 11 / 106 (`documentation.md`)                                                           | 451,490 (340,516) | 2,942 (2,302)                      | 9,643 | 18,427 `queues.md`                                | One page per subsystem, TOC list at top, prose sentence then code, H2/H3 by task. Rule lists as an index plus an H4 per item of 1 to 2 sentences (`validation.md` "Available Validation Rules")                   |
| Laravel Rust                      | 12 / 69                                                                                 | 214,825 (165,595) | 2,357 (1,896)                      | 6,019 | 13,916 `docs/ai.md`                               | Laravel's format. 27 docs.rs links in 71 pages                                                                                                                                                                    |
| Laravel Go                        | 11 / 68                                                                                 | 231,270           | 2,718 (2,163)                      | 6,634 | 11,143 `docs/validation.md`                       | Same. 8 pkg.go.dev links                                                                                                                                                                                          |
| Inertia 3                         | 7 / 53 (`docs.json`)                                                                    | 75,773 (40,942)   | 1,099 (535)                        | 2,726 | 7,139 `v3/the-basics/forms.mdx`                   | One sentence, then `<CodeGroup>` with Laravel Rust, Laravel Go and Laravel PHP tabs. H2 per capability. Language-specific prose in inline `<RustSpecific>`/`<GoSpecific>`/`<PhpSpecific>` spans                   |
| shadcn/ui (Radix base)            | 12 / 154 (387 across 3 bases + changelog)                                               | 118,528           | 516 (290)                          | 1,910 | 4,242 `helpers/ai-sdk.mdx`                        | Front matter `links: doc, api`. Live preview first, Installation, Usage (minimal code), Composition tree, then H2 per example (one sentence + preview), "API Reference: see Radix" (1 line)                       |
| TanStack Table v9                 | 16 config sections / 1,262 files (693 generated reference, 551 per-framework copies)    | 512,411           | guides + React guides: 1,218 (884) | 2,545 | 5,690 `framework/react/guide/migrating.md`        | "Examples" link first, then setup code, H2/H3 per feature. Generated TypeDoc reference per function                                                                                                               |
| Refine (core, no UI integrations) | 17 groups / 160 (466 all)                                                               | 194,043           | 723 (388)                          | 3,019 | 9,044 `data/packages/rest-data-provider/index.md` | Usage, feature H2s, `## Properties` with an H3 per prop, then `## API Reference` with a generated `<PropsTable>`                                                                                                  |
| React-Admin                       | 18 groups / 289 nav entries, about 80 flagged "beginner"                                | 415,190 (258,996) | 811 (516)                          | 3,071 | 11,755 `DatagridAG.md`                            | One sentence + video, `## Usage` code, `## Props` **table** (Prop, Required, Type, Default, Description), then an H2 per prop of 1 to 3 sentences + snippet. "Also accepts the common input props" link           |
| Svelte                            | 9 / ~100 (72 hand-written)                                                              | 56,983            | 265 (204)                          | 1,515 | 6,881 `07-misc/07-v5-migration-guide.md`          | One sentence, then code. Short H2s. Reference modules and compiler errors generated (`98-reference/.generated`)                                                                                                   |
| Tailwind v4                       | 18 / ~178                                                                               | 129,522           | 407 (345)                          | 1,004 | 13,541 `hover-focus-and-other-states.mdx`         | `<ApiTable>` quick reference first, then `## Examples`: one sentence + live example + code. Shared blocks (`<ResponsiveDesign>`, `<UsingACustomValue>`) reused across pages                                       |
| Tokio                             | 2 (Tutorial 11, Topics 6) / 19                                                          | 28,357            | 1,271 (851)                        | 3,298 | 3,906 `tutorial/async.md`                         | Narrative tutorial building one app. API lives on docs.rs (140 docs.rs links in 17 pages)                                                                                                                         |
| Stripe API reference              | Guides, API reference and Changelog are separate sites                                  | not measured      | short                              |       |                                                   | Endpoint: one-line description, request and response on the right, `Parameters` list (name, type, required/optional, 1 to 3 sentences), nested params collapsed until opened, `Returns`                           |
| Diátaxis site                     | 23 pages                                                                                | 24,260            | 947 (599)                          | 2,478 | 2,774 `tutorials.rst`                             | Framework, not a product                                                                                                                                                                                          |

### Totals that matter

- Prose words: Halogen 674,775 (Rust 300,687, Go 318,323, shared 55,765). Filament 6.x 216,736. Laravel 13.x, the whole framework with its packages, 340,516. Laravel Rust 165,595. React-Admin 258,996. Inertia 3, three server languages, 40,942.
- Halogen ships 627 pages. Filament 168, Laravel Rust 69, Inertia 53.
- Halogen's builder pages are **not** where the bulk is. Rust forms 47,563 words over 40 pages against Filament's forms 65,389 over 23. Rust Select 2,834 words against Filament's 6,466, Repeater 2,782 against 5,389, FileUpload 2,145 against 5,438. TextInput and Toggle are the exceptions: 3,513 against 1,786, and 654 against 528.
- The bulk is elsewhere, in Rust alone:
  - upgrade 26,036 words in 5 pages (Filament 4,046 in 1)
  - reference 27,669
  - testing 19,122 in 19 pages (Filament 9,686 in 8)
  - integrations 13,050, concepts 12,201, deployment 11,815 in 11 pages (Filament 1 page), plugins 11,603 (Filament 4,432), extending 10,820
- **Rust and Go duplicate each other.** Over the 294 page pairs, 60% of a Rust page's words appear in the same order in its Go page (difflib over word lists, samples removed). That is about 190,000 duplicated words, written and reviewed twice.
- **Options are listed three times.** 66 Rust pages have `## Options`. Their 851 table rows sit beside 878 H3 sections per option. The H3 median is **25 words** of prose, and 694 of them (79%) hold 40 words or fewer, so they restate the row. There are also 439 separate "`x` on docs.rs" link lines.
- **Fixed sections on every page:** 284 `## See also`, 73 `## Testing`, 31 `## Why it works this way`, 26 `## Troubleshooting` (Rust).
- **Upgrade changes are long.** Words per change, median:
  - Laravel 13: 57 (29 changes, 2,193 words)
  - Laravel Rust v0.4: 62 (7 changes, 706 words)
  - Filament 6: 210
  - Halogen Rust 0.4: 122, over 61 changes and 9,403 words
  - Halogen Rust 0.5: 420; Halogen Go 0.5: 475

## 2. Notes per source

**Filament 6.x** (`docs/`, `packages/*/docs/`)

- Nav: Introduction (7), Getting started (1), Resources (13), packages (Tables 23, Schemas 9, Forms 23, Infolists 9, Actions 12, Notifications 3, Widgets 4), Panel configuration (1), Navigation (4), Users (3), Styling (4), Advanced (7), Testing (8), Plugins (5), Components (30 Blade components, median 297 words), Deployment (1), Upgrade guide (1).
- 30 pages run past 3,000 words. Halogen Rust has 15.
- Common field options sit once in `packages/forms/docs/01-overview.md` (label, hint, default, disabled, hidden, extra content, utility injection, lifecycle, a cookbook, relationships), and field pages stay short. That overview reaches 10,291 words because it mixes four kinds of content.
- Reuse is data driven. `<UtilityInjection set="formFields">` is used 636 times and renders from one `docs/utility-injection.json`. `<AutoScreenshot>` is used 727 times.
- Callouts: 135 `[!NOTE]`, 121 `[!WARNING]`, 65 `[!TIP]`.
- Security is one page, `docs/09-advanced/06-security.md` (5,519 words), plus inline warnings.
- No Diátaxis split and no API reference. Prose carries every signature.
- Upgrade guide (`docs/14-upgrade-guide.md`, 4,046 words) runs in this order:
  1. Run the `filament/upgrade` script.
  2. Do the manual steps.
  3. Check the changed defaults.
  4. Use the migration tables "as a reference for code the script leaves unchanged".
- The 5.x guide is 337 words. Only majors get a guide.

**Laravel 13.x** (`ext/laravel-docs`)

- Few, long topic pages, read through a TOC at the top of each page.
- Upgrade (`upgrade.md`, 2,375 words) covers one version only:
  - an index of changes by High, Medium and Low impact
  - "Estimated Upgrade Time: 10 Minutes"
  - "Upgrading Using AI" (Boost's `/upgrade-laravel-v13` command)
  - per change: an H4, `**Likelihood Of Impact: Low**`, 1 to 3 sentences, minimal code
- API reference (api.laravel.com) is linked 60 times in 108 pages. The docs never repeat signatures as lists.

**Laravel Rust / Laravel Go**

- One language per docs tree, in Laravel's format: 12 sections and 69 pages (Rust), 11 and 68 (Go).
- `docs/upgrade.md` (2,244 words) covers v0.2 to v0.4 on one page. Per change: an H4 that states the change, 1 to 3 short paragraphs, a Before/After table where APIs moved, and `**What to search for:**` with the exact strings and directories. Breaking changes are split from "Behavioral changes and optional cleanups".
- Go's `upgrade.md` is 2,783 words.

**Inertia 3** (`ext/inertia-docs`)

- Serves Laravel Rust, Laravel Go and Laravel PHP from **one page per topic**:
  - 25 of 53 pages carry Rust code, and 388 `<CodeGroup>` blocks in all
  - 113 `<RustSpecific>`, 110 `<GoSpecific>` and 127 `<PhpSpecific>` inline spans
  - the reader's language choice persists in localStorage (`snippets/rust-specific.jsx`)
  - React, Vue and Svelte switch the same way
- Nav: Getting Started 3 (incl. upgrade), Installation 3, Core Concepts 3, The Basics 15, Data & Props 12, Security 4, Advanced 13.
- Upgrade guide: `v3/getting-started/upgrade-guide.mdx`, 1,900 words. It runs What's New (cards), Upgrade Dependencies, Breaking Changes (one H3 each), Other Changes, and links to the legacy v2 docs.
- Mintlify's contextual menu offers copy as Markdown, open in Claude or ChatGPT, and MCP (`docs.json` `contextual`).

**shadcn/ui**

- The shortest component pages measured (Select: 312 words). Preview first, examples as one sentence + live preview.
- The API reference is one line linking to Radix or Base UI, also declared in front matter (`links.api`).
- It copies each component page per base library (`components/radix`, `base`, `aria`, 68 each; `message-scroller.mdx` is 2,961 words three times). That duplication is the cost Halogen pays with two editions.

**TanStack Table v9**

- Shared core guides (14), then per-framework feature guides (19 per framework).
- API reference is generated by TypeDoc (693 pages, median 66 words) from source doc comments.
- The per-framework guides are near copies. React `sorting.md` is 3,401 words, Vue's 3,466, with 351 differing tokens. The migration guide is copied 8 times (3,600 to 5,700 words each).

**Refine**

- A separate "Guides & Concepts" group (21 pages, median 1,272 words) for explanation.
- Reference pages per hook end in a generated `<PropsTable module="@refinedev/core/useList">`.
- Migration guides of 3,000 to 5,000 words lead with `npx @refinedev/codemod`.

**React-Admin**

- Nav follows the screens a user builds (List Page 34, Creation & Edition Pages 31, Show Page 11, Fields 27, Inputs 38) after "Guides & Concepts" (13).
- A **Beginner Mode** switch in `navigation.html` hides about 210 of 289 entries; only the ~80 marked `beginner` remain.
- Component pages pair a props table with a short H2 per prop (TextInput 686 words).
- `Upgrade.md` is one page per major with a TOC (6,884 words).

**Svelte**

- Short concept pages: `$derived` is 784 words and opens with one sentence and code.
- Reference is generated: module pages use a `> MODULE: svelte/reactivity` directive, and compiler and runtime errors and warnings are built from the compiler's message source into `98-reference/.generated/`.
- The interactive tutorial is a separate product.
- The v5 migration guide is 6,881 words and points to `npx sv migrate svelte-5`.

**Tailwind**

- Utility pages open with a generated `<ApiTable>`, then examples.
- Shared prose is components (`<ResponsiveDesign>`, `<UsingACustomValue>`, `<CustomizingYourSpacingScale>` imported in `padding.mdx`), written once.
- `upgrade-guide.mdx` (3,553 words) opens with `npx @tailwindcss/upgrade`.

**Tokio**

- A tutorial that builds one mini-Redis across 11 chapters, plus 6 topic pages.
- All API facts are links to docs.rs (140 links). The prose never lists signatures.

**Stripe**

- API reference entry: one-line description, the request and the response first, then `Parameters` (name, type, "optional" or "required", short description). Nested objects are collapsed until asked for. Then `Returns`.
- Upgrades are split in two:
  - one how-to page (`/upgrades`) for the procedure
  - a changelog table (Title, Affected Products, `Breaking`/`Non-breaking`, Category) whose entries each get a page with `What's new`, `Why is this a breaking change?`, `Impact`, `Changes` (a table per SDK language) and `Upgrade` (numbered steps)
- The changelog can be filtered to the APIs the account uses (`?api_usage=true`).

**Diátaxis** (`ext/diataxis/source`)

- Four kinds: tutorial, how-to, reference, explanation.
- Reference: "Describe and only describe", "Adopt standard patterns", "the structure of the documentation should mirror the structure of the product", examples allowed (`reference.rst` lines 60 to 108).
- Process: "It certainly does not mean that you should create empty structures for tutorials/howto guides/reference/explanation ... Don't do that." "Diátaxis changes the structure of your documentation from the inside" (`how-to-use-diataxis.rst` lines 25 to 40).

### What is clearly better than the rest

1. **Inertia 3's single source for Laravel Rust, Go and PHP.** Same ecosystem, same audience, one page per topic, with language-specific code and prose switched in place.
2. **Laravel's upgrade entry.** "Likelihood Of Impact", an impact index and an estimated time. Laravel Rust adds "What to search for".
3. **React-Admin's props table plus short per-prop sections**, and its Beginner Mode for progressive disclosure.
4. **Generated reference.** Svelte's errors and warnings, TanStack's TypeDoc, Refine's PropsTable, Tokio's and shadcn's link-out to the real API reference.
5. **Written-once shared blocks.** Filament's `UtilityInjection` JSON, Tailwind's content components.
6. **Stripe's collapsed nested parameters** and its upgrade split into procedure and per-change entries.

## 3. Recommendations for Halogen

### R1. One source for both languages, rendered per language

Write each page once in MDX with language blocks, and render it at `/rust/docs/...` and `/go/docs/...`. Shared contract pages stay language-free. Use a persisted tab group only where both languages must sit side by side; Fumadocs 16.20.1 `Tabs` has `groupId` and `persist`, checked in `halogen-website/node_modules/fumadocs-ui/dist/components/ui/tabs.d.ts`. Keep whole-page language variants only for procedures that differ: installation, test setup, deployment, packaging (D63's † pages).

Evidence:

- 60% of each Rust page's words appear in order in its Go twin, about 190k duplicated words.
- Inertia 3 serves the same two Laravel languages plus PHP from one page. It uses 388 CodeGroups and about 350 inline language spans across 53 pages.
- TanStack and shadcn show what per-variant copies cost: 8 copies of a 5,700-word migration guide, and 3 identical 2,961-word pages.
- Laravel PHP is next (P78). Editions would mean three copies.

This reverses the "source" part of D63. Its "Go half wouldn't exist" reason has lapsed: the only Rust pages with no Go page are `upgrade/0-2` and `0-3`. Rendering per language keeps D63's URLs, and keeps each reader's page whole.

### R2. Thirteen sections, about 130 pages in all, one sidebar

Evidence:

- Laravel: 11 sections, 106 pages. Laravel Rust: 12 and 69. Inertia: 7 and 53. Filament: 15 groups and 168 pages. Svelte: 9 and about 100.
- Halogen: 23 sections and 627 pages (296 + 294 + 37).
- Diátaxis says reference mirrors the product. React-Admin's nav by screen (List, Edit, Show) suits a panel.

Proposed shape (sources merged in brackets):

| Band    | Section          | Pages | From                                                                                                                                                          |
| ------- | ---------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Start   | Get started      | 8     | getting-started 10 + tutorial 11 (down to 4) + concepts 9 (down to 2): introduction, installation, tutorial, how a panel works, coming from Filament, upgrade |
| Build   | Panels           | 9     | panels 16 + pages 3 + notifications 5 + realtime 6 + themes                                                                                                   |
|         | Resources        | 12    | resources 26                                                                                                                                                  |
|         | Forms            | 20    | forms 40 + layouts 8: a page per large field, family pages for small ones                                                                                     |
|         | Tables           | 16    | tables 35: columns by family, filters by family                                                                                                               |
|         | Infolists        | 5     | infolists 10                                                                                                                                                  |
|         | Actions          | 8     | actions 15                                                                                                                                                    |
|         | Widgets          | 4     | widgets 6                                                                                                                                                     |
| Run     | Users and access | 10    | users-and-access 15 + tenancy 6                                                                                                                               |
|         | AI and APIs      | 7     | integrations 10 + shared http-api, ai-tools, connect-clients                                                                                                  |
|         | Extend           | 10    | extending 8 + plugins 5 + shared custom components, elements, render hooks, themes                                                                            |
|         | Test and deploy  | 10    | testing 19 (down to 6) + deployment 11 (down to 4)                                                                                                            |
| Look up | Reference        | 8     | Filament map, commands, configuration and env, diagnostics (generated), events, databases, glossary, API links                                                |

- Renderer-author material (`shared/renderer-contract`, `element-contract`, `write-a-renderer`, `frontend-conformance`, `asset-module-contract`, `assistant-protocol`: 12,042 words) goes to a "Renderers and protocols" area outside the user sidebar. Filament keeps no such section; its Blade components are user API.
- Group small siblings into family pages. Toggle is 654 words in Halogen, 528 in Filament and 186 in React-Admin (`BooleanInput.md`).

### R3. Page length budget, in prose words, since samples are included

- Feature or reference page: median ≤ 500 words, max 1,200.
  - Evidence: Inertia median prose 535, React-Admin 516, shadcn 290, Svelte 204, Filament 762.
- How-to: ≤ 800.
- Explanation: ≤ 1,200.
- Tutorial chapter: ≤ 1,500.
  - Evidence: Tokio's chapters, median prose 851, max 2,135 prose.
- Upgrade guide: ≤ 2,000 per minor.
  - Evidence: Laravel 13 is 2,375 words, Inertia v3 1,900, Laravel Rust v0.4 706.
- No page over 2,000 prose words: split it, or move the lookup part to generated reference.
- Whole site: ≤ 220k prose words, about a third of today's 675k. Filament's whole site is 217k prose for one language. Laravel Rust's is 166k.

### R4. Feature-page template

```
---
title: TextInput
description: one line (search, llms.txt, dev MCP)
type: reference
filament: TextInput
api: { rust: "halogen::form::TextInput", go: "form.TextInput" }   # site renders the two links once, like shadcn's links.api
related: [...]                                                      # site renders See also; no hand-written block
---
One sentence: what it edits and what it binds to.

<smallest Shop sample + live preview>

<Rust>Binds to ... ; misuse fails to compile.</Rust><Go>Binds to ... ; Register reports misuse.</Go>

## Options
| Option | Rust | Go | Does |          one clause per row; method names link to docs.rs / pkg.go.dev anchors

## <Task in words>                         only for options that need a sample or a caveat: 1 to 3 sentences + sample
> [!WARNING] only where a user can expose data or lose it
<details>Compiler or boot rejection</details>   optional
```

What comes first, by evidence:

- Filament: one sentence, code, screenshot.
- shadcn: preview.
- React-Admin: one sentence, video, Usage code.
- Svelte: one sentence, code.

No source opens with a "Binds to" or "Compiles only on" block; keep it to one line.

Drop on feature pages:

- `## Testing` (73 pages). Filament, Laravel and React-Admin keep testing in its own section.
- `## See also` (284). Render it from `related`.
- `## Why it works this way` (31). Rationale goes to one explanation page per section (Diátaxis; Refine's "Guides & Concepts").

### R5. Present options as one table, with a section only when a row is not enough

- Today 79% of the 878 per-option H3s are ≤ 40 words and restate one of 851 table rows. 439 more lines only link to docs.rs.
- React-Admin uses a table plus short per-prop H2s. Tailwind puts an API table first. Stripe uses one parameter list. Laravel's rules index has one H4 per rule of 1 to 2 sentences.

Rules:

- The table is the canonical list. Keep at most about 6 to 10 task sections per page, named by task in words (D63's neutral headings).
- Put a setter's grammar variants in one row (`default`, `default_with` / `Default`, `DefaultFunc`; `hidden_on`, `hidden_when`, `hidden_for`). Explain the grammar once on a "Setter grammar" page, linked from every table header.
  - Filament's single `UtilityInjection` data file, reused 636 times, is the precedent for writing that once.
- Drop the "Takes" column. The suffix already says closure, expression, ability or operation, and the method link goes to the signature.
- Common options (label, hint, default, hidden, disabled, required, columns, authorization) live once on Field basics and Column basics. Each field's table lists only its own options plus "and the common field options" (React-Admin: "also accepts the common input props").

### R6. Where detail goes

- **Security:** one Security page holds the model and the reasoning. Feature pages carry a `[!WARNING]` only when an option or default can expose data. Evidence: Filament has 1 page of 5,519 words plus 121 warnings.
- **Wire detail** (JSON Schema `writeOnly`, the 2^53 integer rule, gzip sizes, prop names): the shared contract pages. The feature page states the visible effect in one clause.
- **Benchmarks:** none of the measured docs carry benchmark results. "Benchmark" appears only as Laravel's `Benchmark` helper in `helpers.md`. Move `concepts/performance.md`'s "The benchmark" section (about 160 lines of its 5,367 words) to the bench report or the blog. Keep a short "making a slow list fast" how-to.
- **Edge cases:** collapsed `<details>`, as Halogen already does for compiler rejections and as Stripe collapses nested parameters.
- **Rationale:** one explanation page per section.
- **Advanced material:** at the bottom of its section, or behind a beginner filter. React-Admin's Beginner Mode keeps about 80 of 289 entries. Fumadocs can mark pages in `meta.json` and filter the sidebar.

### R7. Upgrade guide format

- One page per minor, single source for both languages. Keep the supported minors in the nav, the current one and the one before. Older guides live in the versioned docs and `CHANGELOG.md`.
  - Laravel keeps one guide per docs version. Inertia links to the legacy docs.
- Order:
  1. An estimated time (Laravel).
  2. The version bumps.
  3. "The compiler and boot report these": one Before → After table with a Rust column and a Go column. Laravel Rust's `Ulid` table is the model. Filament 6 likewise keeps renames in tables, not prose.
  4. "Check by hand": only the silent changes in behaviour, data or security, each with:
     - an H3 that states the action
     - `Impact: High | Medium | Low`
     - 1 to 3 sentences
     - a minimal diff
     - `Search for:` with exact strings
- Open with an impact index (Laravel).
- Target ≤ 80 words per change at the median (Laravel 57, Laravel Rust 62; Halogen today 122 to 475) and ≤ 2,000 words per guide (Halogen today 4,815 to 9,883 per language).
- If the dev MCP server or a console command can apply the renames, lead with it. Every peer that ships a tool does: Filament's `filament-v6` script, Laravel Boost's `/upgrade-laravel-v13`, `npx sv migrate`, `npx @tailwindcss/upgrade`, `@refinedev/codemod`.

### R8. Leave signatures to docs.rs and pkg.go.dev

Evidence:

- Tokio makes 140 docs.rs links and lists no signatures.
- shadcn's whole API section is one link.
- TanStack generates 693 reference pages from doc comments, Svelte generates its module reference, and Refine generates PropsTables.
- Laravel's prose never lists signatures.
- Halogen already makes 1,270 docs.rs and 1,226 pkg.go.dev links.

Remove:

- Hand-written API listings: `testing/reference` (Rust 5,847, Go 6,625), `reference/server-api` (2,240), `plugins/reference` (Go 4,615), the "Takes" columns, the per-option "on docs.rs" lines.
- Instead, link the module (`halogen::testing`, `halogentest`) and make sure each builder method's rustdoc and godoc has a one-line summary and an example. Laravel Rust's and Go's docs show the same split.

Keep in the docs, because docs.rs cannot show them:

- what an option does in the panel
- which combinations compile
- the Filament name
- a live preview

### R9. Generate catalogues instead of writing them

- Generate the boot diagnostics, compile errors, console commands, events and env and configuration keys from their definitions in code. Svelte builds its errors and warnings pages from the compiler's messages (`98-reference/.generated`).
- Rust's `reference/boot-*.md`, `compile-errors.md`, `commands.md`, `events.md` and `configuration.md` total about 17k hand-written words, all of which drift.
- If generation is not wanted, shorten each entry to Laravel's rule-list form: a code, one sentence, the fix.

### R10. Lead with Filament

- Users know Filament. Keep `reference/filament-map` (3,432 words) and the `filament:` front matter on 178 Rust pages.
- Surface both on every feature page as a "Filament: `TextInput`" line, and put "Coming from Filament" second in Get started.
- No peer has this need. Halogen's audience makes it the shortest path to a page.

## 4. What not to copy from Filament

1. **An H2 per setter**, each with a full code block, a screenshot and boilerplate ("Setting the HTML input mode", "Setting the numeric step", nine "Adding extra content ..." H3s in `forms/docs/01-overview.md`). This makes 30 pages over 3,000 words and pages of 6,000 to 10,000 words (forms overview 10,291, rich editor 9,454, import 6,834). Halogen's typed setter grammar lets one table row do that job.
2. **Overview pages that mix four kinds of content.** `forms/docs/01-overview.md` holds reference (common options), explanation (field lifecycle), how-to ("Reactive forms cookbook") and relationship saving. Diátaxis keeps these apart.
3. **Bool-argument and utility-injection docs.** `->email(FeatureFlag::active())` and 636 "you can inject various utilities" blocks document PHP's dynamic closures. Halogen forbids `bool` setters and types its `_with` closures, so one grammar page replaces all of it.
4. **A screenshot per option** (727 `AutoScreenshot`). That is heavy to keep current. Use one live preview per page, plus previews only for options that change the look.
5. **No API reference, so prose carries every signature.** PHP has no docs.rs. Halogen does, in both languages, and should stop restating what rustdoc and godoc say.
6. **Package-shaped nav.** Separate Schemas, Forms and Infolists sections mirror Composer packages: layouts live under Schemas while fields live under Forms. Halogen ships one crate and one module, so build the nav around what the user builds.
7. **A guide only per major.** Filament breaks only in majors: the 5.x guide is 337 words, 6.x's 4,046. Halogen breaks in minors before 1.0, so it needs Laravel's per-version impact format. Copy Filament's script-first order only once Halogen ships an upgrade tool.
8. **A Components section of UI primitives in the user nav** (30 Blade component pages). Halogen's renderer internals and contracts belong to renderer authors, not to the panel builder's sidebar.
