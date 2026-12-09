---
title: Glossary
description: Every term the Halogen docs use, in one line each, with the name Filament gives the same concept.
type: reference
related:
  - reference/filament-map
  - core-concepts/index
  - getting-started/coming-from-filament
---

Each term is defined once here and used the same way on every page. The Filament column names the closest concept in Filament 6, or "none" when Filament has no counterpart.

| Term | Means | Filament |
|---|---|---|
| ability | A method of a policy, such as `OrderPolicy::ship`, which answers whether a user may do one thing | policy method |
| action | A type that implements `Action<R>`, which runs an operation on a record from a button, with its input, its authorization and its result | `Action` |
| action group | A menu of actions behind one button, `ActionGroup` | `ActionGroup` |
| activity log | Who did what to which record and when, kept in your table and shown on View pages and its own page | none; a plugin |
| asset module | A built JavaScript module that registers your components with the renderer, loaded with `AssetModule` | registered `Js` asset |
| assistant | The in-panel AI chat that runs on your provider, as the signed-in user | none |
| boot check | What a panel verifies as the app starts, which refuses to serve a panel that would misbehave | none |
| bulk action | An action on a table's selected records; `BulkAction` handles each record and `BulkCollectionAction` handles the collection | `BulkAction` |
| catalog | A set of messages by key, Halogen's own (`en.json`) or yours (an enum that derives `Catalog`) | translation files |
| cluster | Resources and pages that share one navigation item, a URL prefix and a sub-navigation | cluster |
| column | A table's display of one model column, such as `TextColumn::new(Order::number)` | column |
| column kind | The trait that decides which builders compile on a column's type, such as `Boolean` | none |
| command palette | The dialog `⌘K` opens: pages, actions, recent records and the global search | none |
| conformance suite | `@halogenhq/conformance`, which a renderer passes to draw every built-in and host every custom element | none |
| custom element | A standard web component that every renderer hosts, for a component written once for every frontend | none |
| custom page | A page drawn by your own component, with typed props and handlers | custom page with a view |
| dashboard | A page of widgets, the panel's home or one at a slug of its own | dashboard |
| database notification | A notification kept in a table, shown in the panel's bell | database notification |
| discussion | Threads of messages on a record or a page, with mentions | none |
| doctor | `halogen:doctor`, which checks the panel against its database and configuration | none |
| editable column | A column whose cell writes the record through the form field of its name, such as `ToggleColumn` | editable column |
| entry | A component that shows a record's value and writes nothing, on a View page or in a form | entry |
| field | A form input bound to a typed column of a model or input struct, such as `TextInput::new(Product::sku)` | field |
| filter | A table's control that narrows its records, such as `SelectFilter` | filter |
| form action | An action of a form's field or layout, which changes the unsaved form on the server | action on a schema component |
| global search | The search across resources, whose results show in the command palette | global search |
| infolist | The entries of a View page, laid out by `fn infolist` | infolist |
| layout component | `Section`, `Grid`, `Tabs`, `Wizard` and the others that arrange fields or entries | schema component (layout) |
| live field | A field whose `after_state_updated` hook runs on the server as the user changes it | `live()` field |
| MCP server | The panel's Model Context Protocol endpoint, through which AI clients read and act on records under each user's policies | none |
| model | Your Laravel for Rust `#[model]` struct, such as `Order` | Eloquent model |
| nested resource | A resource whose pages live under a parent record, as order items under an order | nested resource |
| page component | The name of an Inertia page that a renderer draws, such as `Halogen/Resources/Index` | Livewire page component |
| panel | An admin area of your app at its own path, with its resources, pages, users and renderer: `Panel<User>` | panel |
| panel ID | A type that names one of several panels, as `Admin` or `Wholesale` | panel ID string |
| panel user | Whoever uses the panel, your `User` model, whatever their role | user |
| personal access token | A token a user creates for an AI client or a script, limited by scopes and resources | none |
| plugin | A type that implements `Plugin` and adds resources, pages, routes and components to a panel | plugin |
| policy | Laravel for Rust's authorization type, whose abilities a resource asks before every read and write | policy |
| projection | The columns a page sends the browser: those its fields, columns and entries show, and no others | none |
| query scope | A resource's `fn query`, which bounds every read and write to the records a user may reach | `getEloquentQuery()` |
| record | One row of a model, such as order 10263 | record |
| record page | A page of one record, beside its View and edit pages, in its sub-navigation | custom record page |
| record store | A `RecordStore`, which serves a resource's records from somewhere other than a model's table | none |
| relation manager | A table of a record's related records under its edit and View pages | relation manager |
| relation page | A relation manager shown as a page of the record's sub-navigation | `ManageRelatedRecords` page |
| render hook | A place in the panel's layout where your component renders, such as the end of the sidebar | render hook |
| renderer | The frontend that draws the schema, chosen as a type: `halogen_react::React` | none; Livewire draws the panel |
| resource | A panel's pages for records from a model or record store, declared by `#[halogen::resource]` on an `impl` block | resource |
| resource action | An action that runs on no record, in a list's header or toolbar | header action |
| saved view | A list's query and column layout that a user keeps under a name | none; a plugin |
| schema | The versioned JSON the panel sends its renderer | none; Livewire state |
| schema page | A page composed in Rust from fields, tables and widgets | custom page with a schema |
| scope | What an AI credential may do: `read`, `write`, `delete` or `actions` | none |
| simple resource | A resource whose list creates and edits its records in modals | simple resource |
| smoke test | `assert_resource_smoke`, which walks a resource through every page and write as allowed and denied users | none |
| soft delete | A delete that moves a record to the trash, from which it can be restored | soft delete |
| stale save | A save of a record that someone changed after the form opened, which the version check catches | none |
| sub-navigation | The list of a record's or a cluster's pages beside their content | sub-navigation |
| table source | A `TableSource`, which fills a table with rows from anywhere | custom table records |
| tenant | The team, store or account a user works in, among several, as `.tenant::<T>()` sets | tenant |
| tenant ownership | Which tenant a resource's records belong to, through a column or a parent | tenant ownership relationship |
| theme | A stylesheet your app compiles from the renderer's with Tailwind, which replaces the panel's own | theme |
| toast | A short message that a write or an action shows at the edge of the window | notification |
| undo | Taking back an action's run from its toast | none |
| widget | A stats, chart or table block on a dashboard or a resource's page | widget |
| write event | `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` or `BulkActionRan`, dispatched for every panel write | none; model events |

## See also

- Reference: [Filament to Halogen](filament-map.md)
- Concept: [Core concepts](../core-concepts/index.md)
- Getting started: [Halogen for Filament developers](../getting-started/coming-from-filament.md)
