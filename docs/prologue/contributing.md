---
title: Contributing
description: Report a bug, suggest a feature or change Halogen's code, and run the checks before you open a pull request.
---

## Introduction

You may report a bug, suggest a feature, improve a page of this documentation or change the code. Search the existing [issues and pull requests](https://github.com/halogenhq/halogen/issues) first.

- **For a bug**, include the smallest example that fails, so that another developer can see it too.
- **For a feature**, describe what the user wants to do, and where it belongs in the panel.
- **For a security problem**, don't open an issue. [Report it privately](support-policy.md#security-policy).

The rest of this page is for changes to the code.

## Finding the code

Halogen's repository holds every language, every renderer and this documentation. Before you start, read the [guide to the repository](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and the [design decisions](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md). The folder `.agents/skills` has instructions for each area.

A good way to learn an area is to follow one value. Start at the builder that a developer calls, then find the JSON it becomes, and then the control that draws it:

| Folder | What is in it |
|---|---|
| `contract/v1` | The JSON Schema files that describe what the server sends to the browser |
| `conformance` | The cases that every language and renderer must pass, such as HTTP requests, the output of builders, previews and browser tests |
| `rust/halogen`, `go/`, `php/src` | The panel, the resources, the builders, the requests and the test helpers |
| `rust/halogen-schema`, `go/schema`, `php/src/Schema` | The types of the JSON |
| `rust/halogen-macros` | The macros and derives |
| `packages/core` | The generated types, the logic in the browser, the registry, the messages and the design tokens |
| `packages/react`, `packages/vue`, `packages/svelte` | The renderers, each with its styles, the templates of the generators and the samples of this documentation |
| `packages/conformance` | The tests for renderers and custom elements |
| `rust/halogen-<renderer>`, and `<renderer>` in `go` and `php` | The built renderers, as each language ships them |
| `examples` | The files that the two demos share in every language, such as the components and the logos |
| `plugins` | The official plugins, such as Tags, each with a folder for every language |
| `examples/demo` in `rust`, `go` and `php` | The Forge, the demo of a magazine, with a plugin and a theme of its own |
| `examples/shop` in `rust`, `go` and `php` | Shop, the store that the samples of this documentation come from |

## Making a change [#develop]

Fork the repository, and clone your fork without the old versions of its files. The history holds many builds of the renderers, and Git gets an old file once a command asks for it:

```sh
git clone --filter=blob:none https://github.com/<your-name>/halogen
```

Create a branch with a name in lowercase, and write a test that fails first. Take the expected result from the [rules of the contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md), and not from what one language does today.

The right place for the test depends on what you change:

| What you change | Where the test goes |
|---|---|
| A request that every language answers | A case in `conformance/http` |
| Logic without a request | A case in `conformance/vectors` |
| Something in one language only | A test in that language, next to the feature in The Forge |

If you change the JSON, change all its parts together: the schema, its copy in each language, their types and the three renderers. Test a field that is missing and a field that is null as two cases. For a built-in component, add its output to the corpus and update the checksums. If a language should differ, write the reason into `conformance/parity/accepted.json`.

After a change to the schema, generate the TypeScript types again from the root of the repository:

```sh
npm run contract:types --workspace @halogenhq/core
```

If you changed the icons, also run `go generate ./schema` in `go/` and `composer icons` in `php/`.

## Checking your change

You only need to run the checks for the parts that you changed. On your pull request, CI runs the jobs for the areas that your change affects. The other databases, the other versions of Laravel, WebKit and Firefox run each night on `main`.

### Checking the frontend

Run these commands at the root of the repository:

```sh
npm ci
npm run check
npm run types:check
```

To run the tests of one package, name its workspace. For example, this draws every built-in component with the React renderer:

```sh
npm test --workspace @halogenhq/react -- corpus
```

For the other renderers, the workspaces are `@halogenhq/vue` and `@halogenhq/svelte`.

Each language contains a copy of the built renderers. On `main`, it's the copy of the last release. Build the copies before you run an example or a test that opens a page, and compare them with their sources:

```sh
npm run copies
npm run copies:check
```

Before you commit, run `npm run copies:restore`. CI writes the built files, the messages, the index of the documentation and the build of the demo before each release, so leave them out of your pull request. You write a few other copies yourself, such as those of `contract/v1`, and they belong in it. The file `scripts/copies.json` lists every copy, and `writer` says who writes it.

### Checking Rust

Run these commands in `rust/`, with the crate and the test that you changed:

```sh
cargo fmt --all
cargo clippy -p halogen --all-targets -- -D warnings
cargo test -p halogen --test parity
```

The test `parity` compares the builders with the shared corpus. For the types of the JSON, run `cargo test -p halogen-schema --test contract`. CI also builds the documentation of the crates, and runs `cargo machete` and `cargo deny check` for the dependencies. It reads their advisories if you change one.

### Checking Go

The linter is the binary of [golangci-lint](https://golangci-lint.run/docs/welcome/install/local/), at the version in `.golangci-lint-version`. Install it from `go/`:

```sh
curl -sSfL https://golangci-lint.run/install.sh | sh -s -- -b "$(go env GOPATH)/bin" "$(cat ../.golangci-lint-version)"
```

Then run these commands there, with the package that you changed:

```sh
gofmt -l ./form
golangci-lint run ./form/...
go tool -modfile=tools/go.mod govulncheck ./form/...
go test ./form/...
go mod tidy -diff
```

Shop, The Forge and each official plugin are modules of their own, so run the commands in their folders. The path of `govulncheck` is then `../../tools/go.mod` for Shop and The Forge, and `../../../go/tools/go.mod` for a plugin. The linter takes minutes on Shop, so CI runs it there at night. Don't commit a `go.work` file.

The tests of the applications write to a database, so give them one that you use for nothing else.

### Checking PHP

Run these commands in `php/`, with the test that you changed:

```sh
composer install
vendor/bin/pint --test
vendor/bin/phpstan analyse
vendor/bin/pest tests/ParityTest.php
```

`ParityTest` compares the builders with the shared corpus, and `tests/Contract` checks the types of the JSON. To run the whole suite of the package in several processes, use `vendor/bin/testbench package:test --parallel`. CI also runs `composer validate --strict`, and `composer audit` if you change a dependency.

Shop and The Forge are applications of their own, in `php/examples`. Run `composer install` and the same commands in their folders. Their whole suites run in several processes with `vendor/bin/pest --parallel` in The Forge and `php artisan test --parallel` in Shop.

### Checking an official plugin

The official plugins are in `plugins`, and their tests run on the Halogen of your branch. If a change to Halogen breaks one, repair it in the same pull request. For the Media library plugin, run the command of the language that you changed:

```sh
cd rust && cargo test -p halogen-media-library
cd plugins/media-library/go && go test ./...
cd plugins && composer install && vendor/bin/phpunit media-library/php/tests
npm test --workspace halogen-media-library
```

The repository of each plugin, such as `halogenhq/halogen-media-library`, is a read-only copy that a release writes, so open your pull request in Halogen's repository.

## Showing the feature

A feature also needs a place in the demo, where others can try it. Put it where a magazine would use it. The demo data must be the same each time, and a test picks its user by role.

Then add a row to the [coverage map](https://github.com/halogenhq/halogen/blob/main/examples/forge/coverage-map.md): the feature, where the magazine uses it and why, and its docs page. If the magazine has no use for the feature, leave it out and test it on its own.

## Writing the documentation

Change the page of the feature in the same pull request. A small fix goes where it belongs in the text. If the subject or the order of the page changes, rewrite the page, so that it still reads as one text.

The pages are in `docs/`, and one page serves every language. The samples come from Shop, where the same sample has the same name in each language. If you add a preview, register it in every language, because all are compared with the same stored result.

After you change a link or the menu, run this check:

```sh
npm run test:docs
```

## Opening a pull request

Make one commit for each change, and start its message with a verb, as in "Add a filter for dates". Include the documentation and the demo. In the description, write what the feature does, whether it breaks existing code and what you checked. If your change can affect what a browser shows, the tests in a browser start by themselves, with the renderer that you changed.

If users notice your change, add an entry for the changelog:

```sh
npx changie new
```

The command asks for a section. Most of them take one line for the list, such as `Added`, `Changed` or `Fixed`. Two are different:

- `Feature` is for a feature that needs a paragraph. The command also asks for its title, which becomes the heading above your text.
- `Upgrade` is one sentence that links to the upgrade guide. Add it when users must change something, and only once for each release.

Commit the file that appears in `.changes/unreleased`. You may add several entries. Don't edit `CHANGELOG.md`, because a release writes it from these files.

The maintainers [prepare the release](https://github.com/halogenhq/halogen/blob/main/roadmap/README.md#releasing). It sets the versions on a release branch, checks the copies, and is published after the checks pass and a maintainer approves it.
