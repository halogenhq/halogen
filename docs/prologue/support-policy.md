---
title: Support Policy
description: Find out which releases receive fixes, which Laravel versions and browsers a panel supports, how accessible it is and what your plugins and themes may rely on.
type: reference
related:
  - prologue/release-notes
  - prologue/upgrade/index
  - resources/models
  - shared/schema
  - customization/design-tokens
---

## Introduction

Before 1.0, the latest minor release of Halogen gets features, bug fixes and security fixes. The minor before it gets security fixes for 30 days after the latest came out. To keep receiving fixes, move to each minor release with its [upgrade guide](upgrade/index.md).

From 1.0, features go to the latest major release. The major release before it receives bug fixes until the next one comes out. It receives security fixes for one year after its successor came out.

## Laravel versions [#laravel-versions]

Each minor release of Halogen runs on one minor release of Laravel Rust and Laravel Go, and on one major release of Laravel PHP:

| Halogen | Laravel Rust | Laravel Go | Laravel PHP | Support | Docs |
|---|---|---|---|---|---|
| 0.8 | 0.7 | 0.7 | 13.47 or a later 13 release | Supported | [0.8.0](https://github.com/halogenhq/halogen/tree/v0.8.0/docs) |
| 0.7 | 0.5 | 0.5 | 13.47 or a later 13 release | Security fixes until January 26, 2027 | [0.7.0](https://github.com/halogenhq/halogen/tree/v0.7.0/docs) |
| 0.6 | 0.5 | 0.5 | None | Security fixes until January 25, 2027 | [0.6.3](https://github.com/halogenhq/halogen/tree/v0.6.3/docs) |
| 0.5 | 0.4 | 0.4 | None | Ended | [0.5.1](https://github.com/halogenhq/halogen/tree/v0.5.1/docs) |
| 0.4 | 0.4 | None | None | Ended | [0.4.1](https://github.com/halogenhq/halogen/tree/v0.4.1/docs/rust) |
| 0.3 | 0.3 | None | None | Ended | [0.3.0](https://github.com/halogenhq/halogen/tree/v0.3.0/docs/rust) |
| 0.2 | 0.3 | None | None | Ended | [0.2.0](https://github.com/halogenhq/halogen/tree/v0.2.0/docs) |
| 0.1 | 0.2 | None | None | Ended | [0.1.0](https://github.com/halogenhq/halogen/blob/v0.1.0/README.md), a README |

The last column leads to the docs of that release on GitHub. A page there may name the file of a sample instead of showing it. Open the file at the same tag to read the code.

To see which version your application has, run :rust[`cargo tree -p laravel-rust --depth 0`]:go[`go list -m go.laravel.com`]:php[`php artisan --version`]. :rust[If it's older than the one in the table, update Laravel first.]:go[If it's older than the one in the table, update Laravel first.]:php[If it's older than 13.47, update Laravel first.] A :rust[patch]:go[patch]:php[minor or patch] release of Laravel works without a release of Halogen.

## Browsers [#browsers]

A panel works in these browsers, on a computer, a tablet or a phone:

| Browser | Oldest version | Came out in | How it's tested |
|---|---|---|---|
| Chrome and Edge | 111 | March 2023 | The browser suite runs in the current Chromium, and 111 is tested by hand. |
| Firefox | 128 | July 2024 | By hand, in version 128. |
| Safari on macOS and iOS | 16.4 | March 2023 | A part of the browser suite runs each night in the current WebKit, the engine of Safari. Safari 16.4 itself isn't tested. |

An older browser may draw a panel wrongly, or show an empty page.

Passkeys need Chrome or Edge 129, Firefox 119, or Safari 18.4. In an older browser, your team logs in with their password and another [second factor](../users/multi-factor-authentication.md).

A few details need a newer browser than the oldest one, such as a text box that grows while you type. Without them, the panel still works.

Your own [components](../customization/custom-components.md) and stylesheets run in the browsers that you build them for.

## Accessibility [#accessibility]

A panel should work for everyone on your team, also with a keyboard, a screen reader or larger text. Halogen aims for the [Web Content Accessibility Guidelines](https://www.w3.org/TR/WCAG22/) 2.2 at level AA.

That is an aim, and not a statement that a panel conforms. Nobody outside the project has audited it. It also has one known exception: the edge of a field has less contrast than the guidelines ask for. Your theme can [make it stronger](../customization/design-tokens.md#strengthening-the-edge-of-a-field).

These checks run in Chromium on each pull request that changes what a browser shows:

- [axe](https://github.com/dequelabs/axe-core) looks for problems on the pages of an example application, in light and dark mode. It also checks dialogs, menus and the assistant.
- Other tests measure what axe can't, such as the contrast of a checkbox and of the ring around the control in use.
- The rest follow the focus as dialogs open and close, read what a screen reader is told, and check that a page fits a narrow window.

A tool finds only a part of the problems. It can't tell whether a label makes sense, for example.

If you have to meet a law or a contract, have your own panel tested. The result also depends on what you add: your labels, your colors, the alternative text of your images and your [own components](../customization/custom-components.md).

If something in a panel keeps you from using it, please [open an issue](https://github.com/halogenhq/halogen/issues). Name the page, your browser and the tool you use.

## What a release may change

Before 1.0, a minor release may rename or remove public methods, and the old names stop working. The upgrade guide lists them. A patch release only adds and fixes things.

From 1.0, a minor release only adds things too. Something is renamed or removed in a major release only. The minor release before it tells you the replacement, and accepts both names.

### What counts as an addition [#additions]

Each change in this table counts as an addition. The second column says how to write code that keeps working:

| A release may add | Your code keeps working if you |
|---|---|
| A field to one of Halogen's types | :rust[Build the type with its constructor, or end it with `..Default::default()`. End a pattern that takes it apart with `..`.]:go[Name the fields when you build one, and use the defaults for the rest.]:php[Name the arguments when you build one, and use the defaults for the rest.] |
| A case to an enum | :rust[Give each `match` a `_` arm.]:go[Give each `switch` a `default`.]:php[Give each `match` a `default` arm.] In TypeScript, give each `switch` a `default`. |
| A method to :rust[a trait]:go[a struct]:php[a class] of Halogen | :rust[Do nothing. The method has a default.]:go[Do nothing. If you embed the struct, your own method of that name wins.]:php[Keep the methods of a class that you extend compatible with its own.] |
| A property to what the server sends: the props of a page, a broadcast, or an answer of the [HTTP API](../ai-and-api/http-api.md) | Ignore a property that you don't know. |
| An address, or an optional parameter, to the HTTP API | Do nothing. |
| A tool, or an optional argument of one, to the [MCP server](../ai-and-api/mcp-server.md) | Do nothing. An AI app reads the list of tools when it connects. |

:::rust
You may implement a trait of Halogen, such as `ActivityLogStore`, which keeps the table of a feature. A release never adds a method without a default to it. The traits of `halogen::testing` are for calling only.
:::

:::go
You may implement an interface of Halogen, such as `ActivityLogStore`, which keeps the table of a feature. A release never adds a method to it. It adds an interface of its own, which your type may implement too.
:::

:::php
You may implement an interface of Halogen, such as `Plugin` or `HasLabel`. A release never adds a method to it. It adds an interface of its own, which your class may implement too.
:::

### What isn't promised [#internal]

These parts belong to Halogen itself and may change in any release:

- :rust[An item that the [documentation of the crates](../reference/method-names.md#package-apis) leaves out.]:go[A package under `internal`, which Go doesn't let you import.]:php[A class or a method marked `@internal`.]
- An export of an npm package marked [`@internal`](../shared/javascript-packages.md#internal).
- The words of a message, an error or the description of a tool. To tell errors apart, read their status or code.
- The HTML inside the panel, and its default colors.

:::rust
The types in `halogen::schema` describe what the server sends to the browser. A release may add an optional field to any of them, also to one without a default. You may read them all, but only build those that have a `Default`.
:::

:::go
The types in the package `schema` describe what the server sends to the browser. A release may add an optional field to any of them.
:::

## Matching the versions of packages

Halogen consists of several packages, which are released together with one version. Use the same version for all the ones you have:

| Where | Packages |
|---|---|
| Laravel Rust | `halogen`, `halogen-schema`, `halogen-macros`, and the renderers `halogen-react`, `halogen-vue` and `halogen-svelte` |
| Laravel Go | `halogenhq.dev/halogen`, which includes the renderers in `react`, `vue` and `svelte` |
| Laravel PHP | `halogen/halogen`, which includes the renderers `Halogen\React\React`, `Halogen\Vue\Vue` and `Halogen\Svelte\Svelte` |
| npm | `@halogenhq/core`, `@halogenhq/conformance`, and the renderers `@halogenhq/react`, `@halogenhq/vue` and `@halogenhq/svelte` |
| Every language | The official plugins, such as Tags, from 0.8. Halogen 0.7 takes their version 0.3 |

To see which version your application has, run :rust[`cargo tree -p halogen --depth 0`]:go[`go list -m halogenhq.dev/halogen`]:php[`php artisan about --only=halogen`]. Add it when you [report a bug](https://github.com/halogenhq/halogen/issues/new?template=bug-report.yml).:php[ The command also lists your panels and their renderer, and tells you whether the panels are cached.]

Each release has a tag, `vX.Y.Z`. The Go module has a tag of its own on the same commit, `go/vX.Y.Z`, and you ask for `vX.Y.Z` in your `go.mod`.

A tag never changes. If a release is broken, a later version corrects it, and that version also retracts the broken one for Go. To use a development version from `main`, take all packages from the same commit.

## What plugins and themes may rely on

A plugin or a theme may rely on these parts, which follow the rules above:

- how a plugin is registered and started, its configuration, and the builders
- the events that a write sends
- the assets that a plugin declares, and the [imports](../shared/renderer-contract.md#the-import-map) it shares with the panel
- the [registry and the exports](../shared/javascript-packages.md) of the npm packages that aren't marked `@internal`
- the [properties and events](../shared/element-contract.md) of custom elements
- the places of [render hooks](../customization/render-hooks.md)
- the names and drawings of icons
- the [design tokens](../customization/design-tokens.md) and the CSS hooks

A panel and its renderer agree on a [version of the schema](../shared/schema.md#versioning), which is checked when the application starts. A renderer is tested with the current version and the one before it. A renderer of your own uses parts of `@halogenhq/core` that are marked `@internal`, so let it [require one exact version](../shared/index.md#building-a-renderer) of that package. The JavaScript that a plugin ships works with the version it declares, and with no other.

### The version of the theme contract [#the-theme-contracts-version]

A theme in a package names the version of the theme contract that it follows. The current version is 3, and it has nothing to do with the version of the schema. The application doesn't start with a theme for another version.

The version stays the same when Halogen adds tokens, hooks, values or states. It goes up when one of them is removed, is renamed or means something else. The stylesheet of your own application has no version.

## Reading the changelog [#changelog]

The [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) lists every change of a release. The same text is on the page of the [releases](https://github.com/halogenhq/halogen/releases):

| Release | Changes |
|---|---|
| 0.8 | [0.8.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#080---2026-12-27) |
| 0.7 | [0.7.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#070---2026-12-26) |
| 0.6 | [0.6.3](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#063---2026-12-24), [0.6.2](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#062---2026-12-24), [0.6.1](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#061---2026-12-24), [0.6.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#060---2026-12-23) |
| 0.5 | [0.5.1](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#051---2026-12-22), [0.5.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#050---2026-12-21) |
| 0.4 | [0.4.1](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#041---2026-12-17), [0.4.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#040---2026-12-17) |
| 0.3 | [0.3.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#030---2026-12-15) |
| 0.2 | [0.2.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#020---2026-12-10) |
| 0.1 | [0.1.0](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md#010---2026-12-08) |

This documentation has two versions. Read `0.x` for the latest release, and `main` for what is in development. For an older release, open its docs from the [table above](#laravel-versions).

## Reporting a vulnerability [#security-policy]

If you find a security problem, [report it privately on GitHub](https://github.com/halogenhq/halogen/security/advisories/new). Don't describe it in an issue, a discussion or a pull request. Include:

- the package, with its version or commit
- the steps to reproduce the problem
- the access that an attacker needs
- what the attacker can do with it

If the problem is in a dependency, report it to that project. If you aren't sure where it belongs, report it to us and we may forward it.

You get an answer within 7 days. If we confirm the problem, the fix ships in a release with an advisory that names you, unless you decline. We can't promise a date for a fix. It goes to the releases that the [table](#laravel-versions) lists as supported or with security fixes.
