# Halogen

Halogen is the admin panel framework for Laravel, in every language that Laravel ships. Its aim is a panel that a team can rely on from the first install: typed builders in the application's own language, a frontend that needs no build, and a choice of React, Vue or Svelte (D102). Every implementation shares one product design (D62, D85).

- Declare a resource with fluent builders and bind it to a model's typed columns or fields.
- Every language's builders produce the same versioned JSON schema. Inertia delivers it as props and a renderer draws the panel.
- `contract/v1` defines everything on the wire in JSON Schema. Test each backend's types against it and generate the frontend types from it.
- Every backend and renderer must pass the cases in `conformance/`. The data is independent of the language and renderer.
- Each backend embeds a renderer's prebuilt npm bundle so the host can serve the panel without Node. The panel selects and registers its renderer: React (`@halogenhq/react`), Vue (`@halogenhq/vue`) or Svelte (`@halogenhq/svelte`). The three draw the same panel, so a change to one goes into all three. Put framework-independent code in `@halogenhq/core` (D57).

Rust, Go and PHP ship together. `roadmap/README.md` says what comes in which order, `roadmap/phases/README.md` lists the open phases (P-numbers), and `roadmap/decisions.md` is the authority for decisions (D-numbers).

## Languages

Each implementation has its own directory, toolchain and guide. **Read a language's `AGENTS.md` before you work in its directory.** It holds the layout, commands, checks, names and rules of that language alone. This file holds what they share.

| Language | Guide | `language` | Framework | Packages |
|---|---|---|---|---|
| [Laravel Rust](https://laravel.com/rust) | [`rust/AGENTS.md`](rust/AGENTS.md) | `rust` | The crate `laravel-rust` | The crates `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react`, `halogen-vue` and `halogen-svelte` |
| [Laravel Go](https://laravel.com/go) | [`go/AGENTS.md`](go/AGENTS.md) | `go` | The module `go.laravel.com` | The module `halogenhq.dev/halogen` |
| [Laravel PHP](https://laravel.com/php) | [`php/AGENTS.md`](php/AGENTS.md) | `php` | The package `laravel/framework` | The package `halogen/halogen` |

Another language joins with a row here and a directory that holds its `AGENTS.md` and a `CLAUDE.md` of one line, `@AGENTS.md`. Claude Code reads a nested guide through that import, once it opens a file beside it. Codex joins the guides from the root to the directory it starts in and drops what passes 32 KiB, so keep this file and any one language's under that together.

## Layout

Every toolchain reads the neutral files in place. A package that needs to ship one of those files carries a [copy](#copies).

| Path | Contents |
|---|---|
| `contract` | `v1/`, one JSON Schema 2020-12 file per area, joined by file-relative `$ref`s with no `$id`, and `README.md`, its rules: versions, the query string, wire names, and the steps of a change |
| `conformance/corpus` | What the builders emit for every built-in in its states, frozen by `v1.sha256`. Every renderer draws it |
| `conformance/contract` | The presence cases: each field that may be absent or `null`, in each state |
| `conformance/vectors` | The cases that every backend's logic answers the same: expressions (`expr-cases.json`) and field states (`field-state-cases.json`), which core runs too, wire names (`names.json`), ability names (`ability-names.json`), what a backend stores in the framework's string columns (`stored-names.json`), decimal averages (`averages.json`), what an import reads in a CSV file (`csv-files.json`), what a phone input writes and refuses (`phone-numbers.json`), the amount of a value in minor units (`minor-amounts.json`), which core reads too, the days of a named range (`date-ranges.json`), a stat's compared periods (`stat-ranges.json`), the buckets of a trend (`trend-buckets.json`), what a user's layout of a dashboard shows and stores (`dashboard-layouts.json`) and the scripts that the generators add to `package.json` (`package-scripts.json`). `codes.json` holds the countries, currencies, languages and time zones that a select of codes offers and a write accepts, with the day that each region starts its weeks on, and `code-cases.json` what such a select boots with, takes and refuses |
| `conformance/parity` | What builder parity allows: `known-missing.json`, the corpus files that a language doesn't build yet with the phase that will, and `accepted.json`, the differences kept on purpose with their reason |
| `conformance/http` | The HTTP cases by area, described by `case.schema.json`: each Forge answers them as a persona of its `Role`. `walks/` visits every page of each resource. Every Shop runs `home/`, the home of a panel without a dashboard and the login of one that refuses its user, `smoke/`, which walks each resource, and `samples/`, the docs' samples that need a database |
| `conformance/dev-mcp` | The development server's tools (`server.json`), the calls that every Forge answers the same (`cases.json`) and the docs search's rule with its cases (`search.json`) |
| `conformance/previews` | The frozen scenes of the docs' live previews. Every Shop builds each and compares. [A command](.agents/skills/testing-halogen/references/samples-and-previews.md#change-a-scene) writes the builders' part, and a person reviews its diff |
| `conformance/assistant` | `streams/`, what a run streams and the message that core builds of it; `providers/<wire>/`, what each provider sends and reads on its wire; `instructions.json` and `show-screen.json`, what the assistant tells the model and the tool that shows a screen; and `script.json`, The Forge's scripted provider, which `script.schema.json` describes |
| `conformance/browser` | The browser suite: Playwright scenarios, accessibility and the MCP conformance suite's authorization-server scenarios, against the Forge that `HALOGEN_LANGUAGE` names |
| `examples/forge` | What every Forge shares: the [coverage map](examples/forge/coverage-map.md), the components and theme for each renderer (`frontend`), the props' schemas, the words, the media of the seed, the public files, the house style's source and the Redirects plugin's frontend |
| `examples/shop` | What every Shop shares: the logos and the props' schemas |
| `packages/core` | `@halogenhq/core`: the types generated from the contract, the logic that every renderer runs, the registry, the custom elements' contract, the design tokens' CSS and the `en` catalog |
| `packages/react`, `packages/vue`, `packages/svelte` | The renderers `@halogenhq/react`, `@halogenhq/vue` and `@halogenhq/svelte`, laid out alike: pages, layouts, components, hooks, the generators' stubs in `stubs/` and the docs' frontend samples in `samples/` |
| `packages/conformance` | `@halogenhq/conformance`: the suites that a renderer passes, over the corpus and the element fixtures |
| `plugins` | The [official plugins](#the-official-plugins), one directory each |
| `docs` | Each page once, in `<section>/<page>.md`, rendered for each language (D89). `meta.json` orders the sections and each section's `meta.json` its pages. `shared/` has its own sidebar and names no language. `known-missing.json` lists the pages and sections that a language doesn't render yet, each with its task |
| `.changes` | The [changelog](#changelog): an entry a file in `unreleased/`, a file for each release, and `header.md`. `.changie.yaml` holds the format |
| `roadmap` | The roadmap, the open phases' specs, the backlog, what waits on Laravel and the decisions |
| `.agents/skills` | Halogen's [skills](#skills). Each language's directory holds its framework's |
| `.claude/references` | Clones of the reference repositories, ignored by git |

## Commands

Run npm at the repository root and each language's tools where its guide says. The tables list the commands that reproduce CI. On the maintainer's machine, run the [checks before a push](#before-a-push) for your changes and one test that exercises them. Leave builds and suites to CI (D72).

| Area | Command |
|---|---|
| Frontend | `npm ci`, then `npm run check` (the neutrality gate, knip, the props' types and each workspace's format, lints and generated files), `npm run types:check`, `npm test` and `npm run build`, or one workspace's with `--workspace @halogenhq/react` |
| Contract | `npm test --workspace @halogenhq/conformance` validates it, and each language's schema tests round-trip it. `npm run contract:types --workspace @halogenhq/core` writes `contract.gen.ts` |
| The docs' pages | `npm run test:docs`: each language's rendering against its Shop |

### Copies

Published packages contain only their own directories. Each backend therefore keeps a copy of every file it embeds from elsewhere in the repository. `scripts/copies.json` lists each copy's source, its target in each language and its writer, `ci` or `author`. `scripts/copies.mjs`, the workflows and `scripts/docs.mjs` read that list. Add a copy there, in `.gitattributes` if no glob matches it and, for a source that no row names, here.

| Source | Who writes its copies |
|---|---|
| `packages/react/dist/panel`, `packages/react/dist/ssr`, `packages/react/dist/mcp` and `packages/react/stubs` | CI |
| `packages/core/lang/en.json` and `packages/core/lang/vi.json` | CI |
| `lucide-static`'s `icon-nodes.json`, at the root's pinned version | CI |
| `docs`, each language's rendering of its pages with the shared ones, as Markdown files with their samples in the package's `docs` (`scripts/docs.mjs`). Agents and Context7 (`context7.json`) read them there | CI |
| `examples/forge/lang` and `examples/forge/frontend`: The Forge's translations, its themes and its asset modules | CI |
| `plugins/<name>/ui`, for the plugins that have elements: the built modules, the words and the props' schemas | CI |
| `contract/v1` | You |
| `conformance/vectors/codes.json`, `conformance/dev-mcp/server.json` and `conformance/assistant/script.json` | You |
| `packages/core/css/contrast.json` and `packages/core/css/theme-contract.json` | You |
| `examples/forge/media`, `examples/forge/theme/theme.css` and `examples/forge/plugins/redirects`: what The Forge's applications, themes and plugins embed | You |
| `rust/halogen/src/console/stubs`: `plugin`, the files of a plugin's repository, and `element.*.js.stub`, the custom elements, which every implementation writes the same | You |
| `plugins/<name>/rust/lang`, where Go says what Rust does | You |

- Write the copies that are yours in the commit that changes their source, with `node scripts/copies.mjs copy <source>`.
- Keep build output and all CI-managed copies out of pull requests. `build.yml` commits them to `main` as Halogen Bot, [before each release](#ci).
- For local testing, `npm run copies` builds the frontend and the docs and writes CI's copies, and `npm run copies:check` compares every copied file with its source. Run `npm run copies:restore` before committing.

### Before a push

Check formatting, lints and types for the areas you touched. Catching a failure here saves a full CI run. Each language's guide has its own rows.

| Changed | Run |
|---|---|
| `packages/`, `conformance/`, `contract/` or a host's frontend code | `npm run check` and `npm run types:check` |
| `.changes/` or `.changie.yaml` | `npm run changelog:check` |
| `plugins/<name>/ui` | `npm run check --workspace halogen-<name>` and `npm test --workspace halogen-<name>` |
| `.github/` | `zizmor --config .github/zizmor.yml .github` |

### Changelog

- Add an entry for each change that a user notices, in the pull request that makes it: `npx changie new --kind Fixed --body '..' --interactive=false`. Commit the file it writes to `.changes/unreleased`. One pull request may add several.
- Pick the kind by its section: `Security`, `Added`, `Changed`, `Removed` or `Fixed`, whose body is one line. `Feature` takes a paragraph and its heading in `--custom Title='..'`. `Upgrade` is the sentence that links the upgrade guide.
- Never edit `CHANGELOG.md`. Changie writes it from `.changes`, and `npm run changelog:check` refuses anything else. Correct a past release in its file there, then run `npx changie merge`.
- A release gathers its entries with `npx changie batch X.Y.Z --allow-no-changes=false && npx changie merge` before [`prepare`](roadmap/README.md#releasing). Preview them with `npx changie batch minor --dry-run`.
- On a release line, batch on the line's branch. When its files reach `main`, delete the entries that they release and run `npx changie merge`, which also settles a conflict in `CHANGELOG.md`.

### CI

The only required check is `ci`. The maintainer may merge a finished pull request before it passes. Fix a red `main` before the next merge (D72).

| Workflow | When | What |
|---|---|---|
| `ci.yml` | A pull request, and a push to `main` or to a line such as `release/0.6` | Each language's lints and tests, the frontend and the docs. A pull request runs the browser suite too, against the Rust Forge |
| `nightly.yml` | Each night on `main`, a push to `release/X.Y.Z`, and by hand | What a push to `main` doesn't test, all that a release waits for on `release/X.Y.Z`, and a report |
| `browser.yml` | Called by the two above | The browser suite in one browser, for each Forge and renderer that the caller names, sharded |
| `build.yml` | By hand, before a release | Commits CI's [copies](#copies) as Halogen Bot |
| `deploy.yml` | Each day, and by hand | Deploys The Forge |
| `release.yml` | By hand, and a push to `release/X.Y.Z` | [A release](roadmap/README.md#releasing) |
| `security.yml` | A change to `.github`, and each week | zizmor |

- **Changed paths decide the jobs** of a pull request, and of a push to `main` since its last green run. The filters are in `ci.yml`'s `changes` job, each named after its job. A push to a line runs every job but the browser suite.
- **Changed paths pick the browser suite's renderers** on a pull request, by the filters named after them. A renderer's package runs that renderer, core, the contract and the suite itself run all three, and a backend or The Forge runs React.
- **Tests run on PostgreSQL 19** in `ci.yml`, and Go Shop on SQLite too. The night has the other engines.
- **An ordinary night** runs the oldest version of each other engine, the frameworks' other versions, the browser suite in Chromium with the trace against the Rust Forge with every renderer and the Go and PHP Forges with React, the first installs, the breaking changes within a major, the packages with the dependencies' advisories, and a generated plugin.
- **A push to `release/X.Y.Z`** adds `ci.yml`'s jobs, the newest version of each engine, and every Forge with every renderer. The run's `ci` check joins them, and the release waits for it.
- **The night's report** is the jobs outside that check: WebKit, the frameworks' `0.x`, the upgrade of a panel from the last release and the links on the web. A red one is a bug to fix or the next minor's port. It holds back no release, and only WebKit's turns the run red.
- **Runs on `main`** go one at a time. Never cancel one.
- **Before you merge what a pull request doesn't test,** such as another engine, WebKit or the Go or PHP Forge in a browser, run the night on the branch: `gh workflow run nightly.yml --ref <branch>`, with `-f full=true` for all that a release runs.
- **The committed copies** are those of the last release, and only a clone or a dependency on `main` reads them. CI and the deploy build their own, and `npm run copies` writes a clone's.

## The official plugins

Backup, Feature flags, Health, Maps, Media library, Operations, Permissions, Settings, Tags and Translatable live in `plugins/<name>`, and a change to Halogen goes in with the change that a plugin needs (D99).

| Path in `plugins/` | Contents |
|---|---|
| `<name>/rust` | The crate `halogen-<name>`, a member of the workspace in `rust/` |
| `<name>/go` | The module `github.com/halogenhq/halogen-<name>/go`. Its `replace` takes this repository's Halogen, which an application ignores |
| `<name>/php`, `<name>/composer.json` | The package `halogen/<name>` |
| `<name>/ui` | The elements of a plugin that has some, an npm workspace. CI copies its build into each language |
| `<name>/.github` | What the [plugin directory](https://github.com/halogenhq/plugins) reads: each package's plugin, for its check |
| `composer.json`, `phpunit.xml.dist`, `phpstan.neon.dist`, `WordsTest.php` | The project that tests the PHP packages, over path repositories, and its test of their translations |

- **They have Halogen's version** and its changelog. Each crate takes `version.workspace`, and a release writes the version into each `go.mod`.
- **`halogenhq/halogen-<name>` is a read-only copy,** from which Go's proxy and Packagist serve the plugin. A release pushes one commit and its tags there. Never push to it, and never change its address, a crate's name or a module's path.
- **No plugin names a database driver,** as Halogen doesn't.
- Each language's guide has the commands. PHP's run in `plugins/`, after `composer install`: `vendor/bin/pint --test`, `vendor/bin/phpstan analyse` and `vendor/bin/phpunit <name>/php/tests`, a plugin at a time.

## Rules

- **Verify facts at the source.** Never rely on memory for a version, API or feature. Check the registries, GitHub, the Go module proxy and the latest official docs, and the docs and source of the framework's resolved version, which each language's guide locates.
  - Before designing a feature, study the implementations in `.claude/references/`. Check Filament 5.x and 6.x, its closed `feat/inertia-pages` experiment, each Laravel framework and its skeleton, the Laravel React starter kit, Inertia 3.x, shadcn/ui, TanStack Table, Refine and React-Admin. Refresh a checkout with `git -C <dir> pull --depth 1`.
- **Use the standard tools.** Follow the framework's or library's documentation and use its public APIs, build options and tooling. Never write a custom build plugin, generated map or script where a standard solution exists, even to save bytes. Use code splitting, the framework's cache, indexes and partial reloads for performance.
- **The contract defines the wire.** When you change what a backend emits or a renderer reads, change `contract/v1` in the same commit (D31).
- **Derive expected values from the contract and its rules.** Never take them from one language's output. Record each intentional difference in the data with its reason.
- **Stay out of framework internals.** Use only what the framework documents as public. Each language's guide names what that rules out.
- **Each Halogen minor names the Laravel minor it requires (D75, D83).** Support exactly one minor of Laravel Rust and Go, and one major of Laravel PHP, per Halogen minor. Name them in the upgrade guide and the support policy. Halogen 0.6 and 0.7 run on Laravel 0.5, and 0.8 and 0.9 on Laravel 0.7. From 0.7 on, Halogen runs on Laravel PHP 13.47 or later too.
  - `main` builds on the release tags of the Laravel minor that the next Halogen minor requires. To build on a Laravel minor before its tag, pin a commit of `0.x`, and take the tag once it is out. A release always builds on tags, from its release branch if `main` has moved ahead. Pull requests test the minimum, and `nightly.yml` the latest patch and `0.x`.
  - Moving to another Laravel minor starts a Halogen minor. Set its development version in the same commit (D81). Keep patches compatible. When Laravel adds a facility, remove Halogen's equivalent in the first minor that requires that Laravel release. Keep the user-facing parts Laravel lacks.
- **One version for every package (D8).** Each release tags the crates and npm packages with `vX.Y.Z` and the Go module with `go/vX.Y.Z` on the same commit. The PHP package has the same version, from 0.7.0 on, and so do the official plugins, whose releases for Halogen 0.7 are 0.3 (D99).
- **Use the newest stable release of everything else (D76)** once it's a week old. Never fall back to an older release.
- **Run the panel on Halogen's own middleware stack.** Never use the host's web group. Nested Inertia middlewares disagree on the asset version and return a 409 for every visit (LG1).
- **Keep UI frameworks inside renderers (D57).** Never name one in code, comments, data or tests in the contract, conformance data, a backend's packages other than its renderer's, `@halogenhq/core` or `@halogenhq/conformance`. The one exception is the installers, which list the renderers that Halogen ships. Oxlint's base config refuses a UI framework's import outside a renderer, and `npm run neutrality:check` checks that core and the conformance package depend on none. Move framework-independent code to core and leave no alias behind.
- **Never name a database driver in Halogen.** The host supplies one.

## Conventions

### Design

- Give every implementation one design and express it in each language's idiom. Use the best ideas from each source. Use Filament as a reference for coverage and names. Never copy it as a spec. Explain differences in the phase spec.
- Start frontend work with Inertia 3's primitives. Use optimistic visits, cache tags, `optional` props with `<WhenVisible>`, remembered forms, live props and Precognition (D33).

### Names

Consult `.agents/skills/halogen-components/references/vocabulary.md` for Halogen's terms, the words to avoid and the full setter grammar. Use one word per concept in every language, on the wire and in the docs. Only the affixes vary by language, and each guide lists its own.

- **Name sources.** Use Filament 6.x names for its concepts (`TextInput`, `max_length`, `hidden_on`). Never take a name it deprecated. Use the names that each Laravel gives a Laravel concept (`required_with`, `HandleInertiaRequests`). Follow the language's guidelines for the surrounding syntax.
- **Languages (D85).** Say "Laravel Rust", "Laravel Go" and "Laravel PHP". In text for users, one language's Halogen is "Halogen for Laravel Rust", or "in Rust" once the context is set. In text for contributors, it is "the Rust implementation". A data key or a control that picks one is `language`, with the values `rust`, `go` and `php`. Code that names each language reads one list. Never use "edition" for a language's code.
- **Setters.** Name each setter for the argument it takes: a fixed value or a flag, a default turned off, an `Operation`, an expression evaluated in the browser and on the server, a closure run on the server, a policy's ability or a container's size. Use the same suffix across builders. Never overload a setter or give it a `bool` argument.
- **Callbacks.** Name a callback for when it runs: on, before or after an event. Keep Laravel's validation names as spelled, without a callback form.
- **Predicates and getters.** Start a predicate with `is`, `has`, `can` or `should`. Name a getter for what it returns and omit `get`.

### HTTP and JSON

- Name resource handlers `index`, `show`, `create`, `store`, `edit`, `update` and `destroy`. Use `show_login`, `login` and `logout` for accounts. Keep the framework's middleware names.
- Follow Laravel's resource routes and use kebab-case URLs.
- Name package commands `make:halogen-*` and `halogen:*`.
- Use Filament's names in camelCase for the schema and props. Preserve column names on record attributes and leave the framework's JSON intact. Use snake_case in query strings, as in `search`, `sort=-col`, `filter[x]` and `per_page`.
- Distinguish a missing prop from an explicit `null`.
- Derive wire IDs from declared names using the contract's naming rule. Never derive them from a language's type system. Check them against `conformance/vectors/names.json`.

### Frontend

- Use the contract's Inertia name for a page (`Halogen/Resources/Index`). Give pages and layouts PascalCase filenames (`pages/Resources/Index.tsx`) and default exports. Use kebab-case filenames and named exports everywhere else.
- Generate wire types in core from the contract. Type a host component from the `<name>.schema.json` file the generators put beside it.
- Give every string the renderer displays a key in core's `lang/en.json` (D17). Oxlint enforces `i18next/no-literal-string` in core and the renderers.
- Send toasts together in the flash's `toasts` array.

### Docs and skills

A page reads as one text about the current state. Fix a small thing in place, where it belongs in the text, and read the page through after. Rewrite the page when its subject or its order changes. Never append a paragraph at its end. Keep release history in git and the [changelog](#changelog). Use the present tense. Never use "now", "new", "no longer" or "previously".

Apply this rule to `docs/**`, READMEs, GitHub community files and templates, every `AGENTS.md`, the root skills and the skills that each implementation ships.

Write as Laravel's docs do: a short, plain sentence that names the method, then the code, then a demo where the method changes what the user sees. Explain every method that an application calls. `writing-halogen-docs` has the voice and the shape of each page.

Write common prose once. Use a block such as `:::rust` for a language's own procedure, inline spans for names and paired includes for samples from every Shop. Check each rendering with `npm run test:docs`.

### The Forge

- The Forge is a software magazine and its community. Every implementation shares the domain and seed (P43, D59). Put each feature where the magazine needs it. Never invent a model, field or resource to demonstrate a feature.
- Maintain one [coverage map](examples/forge/coverage-map.md) in `examples/forge`. Each row has three columns: the feature, its place and why, and its docs. Update the row in the same commit that places, moves or removes the feature. Leave out a feature that has no honest place, and test it with a fixture.
- If the magazine needs something Halogen can't do, never fake it. Record the need and where it belongs in the owning phase's spec as a task, in `roadmap/backlog.md` or as an upstream ask.
- Identify each persona by the `Role` its policies read. Never use an email address. Keep the seed deterministic and cover every HTTP case and browser scenario.
- The public demo resets when a visitor chooses "Reset the demo" from the user menu and when the daily deployment replaces it. Keep its login form free of text.

### Repository

- Use lowercase kebab-case for Markdown filenames except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` and GitHub's own files.
- Use lowercase branch names and imperative commit subjects.

## Code style

- Write lean, idiomatic code. Comment only to explain a reason the code doesn't show.
- Avoid speculative abstractions. Keep each file cohesive and readable from top to bottom.
- In the same change, delete any code, tests, docs and dependencies it makes dead, redundant or wrong (D36). Before 1.0, a minor may change the public API. Leave no alias, shim or deprecated path. Never leave commented-out code or a TODO.

### Tests

- Write an HTTP case for behaviour all languages must share. For behaviour specific to one language, write a feature test in that language where the feature lives in The Forge. Unit test pure logic.
- Define a resource in a test only as a fixture for misuse, a hostile configuration, a race or a security opt-out. Don't test the framework.
- Ship each asynchronous feature with an assertion over the framework's fakes in every language's test kit (D35).

## Working on the repository

- Use the branch the task names. Never commit to `main`, push, open a pull request or publish. The orchestrator lands each phase through pull requests (D72).
- Keep a change, its place in The Forge and its docs in one pull request. Make one logical change per commit.
- Leave `~/Workspaces/laravel-rust` to the maintainer. Never modify it or run servers from it. Never use port 8000 or the `laravel` database. Run the browser suite's server on a free port of 8001 or higher.
- Reproduce each upstream ask in a scratch module outside the repository. Only the orchestrator files asks, one at a time.

## Skills

Load the relevant skill before working in an area. The root skills cover Halogen itself, and Claude Code and Codex read them throughout the repository. Each language's directory adds its framework's, which its guide lists with Halogen's own skill for that implementation. In both places `.claude/skills` links to `.agents/skills`.

| Skill | Area |
|---|---|
| `halogen-components` | A field, column, filter, entry, widget, action or resource feature from end to end, with the vocabulary and the setter grammar |
| `halogen-frontend` | `packages/*`, the npm workspace, the bundle and its copies |
| `testing-halogen` | Every suite, in every language, and the browser's |
| `writing-halogen-docs` | Pages and navigation in `docs/`, language blocks and spans, Shop samples, previews and checks for every rendering |
| `ui-sdk` | Any interactive control on `@ui-sdk/core` and its React, Vue and Svelte packages. Linked from the core package |
| `table-state` | TanStack Table's state. Linked from `@tanstack/react-table`; `halogen-frontend` says where Halogen and the other renderers differ |
| `cf-cli` | The deploy in `rust/examples/demo/deploy/cloudflare`, with the `cf` that its `package.json` pins. From cloudflare/skills, at the commit in `skills-lock.json` |

- Each implementation carries an unchanged copy of the skills from its Laravel application skeleton (MIT). Match them to the framework version that its lock or manifest resolves. When raising that version, copy the whole directory from the matching skeleton commit in the same change. Never take the skeleton's latest commit independently. The skeleton has a tag for each Laravel release, and its `0.x` goes with the framework's.
- The root `prepare` script runs `skills sync` to link skills shipped by npm dependencies and record them in `skills-lock.json`. Bump the package, run `npm install` and commit the lock. Never edit a linked or copied skill. Add only skills published by the project's own maintainers.
