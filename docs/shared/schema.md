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

The schema is the versioned JSON that a panel's backend sends its renderer: the resources and pages that the builders declare, and each page's props.

## The version

| | |
|---|---|
| Version | `1`, the constant `halogen::schema::VERSION` in Rust and `VERSION` in `@halogenhq/core` |
| Where it shows | Every `Resource` and `Page` of the schema carries it as `v` |
| What changes it | Only a break in the JSON's shape, which only a major release of Halogen makes |

Version 1 covers resource and page schemas, Inertia props and [write-event payloads](../rust/reference/events.md#write-events). Its reserved keys include `live` on tables and navigation items, `queued` and `keyBindings` on actions, record `version` and flash `conflict`. Payloads omit these keys until used.

Within a schema version, every addition is optional. A change that breaks the shape takes a major release of Halogen. From 1.0, a renamed key keeps its earlier spelling for one minor release on both the server and the renderer, and the upgrade guide gives the steps. A renderer supports the schema version before its own as well as its own.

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

A page component is the name that the server renders a built-in Inertia page under; in Rust, `halogen::schema::PageComponent` holds them. The React renderer takes the part after `Halogen/` as its page's path: `Halogen/Resources/Index` resolves to `pages/Resources/Index.tsx`.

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
| `Halogen/OAuth/Authorize` | Consent for an OAuth client | `OauthAuthorizeProps` |
| `Halogen/Screens/Show` | A composed screen | |

Each page's props are the props that every page shares, `SharedProps`, with the page's own beside them; the generated types compose the two, as `SharedProps & { .. }`. The shared props include `panel`, `translations` and `auth`. Navigation badges, notifications, render-hook props, queued runs and tenants arrive when the page asks for them or after it loads.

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
| `Expr` | An expression on a field, as `field(Product::featured).is_true()` sends it, which the browser evaluates |
| `ResourceRecord` | A record as the page received it, its projected columns by name |
| `Icon`, `Color` | The lucide icons and the schema's colors |

In Rust, [`halogen_schema`](https://docs.rs/halogen-schema/latest/halogen_schema/) lists the schema's fields and [`halogen_schema::props`](https://docs.rs/halogen-schema/latest/halogen_schema/props/) the pages' props.

## The generated TypeScript

Halogen's contract, the JSON Schema files in `contract/v1`, describes the wire. json2ts generates `packages/core/src/contract.gen.ts` from it, one type per definition of the contract under the definition's name, and `npm run check` fails when the committed file differs. Import the types from the package's entry:

```ts {title="resources/js/halogen/components/stock-gauge.tsx"}
import type { CustomColumnProps, ResourcesIndexProps } from '@halogenhq/core';
```

The generated file declares the schema version:

```ts {title="packages/core/src/contract.gen.ts"}
export type Version = 1;
```

The contract's descriptions become TSDoc. Schema properties are camelCase, and record attributes keep their column names, such as `shipping_country`. A key that a payload may leave out becomes an optional property, such as `recordTitleAttribute?: string | null`.

A [custom component](../rust/extending/custom-components.md) describes its props in a `.schema.json` beside the component, from which json2ts generates its `.schema.d.ts`. [The schema](../rust/concepts/schema-and-renderers.md) explains this flow; the [JavaScript reference](javascript-core.md) lists imports and [Version support](../rust/getting-started/compatibility.md) describes release compatibility.
