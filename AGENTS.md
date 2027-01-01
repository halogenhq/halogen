# Halogen

Halogen is the admin panel framework for Laravel, in every language that Laravel ships. Its aim is a panel that a team can rely on from the first install: typed builders in the application's own language, a frontend that needs no build, and a choice of React, Vue or Svelte (D102). Every implementation shares one product design (D62, D85).

- Declare a resource with fluent builders and bind it to a model's typed columns or fields.
- Every language's builders produce the same versioned JSON schema. Inertia delivers it as props and a renderer draws the panel.
- `contract/v1` defines everything on the wire in JSON Schema. Test each backend's types against it and generate the frontend types from it.
- Every backend and renderer must pass the cases in `conformance/`. The data is independent of the language and renderer.
- Each backend embeds a renderer's prebuilt npm bundle, so the host serves the panel without Node. The three renderers draw the same panel, so a change to one goes into all three. Put framework-independent code in `@halogenhq/core` (D57).

Rust, Go and PHP ship together. `roadmap/README.md` says what comes in which order, `roadmap/phases/README.md` lists the open phases (P-numbers), and `roadmap/decisions.md` is the authority for decisions (D-numbers).

## Languages

**Read a language's `AGENTS.md` before you work in its directory.** It holds the layout, commands, checks, names and rules of that language alone. This file holds what they share.

| Language | Guide | `language` | Framework | Packages |
|---|---|---|---|---|
| [Laravel Rust](https://laravel.com/rust) | [`rust/AGENTS.md`](rust/AGENTS.md) | `rust` | The crate `laravel-rust` | The crates `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react`, `halogen-vue` and `halogen-svelte` |
| [Laravel Go](https://laravel.com/go) | [`go/AGENTS.md`](go/AGENTS.md) | `go` | The module `go.laravel.com` | The module `halogenhq.dev/halogen` |
| [Laravel PHP](https://laravel.com/php) | [`php/AGENTS.md`](php/AGENTS.md) | `php` | The package `laravel/framework` | The package `halogen/halogen` |

Another language joins with a row here and a directory that holds its `AGENTS.md` and a `CLAUDE.md` of one line, `@AGENTS.md`, through which Claude Code reads the guide. Codex joins the guides from the root to the directory it starts in and drops what passes 32 KiB, so keep this file and any one language's under that together.

## Layout

Every toolchain reads the neutral files in place. A package that needs to ship one of those files carries a [copy](#copies).

| Path | Contents |
|---|---|
| `contract` | `v1/`, one JSON Schema 2020-12 file per area, and `README.md`, its rules: versions, the query string, wire names, and the steps of a change |
| `conformance` | The cases that every backend and renderer passes: the corpus, the vectors, the HTTP cases, the assistant's, the previews and the browser suite. Its [README](conformance/README.md) says what each folder and file holds |
| `examples/forge` | What every Forge shares: the [coverage map](examples/forge/coverage-map.md), the components and theme for each renderer (`frontend`), the props' schemas, the words, the media of the seed and the Headline notice plugin's frontend |
| `examples/shop` | What every Shop shares: the logos and the props' schemas |
| `lang` | The community's languages, a file each in the form of a Laravel `lang` file, with the official plugins' texts, and `reviewers.json`, who has reviewed which. `halogen:lang` fills an application's file from them, and nothing embeds them |
| `packages/core` | `@halogenhq/core`: the types generated from the contract, the logic that every renderer runs, the registry, the custom elements' contract, the design tokens' CSS and the catalogs |
| `packages/react`, `packages/vue`, `packages/svelte` | The renderers, laid out alike: pages, layouts, components, hooks, the generators' stubs in `stubs/` and the docs' frontend samples in `samples/` |
| `packages/conformance` | `@halogenhq/conformance`: the suites that a renderer passes |
| `plugins` | The [official plugins](#the-official-plugins), one directory each |
| `docs` | Each page once, in `<section>/<page>.md`, rendered for each language (D89). `shared/` names no language |
| `.changes` | The [changelog](#changelog): an entry a file in `unreleased/`, and a file for each release |
| `roadmap` | The roadmap, the open phases' specs, the backlog, what waits on Laravel and the decisions |
| `.agents/skills` | Halogen's [skills](#skills). Each language's directory holds its framework's |
| `.claude/references` | Clones of the reference repositories, ignored by git |

## Commands

Run npm at the repository root and each language's tools where its guide says. Run a server on a free port of 8001 or higher, and tests on a database of their own.

| Area | Command |
|---|---|
| Frontend | `npm ci`, then `npm run check` (knip, the props' types, each workspace's format, lints and generated files, and the neutrality gate), `npm run types:check`, `npm test` and `npm run build`, or one workspace's with `--workspace @halogenhq/react` |
| Contract | `npm test --workspace @halogenhq/conformance` validates it, and each language's schema tests round-trip it. `npm run contract:types --workspace @halogenhq/core` writes `contract.gen.ts` |
| The docs' pages | `npm run test:docs`: each language's rendering against its Shop |

### Before a push

Check formatting, lints and types for the areas you touched, and run one test that exercises the change. CI runs the builds and the suites (D72). Each language's guide has its own rows.

| Changed | Run |
|---|---|
| `packages/`, `conformance/`, `contract/` or a host's frontend code | `npm run check` and `npm run types:check` |
| `.changes/` or `.changie.yaml` | `npm run changelog:check` |
| `plugins/<name>/ui` | `npm run check --workspace halogen-<name>` and `npm test --workspace halogen-<name>` |
| `.github/` | `zizmor --config .github/zizmor.yml .github` |

### Copies

A published package contains only its own directory, so each backend keeps a copy of every file that it embeds from elsewhere. `scripts/copies.json` lists each copy's source, its targets and its writer.

- **`author`:** write the copies in the commit that changes their source, with `node scripts/copies.mjs copy <source>`. `contract/v1` is one.
- **`ci`:** keep them, and all build output, out of pull requests. `build.yml` commits them to `main` before a release, so those on `main` are the last release's.
- **For local testing,** `npm run copies` builds the frontend and the docs and writes CI's copies. Run `npm run copies:restore` before committing.
- **Add a copy** in `scripts/copies.json`, and in `.gitattributes` if no glob matches it.

### Changelog

- Add an entry for each change that a user notices, in the pull request that makes it: `npx changie new --kind Fixed --body '..' --interactive=false`. Commit the file it writes to `.changes/unreleased`. One pull request may add several.
- Pick the kind by its section: `Security`, `Added`, `Changed`, `Removed` or `Fixed`, whose body is one line. `Feature` takes a paragraph and its heading in `--custom Title='..'`. `Upgrade` is the sentence that links the upgrade guide.
- Never edit `CHANGELOG.md`. Changie writes it from `.changes`. Correct a past release in its file there, then run `npx changie merge`.
- [Releasing](roadmap/README.md#releasing) says how a release gathers its entries.

### CI

The only required check is `ci`, whose jobs follow the paths that a pull request changes. The maintainer may merge a finished pull request before it passes. Fix a red `main` before the next merge (D72). `testing-halogen` says what each job of `ci.yml` and `nightly.yml` runs.

- **A pull request** tests on PostgreSQL, and in Chromium against the Rust Forge. Before you merge what that leaves out, such as another engine, WebKit or the Go or PHP Forge in a browser, run the night on the branch: `gh workflow run nightly.yml --ref <branch>`, with `-f full=true` for all that a release runs.
- **Runs on `main`** go one at a time. Never cancel one.
- **By hand:** `build.yml` commits CI's copies, and `release.yml` makes [a release](roadmap/README.md#releasing). `deploy.yml` deploys The Forge each day, and `security.yml` runs zizmor.

## The official plugins

Backup, Barcodes, Documents, Email texts, Feature flags, Health, Maps, Media library, Operations, Permissions, Redirects, Settings, Signature, Tags, Translatable and Webhooks live in `plugins/<name>`, and a change to Halogen goes in with the change that a plugin needs (D99).

| Path in `plugins/` | Contents |
|---|---|
| `<name>/rust` | The crate `halogen-<name>`, a member of the workspace in `rust/` |
| `<name>/go` | The module `github.com/halogenhq/halogen-<name>/go`. Its `replace` takes this repository's Halogen, which an application ignores |
| `<name>/php`, `<name>/composer.json` | The package `halogen/<name>` |
| `<name>/ui` | The elements of a plugin that has some, an npm workspace |
| `<name>/.github` | What the [plugin directory](https://github.com/halogenhq/plugins) reads |
| `composer.json`, `phpunit.xml.dist`, `phpstan.neon.dist`, `WordsTest.php` | The project that tests the PHP packages, over path repositories, and its test of their translations |

- **They have Halogen's version** and its changelog.
- **`halogenhq/halogen-<name>` is a read-only copy,** from which Go's proxy and Packagist serve the plugin. Never push to it, and never change its address, a crate's name or a module's path.
- Each language's guide has the commands. PHP's run in `plugins/`, after `composer install`: `vendor/bin/pint --test`, `vendor/bin/phpstan analyse` and `vendor/bin/phpunit <name>/php/tests`, a plugin at a time.

## Rules

- **Verify facts at the source.** Never rely on memory for a version, API or feature. Check the registries, the latest official docs, and the docs and source of the framework's resolved version, which each language's guide locates.
  - Before designing a feature, study the implementations in `.claude/references/`: Filament 5.x and 6.x, each Laravel framework and its skeleton, the Laravel React starter kit, Inertia 3.x, shadcn/ui, TanStack Table, Refine and React-Admin.
- **Use the standard tools.** Follow the framework's or library's documentation and use its public APIs, build options and tooling. Never write a custom build plugin, generated map or script where a standard solution exists, even to save bytes.
- **The contract defines the wire.** When you change what a backend emits or a renderer reads, change `contract/v1` in the same commit (D31).
- **Derive expected values from the contract and its rules.** Never take them from one language's output. Record each intentional difference in the data with its reason.
- **Stay out of framework internals.** Use only what the framework documents as public. Each language's guide names what that rules out.
- **Each Halogen minor names the Laravel minor it requires (D75, D83):** one minor of Laravel Rust and Go, and one major of Laravel PHP. The upgrade guide and the support policy name them.
  - `main` builds on the release tags of the Laravel minor that the next Halogen minor requires. Before a tag, pin a commit of `0.x`. A release always builds on tags.
  - Moving to another Laravel minor starts a Halogen minor. Set its development version in the same commit (D81). Keep patches compatible. Remove Halogen's equivalent of what Laravel adds, and keep the user-facing parts Laravel lacks.
- **One version for every package (D8),** the official plugins included (D99).
- **Use the newest stable release of everything else (D76)** once it's a week old. Never fall back to an older release.
- **Run the panel on Halogen's own middleware stack.** Never use the host's web group. Nested Inertia middlewares disagree on the asset version and return a 409 for every visit (LG1).
- **Keep UI frameworks inside renderers (D57).** Never name one in code, comments, data or tests in the contract, conformance data, a backend's packages other than its renderer's, `@halogenhq/core` or `@halogenhq/conformance`. The one exception is the installers, which list the renderers that Halogen ships.
- **Never name a database driver in Halogen** or in a plugin. The host supplies one.

## Conventions

### Design

- Give every implementation one design and express it in each language's idiom. Use Filament as a reference for coverage and names. Never copy it as a spec. Explain differences in the phase spec.
- Start frontend work with Inertia 3's primitives (D33).

### Names

`.agents/skills/halogen-components/references/vocabulary.md` has Halogen's terms, the words to avoid and the full setter grammar. Use one word per concept in every language, on the wire and in the docs. Only the affixes vary by language, and each guide lists its own.

- **Name sources.** Use Filament 6.x names for its concepts (`TextInput`, `max_length`, `hidden_on`). Never take a name it deprecated. Use the names that each Laravel gives a Laravel concept (`required_with`, `HandleInertiaRequests`).
- **Languages (D85).** Say "Laravel Rust", "Laravel Go" and "Laravel PHP". In text for users, one language's Halogen is "Halogen for Laravel Rust", or "in Rust" once the context is set. In text for contributors, it is "the Rust implementation". A data key or a control that picks one is `language`. Never use "edition" for a language's code.
- **Setters.** Name each setter for the argument it takes, with the same suffix across builders. Never overload a setter or give it a `bool` argument.
- **Callbacks and predicates.** Name a callback for when it runs: on, before or after an event. Start a predicate with `is`, `has`, `can` or `should`, and omit `get`.

### HTTP and JSON

- Name resource handlers `index`, `show`, `create`, `store`, `edit`, `update` and `destroy`. Use `show_login`, `login` and `logout` for accounts. Follow Laravel's resource routes and use kebab-case URLs.
- Name package commands `make:halogen-*` and `halogen:*`.
- Use Filament's names in camelCase for the schema and props. Preserve column names on record attributes and leave the framework's JSON intact. Use snake_case in query strings, as in `search`, `sort=-col`, `filter[x]` and `per_page`.
- Distinguish a missing prop from an explicit `null`.
- Derive wire IDs from declared names using the contract's naming rule, never from a language's type system.

### Frontend

- Use the contract's Inertia name for a page (`Halogen/Resources/Index`). Give pages and layouts PascalCase filenames and default exports. Use kebab-case filenames and named exports everywhere else.
- Give every string the renderer displays a key in core's `lang/en.json` and `lang/vi.json` (D17, D82).
- When you change or remove an English text, delete it from the files in `lang`, whose key it is. Core's tests name what is left behind.

### Docs and skills

A page reads as one text about the current state. Fix a small thing in place, where it belongs in the text, and read the page through after. Rewrite the page when its subject or its order changes. Never append a paragraph at its end. Keep release history in git and the [changelog](#changelog). Use the present tense. Never use "now", "new", "no longer" or "previously".

This holds for `docs/**`, READMEs, GitHub community files and templates, every `AGENTS.md`, the root skills and the skills that each implementation ships. `writing-halogen-docs` has the voice and the shape of a docs page.

### The Forge

- The Forge is a software magazine and its community. Every implementation shares the domain and seed (P43, D59). Put each feature where the magazine needs it. Never invent a model, field or resource to demonstrate a feature.
- Maintain one [coverage map](examples/forge/coverage-map.md). Update a feature's row in the commit that places, moves or removes it. Leave out a feature that has no honest place, and test it with a fixture.
- If the magazine needs something Halogen can't do, never fake it. Record the need as a task in the owning phase's spec, in `roadmap/backlog.md` or as an upstream ask.
- Identify each persona by the `Role` its policies read. Never use an email address. Keep the seed deterministic.
- Keep the public demo's login form free of text.

### Repository

- Use lowercase kebab-case for Markdown filenames except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` and GitHub's own files.
- Use lowercase branch names and imperative commit subjects.
- Work on a branch, never on `main`. Keep a change, its place in The Forge and its docs in one pull request, with one logical change per commit.

## Code style

- Write lean, idiomatic code. Comment only to explain a reason the code doesn't show.
- Avoid speculative abstractions. Keep each file cohesive and readable from top to bottom.
- In the same change, delete any code, tests, docs and dependencies it makes dead, redundant or wrong (D36). Before 1.0, a minor may change the public API. Leave no alias, shim or deprecated path. Never leave commented-out code or a TODO.

### Tests

- Write an HTTP case for behaviour all languages must share. For behaviour specific to one language, write a feature test in that language where the feature lives in The Forge. Unit test pure logic.
- Define a resource in a test only as a fixture for misuse, a hostile configuration, a race or a security opt-out. Don't test the framework.
- Ship each asynchronous feature with an assertion over the framework's fakes in every language's test kit (D35).

## Skills

Load the relevant skill before working in an area. The root skills cover Halogen itself. Each language's directory adds its framework's, which its guide lists with Halogen's own skill for that implementation. In both places `.claude/skills` links to `.agents/skills`.

| Skill | Area |
|---|---|
| `halogen-components` | A field, column, filter, entry, widget, action or resource feature from end to end, with the vocabulary and the setter grammar |
| `halogen-frontend` | `packages/*`, the npm workspace, the bundle and its copies |
| `testing-halogen` | Every suite, in every language, and the browser's |
| `writing-halogen-docs` | Pages and navigation in `docs/`, language blocks and spans, Shop samples, previews and checks for every rendering |
| `writing-halogen-rust-packages`, `writing-halogen-go-packages`, `writing-halogen-php-packages` | The panel, its stack and its engine in one implementation |
| `ui-sdk` | Any interactive control on `@ui-sdk/core` and its React, Vue and Svelte packages. Linked from the core package |
| `table-state` | TanStack Table's state. Linked from `@tanstack/react-table`; `halogen-frontend` says where Halogen and the other renderers differ |
| `cf-cli` | The deploy in `rust/examples/demo/deploy/cloudflare`, with the `cf` that its `package.json` pins. From cloudflare/skills, at the commit in `skills-lock.json` |

- The Rust and Go implementations carry an unchanged copy of the skills from their Laravel application skeleton (MIT), at the framework's version. When raising it, copy the whole directory from the skeleton's tag of that release in the same change.
- The root `prepare` script runs `skills sync` to link skills shipped by npm dependencies and record them in `skills-lock.json`. Bump the package, run `npm install` and commit the lock. Never edit a linked or copied skill. Add only skills published by the project's own maintainers.
