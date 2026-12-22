# P80: The docs, written once and a third as long

- **Status:** done
- **Effort:** eight tasks in four rounds, one pull request per section
- **Source:** the maintainer's request of 2026-12-21, two reports and D89:
  - `roadmap/research/docs-2026-12-21-external.md`
  - `roadmap/research/docs-2026-12-21-audit.md`
- **Milestone:** M7
- **Depends on:** D89. T80.1 takes over P79's T79.5, which moves the docs' checks to Node.
- **Priority:** must-v1
- **Goal:** each page is written once and rendered in each language, in 13 sections and about 130 pages. Every API stays findable, every sample still runs, and every link resolves.

**Binding rules.**

- Each page is rewritten whole, as one account of the current state, under `writing-halogen-docs`.
- A section moves in one pull request, with its samples' regions, its frozen preview scenes, and its links. Nothing is left half in the old tree.
- The checks that pass today keep passing:
  - the samples run;
  - the regions resolve;
  - the scenes match their builders;
  - links and anchors resolve;
  - the dev server's search cases pass.

| Task  | Scope                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Owns                                                                                                                                                | Status |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ------ |
| T80.0 | **The outline.** Each new page with its slug, type, title and word budget, the old pages it absorbs (Rust, Go and shared), the samples, regions and scenes that move with it. It is drawn from the external report's R2 and the audit's merge map.                                                                                                                                                                                                                        | `roadmap/phases/p80-outline.md`                                                                                                                     | done   |
| T80.1 | **One source, two renderings.** The page format with language blocks, the source tree `docs/<section>/<page>.md` with one `meta.json` per section, and the renderings per language for the site, `llms.txt`, `llms-full.txt` and the dev server's `docs.json`. The docs' checks move to a Node test on Fumadocs' parser, which takes over T79.5. The site renders both trees while the sections move. | `docs/`, `scripts/docs.mjs` and its test, `rust/examples/shop/tests/docs_pages.rs`, Go Shop's docs test, the docs' copy writer, `halogenhq/website` | done   |
| T80.2 | **Get started, Reference, and Test and deploy.** The tutorial in four chapters. One page for performance. The testing pages without the API listing, which links `halogen::testing` and `halogentest`. The diagnostics in Laravel's rule-list form: a code, one sentence and the fix.                                                                                                                                                                                                        | those sections, `getting-started`, `concepts`, `tutorial`, `testing`, `deployment`, `reference`                                                     | done   |
| T80.3 | **Panels, Resources and Tables.** Layouts, pages, notifications and realtime fold into Panels. The columns go by family, the filters on one page, and the editable cells on one page.                                                                                                                                                                                                                                                                                                        | those sections and their samples                                                                                                                    | done   |
| T80.4 | **Forms, Infolists, Actions and Widgets.** A page per large field, and a family page for the small ones. The common field and column options go on their basics pages, and the setter grammar on one page.                                                                                                                                                                                                                                                                                   | those sections and their samples                                                                                                                    | done   |
| T80.5 | **Users and access, AI and APIs, Extend, and the renderers' area.** Tenancy folds into Users and access. The integrations and the shared client pages fold into AI and APIs. The plugin reference goes. Renderer and protocol pages go to their own area.                                                                                                                                                                                                                                    | those sections and `docs/shared`                                                                                                                    | done   |
| T80.6 | **Upgrade guides.** 0-5 and 0-4 in D89's form, both languages in one page. Older guides stay in their versioned docs and `CHANGELOG.md`.                                                                                                                                                                                                                                                                                                                                                     | `docs/upgrade`                                                                                                                                      | done   |
| T80.7 | **Links outside the docs.** Code, the doctor's output and the boot errors with their tests, the READMEs, the skills, plugin READMEs and the plugins' `built-in.toml`, and the site's blog and data all point at each page's home.                                                                                                                                                        | the links found by the audit                                                                                                 | done   |
| T80.8 | **0.x.** The finished tree is ported to `release/0.5`, and the site reads `0.x` from that branch.                                                                                                                                                                                                                                                                                                                                                                                            | `release/0.5`, `halogenhq/website`                                                                                                                  | done   |
| T80.9 | **The docs' own rules.** Once the last section moves, `writing-halogen-docs` and the docs rows of `AGENTS.md` are rewritten whole for the one tree, with no text about `docs/rust` and `docs/go`. They keep the page format, the budgets, the page templates and the rule that every pass writes a page from a blank file. A renamed scene takes every file that names its path with it, such as the renderer's preview tests. | `.agents/skills/writing-halogen-docs`, AGENTS.md | done |

**Order.**

1. T80.0 and T80.1 run first, side by side.
2. T80.2 to T80.5 follow, at most three lanes at a time, each lane rewriting its sections in Rust and Go together.
3. T80.6, T80.7 and T80.9 come after the sections.
4. T80.8 comes last.

**Later.** Two things are left for later:

- Generate the catalogues from code: diagnostics, compile errors, commands, events and configuration.
- Give every builder method a one-line summary and an example in rustdoc and godoc.

**Record**

- 2026-12-22: D90 replaced the page template and the budgets. Every page was written again on the approved menu, in 22 groups, and each group was reviewed against the source.
