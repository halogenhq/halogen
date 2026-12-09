---
title: Schema
description: The schema's version and its promise, the Inertia page components with their props types, and the TypeScript types generated from Rust.
type: reference
related:
  - core-concepts/schema
  - reference/javascript
  - extending/renderer-contract
  - project/versions
---

The schema is the versioned JSON that the panel's builders produce and its renderer draws. It travels to the browser as the props of Inertia pages, one page component per kind of page. Every type of it is a Rust type in `halogen-schema`, re-exported as `halogen::schema`, and the TypeScript that a renderer and your frontend code read is generated from those types.

## The version

| | |
|---|---|
| Version | `1`, the constant `halogen::schema::VERSION` in Rust and `VERSION` in `@halogenhq/core` |
| Where it shows | Every `Resource` and `Page` of the schema carries it as `v` |
| What changes it | Only a break in the JSON's shape, which only a major release of Halogen makes |

Version 1 is frozen: its keys are the contract that renderers and component authors build on. It includes the keys that features reserve and leave absent until they set them, such as a table's and a navigation item's `live`, an action's `queued` and `keyBindings`, an edited record's `version` and the `conflict` flash. It also covers each page's props and the payloads of the [write events](events.md#write-events).

Within a version, a release only adds keys that a payload may leave out, so JSON an older release produced still renders. From 1.0 on, a renamed key is read under its old name too for one minor release, by the server and by the renderer, and the upgrade guide says what to change. The renderer of a release also renders the version before its own.

## Who checks the version

| Check | Fails with |
|---|---|
| The panel's [boot](boot-errors.md) | A renderer whose `SCHEMA` isn't `VERSION`: "the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1" |
| The boot | A plugin, or an asset module, whose bundle lists another version |
| `assert_renderer_conforms::<R>()` | A renderer crate that declares another version, or whose bundle lacks a file of the contract |
| `@halogenhq/conformance` | A renderer that draws a case of the corpus with an unknown component, a console error or an accessibility violation |
| CI | A corpus file that changed without its checksum, `v1.sha256` |

The corpus, `packages/conformance/corpus/v1`, holds every built-in component, layout, column, filter and action in each of its states, generated from the builders. Each renderer renders it through `@halogenhq/conformance`. See [The renderer contract](../extending/renderer-contract.md).

## Page components

Each Inertia page names one of these components, the variants of `halogen::schema::PageComponent`. A renderer's page files carry the name after `Halogen/`, so `Halogen/Resources/Index` is `pages/Resources/Index.tsx` in `@halogenhq/react`.

| Component | The page | Props type |
|---|---|---|
| `Halogen/Auth/Login` | The login form | `AuthLoginProps` |
| `Halogen/Auth/RequestPasswordReset` | The form that asks for a reset link | `AuthRequestPasswordResetProps` |
| `Halogen/Auth/ResetPassword` | The form the reset link opens | `AuthResetPasswordProps` |
| `Halogen/Auth/Register` | Where guests sign up | `AuthRegisterProps` |
| `Halogen/Auth/EmailVerificationPrompt` | The prompt to verify the email address | `AuthEmailVerificationPromptProps` |
| `Halogen/Auth/MultiFactorChallenge` | The second step of a login | `AuthMultiFactorChallengeProps` |
| `Halogen/Auth/SetUpRequiredMultiFactorAuthentication` | Where a user whom the panel requires a second factor of sets one up | `AuthSetUpRequiredMultiFactorAuthenticationProps` |
| `Halogen/Auth/ConfirmPassword` | Where a user confirms it's them before an action that requires it | `AuthConfirmPasswordProps` |
| `Halogen/Dashboard` | A dashboard and its widgets | `DashboardProps` |
| `Halogen/Error` | A failed visit, such as a record that doesn't exist | `ErrorProps` |
| `Halogen/Pages/Show` | A schema page, a record page or the profile | `PagesShowProps` |
| `Halogen/Resources/Index` | A resource's list | `ResourcesIndexProps` |
| `Halogen/Resources/Create` | A resource's create page | `ResourcesCreateProps` |
| `Halogen/Resources/Edit` | A record's edit page | `ResourcesEditProps` |
| `Halogen/Resources/View` | A record's View page | `ResourcesViewProps` |
| `Halogen/Resources/Related` | A record's page of one relation manager | `ResourcesRelatedProps` |
| `Halogen/Activity/Index` | The activity log | `ActivityIndexProps` |
| `Halogen/OAuth/Authorize` | The OAuth consent screen of an AI client | |
| `Halogen/Screens/Show` | A screen the assistant composed | |

Every props type holds `SharedProps`, flattened: `panel`, the panel's brand, navigation and user menu; `translations`, the messages of the request's locale; `auth`, the logged-in user; and the props that load after the page, such as `navigationBadges`, `unreadDatabaseNotificationsCount`, `databaseNotifications`, `renderHookProps` and the tenant menu's tenants. A [custom page](../panels/custom-pages.md) renders under a component name of your own, outside `Halogen/`, with props your `CustomPage` types.

## The main schema types

| Type | Describes |
|---|---|
| `Resource` | A resource as its pages see it: `v`, `slug`, its labels, its form, table and infolist, its content width and its breadcrumbs |
| `Page` | A schema page: its title, subheading, form and header actions |
| `Form`, `Component` | A form and each field or layout component in it, by its `component` name and `props` |
| `Infolist` | A View page's entries |
| `Table`, `Column`, `Filter` | A list, its columns and its filters |
| `Action` | An action's trigger, modal and state |
| `Widget` | A widget of a dashboard or a resource's page |
| `Panel`, `NavigationItem`, `NavigationGroup` | The panel's shell and navigation |
| `Notification`, `Flash` | A toast, and what a response flashes |
| `Expr` | A field's condition, as `field(Product::featured).is_true()` sends it, which the browser evaluates |
| `ResourceRecord` | A record as the page received it, its projected columns by name |
| `Icon`, `Color` | The lucide icons and the schema's colors |

docs.rs shows each type's every field: [`halogen_schema`](https://docs.rs/halogen-schema/latest/halogen_schema/), with the props in [`halogen_schema::props`](https://docs.rs/halogen-schema/latest/halogen_schema/props/).

## The generated TypeScript

`cargo test -p halogen-schema` writes `packages/core/src/schema.gen.ts` from the Rust types with ts-rs, and fails when the committed file differs. Your code imports the types from `@halogenhq/core`, never from a path:

```ts {title="resources/js/halogen/components/stock-gauge.tsx"}
import type { CustomColumnProps, ResourcesIndexProps } from '@halogenhq/core';
```

The file starts with the version and the page components:

```ts {title="packages/core/src/schema.gen.ts"}
// Generated by `cargo test -p halogen-schema`. Do not edit.

import type { Records } from "./paginator";

export const VERSION = 1;
```

Each Rust doc comment becomes the type's or field's TSDoc, so an editor shows the same words docs.rs does. Field names are camelCase, as the JSON is, while a record's attributes keep their column names, such as `shipping_country`. A key that a payload may leave out is optional, as `recordTitleAttribute?: string | null` on `Resource`. The props of a [custom component](../extending/custom-components.md) are generated the same way, from the `Props` struct that derives `TS`, into a `.gen.ts` file beside the component.

## See also

- Concept: [The schema](../core-concepts/schema.md)
- Reference: [`@halogenhq/core` and `@halogenhq/react`](javascript.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Reference: [Version support](../project/versions.md)
