---
title: Schema
description: The versioned schema contract, page components, props and generated TypeScript types.
type: reference
related:
  - concepts/schema-and-renderers
  - shared/javascript-core
  - extending/renderer-integration
  - getting-started/compatibility
---

The schema defines the versioned JSON contract between Halogen's Rust builders and a renderer.

## The version

| | |
|---|---|
| Version | `1`, the constant `halogen::schema::VERSION` in Rust and `VERSION` in `@halogenhq/core` |
| Where it shows | Every `Resource` and `Page` of the schema carries it as `v` |
| What changes it | Only a break in the JSON's shape, which only a major release of Halogen makes |

Version 1 covers resource and page schemas, Inertia props and [write-event payloads](../rust/reference/events.md#write-events). Its reserved keys include `live` on tables and navigation items, `queued` and `keyBindings` on actions, record `version` and flash `conflict`. Payloads omit these keys until used.

Within a schema version, additions must be optional. A breaking shape change requires a major Halogen release. From 1.0, a renamed key accepts its earlier spelling for one minor release on both the server and renderer, with migration instructions in the upgrade guide. Renderers support the preceding schema version as well as their own.

## Who checks the version

| Check | Fails with |
|---|---|
| The panel's [boot](../rust/reference/boot-errors.md) | A renderer whose `SCHEMA` isn't `VERSION`: "the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1" |
| The boot | A plugin, or an asset module, whose bundle lists another version |
| `assert_renderer_conforms::<R>()` | A renderer crate that declares another version, or whose bundle lacks a file of the contract |
| `@halogenhq/conformance` | A renderer that draws a case of the corpus with an unknown component, a console error or an accessibility violation |
| Builder parity | A builder whose output for a case of `conformance/parity/cases.json` differs from its frozen corpus file |
| CI | A corpus file that changed without its checksum, `v1.sha256` |

The frozen corpus in the repository's `conformance/corpus/v1` exercises built-in components and their states: every renderer draws it, and every language's builders reproduce it. The [renderer contract](../rust/extending/renderer-integration.md) describes the corpus, bundle checks and conformance suites.

## Page components

`halogen::schema::PageComponent` names built-in Inertia pages. The React renderer uses the part after `Halogen/` as its page path: `Halogen/Resources/Index` resolves to `pages/Resources/Index.tsx`.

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
| `Halogen/OAuth/Authorize` | Consent for an OAuth client | `OAuthAuthorizeProps` |
| `Halogen/Screens/Show` | A composed screen | |

Rust page-props structs flatten `SharedProps`; their generated TypeScript names only page-specific props because Inertia's `sharedPageProps` supplies the shared type. Shared values include `panel`, `translations` and `auth`. Optional or deferred values include navigation badges, notifications, render-hook props, queued runs and tenants.

A [custom page](../rust/pages/custom-pages.md) registers its own component name outside `Halogen/` and receives the props its Rust type declares.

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

[`halogen_schema`](https://docs.rs/halogen-schema/latest/halogen_schema/) lists schema fields. [`halogen_schema::props`](https://docs.rs/halogen-schema/latest/halogen_schema/props/) lists page-props types.

## The generated TypeScript

Halogen's contract, the JSON Schema files in `contract/v1`, describes the wire, and json2ts generates `packages/core/src/contract.gen.ts` from it; `npm run check` fails when the committed file differs. Import its types through the package entry:

```ts {title="resources/js/halogen/components/stock-gauge.tsx"}
import type { CustomColumnProps, ResourcesIndexProps } from '@halogenhq/core';
```

The generated file declares the schema version:

```ts {title="packages/core/src/contract.gen.ts"}
export type Version = 1;
```

The contract's descriptions become TSDoc. Schema properties use camelCase; record attributes retain column names, such as `shipping_country`. Optional payload keys become optional properties, such as `recordTitleAttribute?: string | null`.

A [custom component](../rust/extending/custom-components.md) describes its props in a `.schema.json` beside the component, from which json2ts generates its `.schema.d.ts`. [The schema](../rust/concepts/schema-and-renderers.md) explains this flow; the [JavaScript reference](javascript-core.md) lists imports and [Version support](../rust/getting-started/compatibility.md) describes release compatibility.
