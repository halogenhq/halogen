---
title: Glossary
description: Definitions of Halogen terms and their closest Filament equivalents.
type: reference
related:
  - reference/filament-map
  - concepts
  - getting-started/coming-from-filament
---

This glossary defines the terms used in Halogen's documentation and their closest Filament 6 equivalents. Each term has one meaning, in the docs, the Rust API and the schema alike.

| Term | Meaning | Filament |
|---|---|---|
| ability | A policy method deciding one operation, such as `OrderPolicy::ship` | policy method |
| action | A typed operation with authorization, input and a result; `Action<R>` runs on one record | `Action` |
| action group | An `ActionGroup` menu containing several actions behind one trigger | `ActionGroup` |
| activity log | Stored entries recording the actor, record, operation and time, displayed in timelines and an Activity page | none; a plugin |
| asset module | A built JavaScript entry loaded through `AssetModule` to register application components | registered `Js` asset |
| assistant | The panel's AI conversation interface, using your provider and the signed-in user's access | none |
| boot check | The checks that reject inconsistent panel declarations when the application starts | none |
| bulk action | An operation on selected records, handled individually by `BulkAction` or together by `BulkCollectionAction` | `BulkAction` |
| callback | A closure that the server alone runs, which a setter ending in `_with` takes, such as `label_with` | closure argument |
| catalog | Messages identified by keys, supplied by Halogen's English JSON or an application enum deriving `Catalog` | translation files |
| cluster | A group of resources and pages sharing a navigation item, route prefix and sub-navigation | cluster |
| column | A displayed table value, declared by a builder such as `TextColumn` | column |
| column kind | A trait, such as `Boolean`, constraining builders to compatible value types | none |
| command palette | The searchable dialog for pages, actions, recent records and global search | none |
| conformance suite | The `@halogenhq/conformance` tests of a renderer's built-in components and custom-element support | none |
| contract | The JSON Schema files that describe the schema and everything else a renderer receives | none |
| custom element | A standard web component hosted through the same property and event contract by every renderer | none |
| custom page | A page rendered by an application component receiving typed Rust props | custom page with a view |
| dashboard | A widget page at the panel root or a separate slug | dashboard |
| database notification | A stored notification displayed through the panel bell | database notification |
| discussion | A record or page's message threads, including replies and mentions | none |
| doctor | The `halogen:doctor` command for inspecting database structure and deployment configuration | none |
| editable column | A cell control that saves through the matching resource form field and its rules | editable column |
| entry | A read-only value component used in an infolist or form | entry |
| expression | An `Expression` over a form's values that the browser and the server both evaluate, which a setter ending in `_when` takes, such as `visible_when` | closure given to `visible()` |
| field | An input bound to a typed model column or input-struct member | field |
| filter | A table control that restricts the matching records | filter |
| form action | A server operation on unsaved form state, triggered by a field or layout component | action on a schema component |
| global search | An authorized search across panel resources, displayed in the command palette | global search |
| infolist | The read-only entries and layout declared for a resource View page | infolist |
| layout component | A component such as `Section`, `Grid` or `Tabs` that arranges fields or entries | schema component (layout) |
| live field | A resource form field whose changes invoke an `after_state_updated` server hook | `live()` field |
| MCP server | The Model Context Protocol endpoint exposing authorized resource operations to AI clients | none |
| model | An application data type declared with Laravel for Rust's `#[model]` | Eloquent model |
| nested resource | A resource routed and scoped beneath a parent record | nested resource |
| operation | What a form does with its record, `Operation::Create`, `Edit` or `View`, which a setter ending in `_on` takes | operation |
| page component | An Inertia component name identifying the page a renderer draws | Livewire page component |
| panel | An application area with its own path, access rule, renderer, resources and pages | panel |
| panel ID | A `PanelId` type distinguishing panels, such as `Admin` or `Wholesale` | panel ID string |
| panel user | A user of the panel, regardless of their role | user |
| personal access token | A user-issued credential restricted by scopes, resources and lifetime | none |
| plugin | A `Plugin` implementation registering panel features and their configuration or assets | plugin |
| policy | An authorization type whose ability methods decide access to operations and records | policy |
| projection | The selection of record attributes sent for the components a page displays | none |
| query scope | The resource's `query` restriction applied to record reads and writes | `getEloquentQuery()` |
| record | One stored row or resource item, such as order 10263 | record |
| record page | An additional page for one record, listed in its sub-navigation | custom record page |
| record store | A `RecordStore` implementation supplying resource records outside the model-table write path | none |
| relation manager | A table and operations for records related to the current record | relation manager |
| relation page | A relation manager displayed alone in the record's sub-navigation | `ManageRelatedRecords` page |
| render hook | A named layout position where an application component can render | render hook |
| renderer | A frontend implementation that draws the schema, selected with `.renderer::<R>()` | none; Livewire draws the panel |
| resource | The declaration of list, form and record pages over a model or record store | resource |
| resource action | An operation on the resource without an individual record | header action |
| saved view | A named combination of list-query state and column layout | none; a plugin |
| schema | The versioned JSON contract produced by builders and consumed by renderers | none; Livewire state |
| schema page | A page whose fields, entries, tables or widgets are composed through Rust builders | custom page with a schema |
| scope | An AI credential's operation category: `read`, `write`, `delete` or `actions` | none |
| simple resource | A resource using create and edit modals on its list | simple resource |
| smoke test | An `assert_resource_smoke` check of resource pages and writes for allowed and denied users | none |
| soft delete | A reversible deletion that moves a record to the trash | soft delete |
| stale save | A submission based on a record version changed by another write | none |
| state | What a field holds in the browser and submits as JSON: its value, encoded | state |
| sub-navigation | Navigation among the pages of a record or cluster | sub-navigation |
| table source | A `TableSource` implementation providing rows and query behavior independently of a resource | custom table records |
| tenant | The store, team or account within which a user accesses the panel | tenant |
| tenant ownership | The direct key or parent relationship assigning records to a tenant | tenant ownership relationship |
| theme | An application stylesheet compiled with Tailwind from the renderer's stylesheet | theme |
| toast | A transient notification displayed at the window edge | notification |
| undo | An action that reverses a completed operation through its toast | none |
| value | The typed Rust value of a column or an input member, which a field's state decodes to | state |
| widget | A stats, chart, table or custom block displayed on a dashboard or resource page | widget |
| write event | A panel event reporting a record create, update, delete or successful action run | none; model events |

A builder's setter is named by what it takes: a fixed value, an `operation` (`_on`), an `expression` (`_when`), a `callback` (`_with`), a policy `ability` (`_for`) or a container size (`_from`), and `without_` turns off what is on by default. [Core concepts](../rust/concepts/index.md) explains how these parts fit together. [Filament to Halogen](../rust/reference/filament-map.md) maps API names, and [Halogen for Filament developers](../rust/getting-started/coming-from-filament.md) introduces the design differences.
