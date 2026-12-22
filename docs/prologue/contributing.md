---
title: Contributing
description: Trace a change to its source, update shared cases and run focused checks before submitting a pull request.
type: how-to
related:
  - shared/support-policy
  - shared/schema
  - shared/write-a-renderer
---

Start with a behavior another developer can reproduce. Search existing issues and pull requests. For a bug, give the smallest failing case. For a feature, describe the task and where it belongs in the panel. [Report vulnerabilities privately](support-policy.md#security-policy).

## Find the implementation

Read the [repository guide](https://github.com/halogenhq/halogen/blob/main/AGENTS.md), the skill for the area and the [design decisions](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md). Follow a value from the builder through its serialized form to the control that displays it.

| Directory | Responsibility |
|---|---|
| `contract/v1` | JSON Schema definitions and extension points |
| `conformance` | Builder output, presence, parity, shared logic, HTTP cases, preview scenes and browser scenarios |
| `rust/halogen`, `go/` | Panel, resources, builders, requests and test helpers |
| `rust/halogen-schema`, `go/schema` | Wire types |
| `rust/halogen-macros` | Declaration macros and derives |
| `packages/core` | Generated types, browser logic, registry, catalog and tokens |
| `packages/react` | Renderer, styles and generator templates |
| `packages/conformance` | Renderer and element suites |
| `rust/halogen-react`, `go/react` | Embedded renderer packages |
| `examples/demo` in each implementation | The Forge, its seeded magazine and the Redirects plugin |
| `examples/shop` in each implementation | Shop, its store and the documentation samples |

## Develop and check a change [#develop]

Work on a lowercase branch. Write the case first. Derive expected results from the [contract rules](https://github.com/halogenhq/halogen/blob/main/contract/README.md). A shared request belongs in `conformance/http`. Use a vector for pure logic and a focused feature test for implementation-specific behavior.

For a wire change, update the schema, both backend copies, their types and the renderer together. Cover absence and explicit null separately. Add corpus cases and checksums for built-ins. Explain intentional differences in `conformance/parity/accepted.json`.

Regenerate types from the root when definitions change. For icon changes also run `go generate ./schema` in `go/`.

```sh
npm run contract:types --workspace @halogenhq/core
```

### Frontend and embedded files

Run the relevant checks at the repository root. Use `npm run copies` when local backend tests need rebuilt assets.

```sh
npm ci
npm run check
npm run types:check
npm run test:docs
npm run copies
npm run copies:check
```

Run a focused workspace test for changed behavior. For example, the renderer's corpus exercises its production components.

```sh
npm test --workspace @halogenhq/react -- corpus
```

After local checks, run `npm run copies:restore` to restore CI-managed files. Keep bundles, embedded catalogs, generated documentation indexes and demo build output out of the pull request. Keep manually maintained contract copies in it.

### Workspace checks

In `rust/`, select the affected crate and test target. The builder parity check uses the shared corpus.

```sh
cargo fmt --all
cargo clippy -p halogen --all-targets -- -D warnings
cargo test -p halogen --test parity
```

Use `cargo test -p halogen-schema --test contract` for wire types. CI also checks documentation, dependency usage with `cargo machete`, and dependency policy with `cargo deny check`.

### Module checks

In `go/`, use the pinned tools in `tools/go.mod`. For example, check the form package with these commands.

```sh
gofmt -l ./form
go tool -modfile=tools/go.mod golangci-lint run ./form/...
go tool -modfile=tools/go.mod govulncheck ./form/...
go test ./form/...
go mod tidy -diff
```

Run checks from the module owning the change. Shop and The Forge use `../../tools/go.mod` and the Redirects plugin uses `../../../../tools/go.mod`. Keep local `go.work` files uncommitted. Use a dedicated test database for application cases.

## Show the result

Place the feature where the magazine needs it. Keep seed data deterministic and identify each persona by role. Update the [coverage map](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#coverage-map) with declarations and tests in both implementations. If the feature has no place in the magazine, record it under **Not placed**.

Rewrite each affected page from a blank file. Keep common text together in `docs/<section>`. Give matching Shop regions the same ID. Register each preview in both scene maps and compare against one frozen scene. Run `npm run test:docs` after editing links or sidebar entries.

## Submit the change

Use one logical change per commit with an imperative subject. Include the docs and the example. Describe the behavior, compatibility impact and checks in the pull request. The `e2e` label adds browser coverage.

Run `npx changie new` for each change that a user notices. Pick its section, write one line and commit the file it adds to `.changes/unreleased`. A pull request can hold several entries in different sections. A release writes `CHANGELOG.md` from them, so leave that file alone.

Maintainers [prepare and publish](https://github.com/halogenhq/halogen/blob/main/.github/workflows/release.yml) from one changelog section, which Changie gathers from the entries. Preparation checks copies and writes versions on the release branch. Publication waits for the release checks and approval.
