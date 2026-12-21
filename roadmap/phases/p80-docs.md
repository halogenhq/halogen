# P80: The docs, restructured and a third as long

- **Status:** in progress
- **Effort:** nine tasks in four rounds, one pull request per section
- **Source:** the maintainer's request of 2026-12-21, two reports and D89:
  - `roadmap/research/docs-2026-12-21-external.md`
  - `roadmap/research/docs-2026-12-21-audit.md`
- **Milestone:** M7
- **Depends on:** D89
- **Priority:** must-v1
- **Goal:** both languages' trees follow one outline of 13 sections and about 130 pages, at a third of today's words. Every API stays findable, every sample still runs, and every old URL redirects.

**Binding rules.**

- Each page is rewritten whole, as one account of the current state, under `writing-halogen-docs`.
- Each language keeps its own page. A lane writes a page's Rust and Go versions in the same pull request, with the same slug, headings and sidebar place, and shapes each for its language's readers.
- A section moves in one pull request, with its samples' regions, its frozen preview scenes, its links and its redirects. Nothing is left half in the old outline.
- The checks that pass today keep passing:
  - the samples run;
  - the regions resolve;
  - the scenes match their builders;
  - links and anchors resolve;
  - the dev server's search cases pass.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T80.0 | **The outline.** Each new page with its slug, type, title and word budget, the old pages it absorbs (Rust, Go and shared), the samples, regions and scenes that move with it, and its redirects. It is drawn from the external report's R2 and the audit's merge map. | `roadmap/phases/p80-outline.md` | done |
| T80.1 | **The tooling for the move.** The site writes `_redirects` from `docs/redirects.json`, per language and version and for each Markdown copy. The docs' checks accept the outline's rename rule for absorbed pages' regions. `writing-halogen-docs` takes the feature-page template, the word budgets and the outline in place of its `outline.md`. | `docs/redirects.json`, `rust/examples/shop/tests/docs_pages.rs`, Go Shop's docs test, `.agents/skills/writing-halogen-docs`, `halogenhq/website` | todo |
| T80.2 | **Get started, Reference, and Test and deploy.** The tutorial in four chapters. One page for performance. The testing pages without the API listing, which link `halogen::testing` and `halogentest`. The diagnostics in Laravel's rule-list form: a code, one sentence and the fix. | those sections in both trees, from `getting-started`, `concepts`, `tutorial`, `testing`, `deployment` and `reference` | todo |
| T80.3 | **Panels, Resources and Tables.** Layouts, pages, notifications and realtime fold into Panels. The columns go by family, the filters on one page, and the editable cells on one page. | those sections in both trees and their samples | todo |
| T80.4 | **Forms, Infolists, Actions and Widgets.** A page per large field, and a family page for the small ones. The common field and column options go on their basics pages, and the setter grammar on one page. | those sections in both trees and their samples | todo |
| T80.5 | **Users and access, AI and APIs, Extend, and the renderers' area.** Tenancy folds into Users and access. The integrations and the shared client pages fold into AI and APIs. The plugin reference goes. Renderer and protocol pages go to their own area. | those sections in both trees and `docs/shared` | todo |
| T80.6 | **Upgrade guides.** 0-5 and 0-4 in D89's form, in each language. Older guides stay in their versioned docs and `CHANGELOG.md`. | `docs/rust/upgrade`, `docs/go/upgrade` | todo |
| T80.7 | **Links and redirects outside the docs.** Code, the doctor's output and the boot errors with their tests, the READMEs, the skills, plugin READMEs and the plugins' `built-in.toml`, and the site's blog and data all point at each page's home. Every moved slug, and each slug's Markdown copy, has a redirect for `main` and `0.x`. | the links found by the audit, `docs/redirects.json` | todo |
| T80.8 | **0.x.** The finished trees are ported to `release/0.5`, and the site reads `0.x` from that branch. | `release/0.5`, `halogenhq/website` | todo |

**Order.**

1. T80.1 runs first.
2. T80.2 to T80.5 follow, at most three lanes at a time.
3. T80.6 and T80.7 come after the sections.
4. T80.8 comes last.

**Later.** Two things are left for later:

- Generate the catalogues from code: diagnostics, compile errors, commands, events and configuration.
- Give every builder method a one-line summary and an example in rustdoc and godoc.

**Record**
