---
title: Requirements and compatibility
description: The Rust, Laravel for Rust, database, browser and deployment requirements, and the surfaces that plugins and themes rely on across releases.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
  - plugins/reference
---

Halogen's Rust edition needs the language and framework versions that its release declares, and the database driver that your application chooses.

| Requirement | Supported configuration |
|---|---|
| Rust | 1.99 or later, as `rust-version` declares |
| Laravel for Rust | `^0.3.0` for Halogen 0.2 |
| Renderer | `halogen-react` of the same Halogen release |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

Install `halogen` and `halogen-react` of the same release. `halogen` re-exports the schema's types and the macros, so an application declares neither crate. Commit `Cargo.lock`, which records the versions that the build resolved.

The repository tests Laravel for Rust at the lowest version Halogen supports, at its latest release and on its `0.x` branch. The caret requirement accepts each compatible framework release; it doesn't pin the lowest one.

Before 1.0, a minor release may change the public API, and the latest minor receives the fixes. Read the [upgrade guides](../upgrade/index.md) before you move to another minor, and the [changelog](../../shared/changelog.md) for what each release changes.

### Security support [#security-fixes]

Before 1.0, the latest minor alone receives security fixes. From 1.0, the latest major and the one before it receive them, the one before for a year after its successor's release. The framework and the database engines keep their own support periods.

## Database drivers

| Engine | The application's framework feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL and MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

The `halogen` crate enables the framework's `database` feature and names no driver; your application's feature completes it. A connection URL doesn't compile in a driver that the features leave out.

The [database reference](../reference/databases.md) lists what search and ordering do on each engine. Accent-insensitive search on PostgreSQL needs its extension's migration, and SQLite folds letters its own way, so check those rules before you promise the same matches on every engine.

## Browsers and operating systems

The panel is a browser application that runs with JavaScript. Its encrypted history needs a secure context, which HTTPS or localhost gives. Test the devices your users have, with your deployed theme and your own controls, for accessibility as well as layout.

The browser suite in `conformance/browser` runs Chromium. That covers one engine, not a matrix of browsers and versions. A feature that depends on the browser, such as passkeys, needs its own checks on the devices you deploy to.

Development follows the framework's setup for each operating system: [Laravel for Rust's installation](https://laravel.com/rust/docs/0.x/installation) covers macOS, Linux and Windows. Build the production binary for the operating system and architecture it runs on; the database driver and the TLS configuration are part of that build.

## Node and optional capabilities

Serving the panel runs no Node process: the renderer's crate carries its bundle. Your application's frontend, your themes and your asset modules have build requirements of their own. This repository's npm workspace declares Node 24 or later.

[Optional capabilities](../reference/optional-features.md) lists the Cargo features. Storage, notifications, imports, broadcasting and the machine interfaces need their application configuration too: a compiled feature doesn't provision the service behind it.

## Product and schema versions [#the-schema]

The crates and the npm packages share one product version. The Go module joins the same numbering at Go parity, with `go/vX.Y.Z` tags since it lives under `go/`, and doesn't change a Rust application's requirements.

The wire carries its own version, `v: 1`, apart from the product's. The renderer and each plugin declare the schema version they were built for, and the boot refuses one that differs from Halogen's. The [schema reference](../../shared/schema.md#versioning) states which payload changes a version allows and why a renderer reads the version before its own.

## What plugins and themes rely on

A plugin or a theme builds on surfaces that Halogen keeps stable across releases, so that it keeps working when the application upgrades:

| Surface | What it holds |
|---|---|
| The Rust plugin API | [`Plugin<U, P>`](../plugins/reference.md): `ID`, `SCHEMA`, `Config`, `register` and `boot`, the panel's builder methods that `register` calls, and `AssetModule` with its manifest |
| The registry | `@halogenhq/core/registry`: `registerHalogenComponent`, `registerHalogenPage`, `registerHalogenElement`, `registerHalogenIcon` and `registerHalogenEditorExtensions` |
| The element contract | [What a custom element receives and sends](../../shared/element-contract.md): props as properties, `controlId`, `pageTitle` and `describedBy`, the `halogen-change` and `halogen-layout` events, `focusout`, and the light DOM |
| The import map's specifiers | Halogen's `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, and the React renderer's `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core` |
| `@halogenhq/react`'s exports | [Its entry](../../shared/javascript-react.md) for components that render inside the panel, and `@halogenhq/react/app.css` |
| Render hook names | [The places](../../shared/render-hook-places.md) that a render hook names, such as `headEnd` and `loginFormBefore` |
| Write events | [`RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`](../concepts/writes.md#hooks-and-write-events), with their actor, resource, key and changed fields |
| The tokens | [The design tokens](../../shared/design-tokens.md), the CSS custom properties that a theme sets |
| The CSS hooks | [The `data-halogen-*` attributes](../../shared/css-hooks.md) that name the panel's parts and their states |

Each surface follows the same rule:

- **An addition arrives in a minor release.** A new method, export, specifier, event, token, hook, value or state leaves what exists as it is.
- **A rename waits for a major release, with one minor release of overlap.** The minor release before it carries the old name and the new one side by side, the old one deprecated where the language can say so, so that a plugin or a theme moves to the new name before the old one goes.
- **A removal waits for a major release** in the same way, after a minor release that says what replaces it.

Before 1.0, every minor release may break, as Cargo and npm read `0.x` versions. The rule keeps its shape there: a rename sets both names in one minor release and drops the old one in the next, and the [upgrade guide](../upgrade/index.md) of each release lists what it renames.

Everything else is a plugin's or a theme's own risk: the renderer's markup, its classes and `data-slot` values, its internal modules, and the files of its bundle.

### Why a plugin's schema version must equal Halogen's

A plugin's `SCHEMA` must equal the schema version of the Halogen it runs on, and each of its asset modules lists the same version, or the boot refuses the plugin. The renderer, unlike it, reads the version before its own as well.

The two read the wire from opposite sides of an upgrade. The panel always writes the schema of its own Halogen, through the same builders that the plugin's Rust half calls. A renderer reads that schema, and reads the version before it too, so that a backend can upgrade its schema while a renderer of the new version still draws it: a newer reader of an older writer, which the [frontend conformance suite](../../shared/frontend-conformance.md) proves with the frozen corpus of every version the renderer reads.

A plugin's bundle is prebuilt against the `@halogenhq/core` of its release, and the application can't rebuild it. A bundle built for an older version would be an older reader of a newer writer: it would receive props and components it doesn't know, and nothing has tested it against them. Refusing it at boot names the plugin to update before a page draws wrong.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Reference: [CSS hooks](../../shared/css-hooks.md)
- Reference: [Databases](../reference/databases.md)
- How-to: [Review a deployment](../deployment/checklist.md)
