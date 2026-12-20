---
title: "Glossary"
description: The meaning of each Halogen term for panels, resources, the wire, renderers and extensions, with its closest Filament 6 counterpart.
type: reference
related:
  - concepts
  - shared/schema
  - reference/filament-map
---

Halogen uses one word for each concept, in every language, on the wire and in the browser. Each language spells the API in its own idiom, so the table gives the concept, not a declaration. The last column names the closest Filament 6 concept, which may work differently.

| Term | Meaning | Filament counterpart |
|---|---|---|
| Ability | A policy method that decides one operation | Policy method |
| Action | A typed operation with authorization, input, a handler and a result | Action |
| Action group | Several action triggers behind one menu | ActionGroup |
| Activity log | Each write's actor, record, origin and changes, which the panel keeps | A third-party plugin |
| Asset module | A JavaScript module that registers the application's components, pages, elements and icons | A registered JavaScript asset |
| Assistant | The panel's conversational client, which runs tools as the signed-in user | None |
| Attribute | A model column's stored value in a page's props, under the column's name | Record attribute |
| Boot check | A check of the declarations before the panel serves its first request | None |
| Bulk action | An operation on selected records, authorized for each record | BulkAction |
| Callback | Server code that runs for a declaration or a moment | Closure |
| Catalog | Messages by key, in a panel's locale | Translation files |
| Cluster | Resources and pages that share a path prefix, a navigation item and a sub-navigation | Cluster |
| Column | A value that a table shows for each record | Column |
| Command palette | Search over the navigation, actions, recent records and the global search | None |
| Component | A node of a form or an infolist: a field, an entry, a layout or content | Schema component |
| Conformance suite | Shared data and checks that every backend or renderer passes | None |
| Content component | Fixed content among a form's components, such as a callout or text | Prime component or Callout |
| Contract | The JSON Schema documents that describe everything on the wire | None |
| Credential | A personal access token or an OAuth access token, with which a client acts as a panel user | None |
| Credential scope | What a credential may do, `read`, `write`, `delete` or `actions`, over every resource or one | None |
| CSS hook | A `data-halogen-*` attribute that names a part of the panel or its state for a stylesheet | CSS hook class |
| Custom component | The application's drawing of a field, column, entry, filter, layout, widget or render hook | Custom component with a Blade view |
| Custom element | A standard web component that the panel hosts through properties and events | None |
| Custom page | A page whose content an application component draws | Custom page with a Blade view |
| Dashboard | A page of widgets, with optional filters | Dashboard |
| Database notification | A stored message that the notification bell lists | Database notification |
| Design token | A CSS custom property that the theme contract names, such as `--radius` | None |
| Discussion | Threads of messages on a record or a page, with replies and mentions | None |
| Editable column | A table control that saves through the resource's checks | Editable column |
| Entry | A read-only presentation of a record's value in an infolist or a form | Entry |
| Expression | A condition over form state that both the browser and the server evaluate | A closure that reads `$get` |
| Field | A component that edits a model column or a member of an input | Field |
| Filter | A table control that narrows the matching records | Filter |
| Form action | An operation on a form's unsaved state, such as a field's suffix action | An action in a schema |
| Form data | The typed form values that a resource hook reads or changes | The form's data array |
| Global search | Authorized search across the panel's resources | Global search |
| Hook | A callback named for its moment, such as before a create | Lifecycle hook |
| HTTP API | The panel's JSON endpoints for scripts, under the user's policies and the credential's scopes | None |
| Icon alias | A place where the panel shows an icon of its own | Icon alias |
| Icon set | A package of custom icons' drawings, with an icon for each icon alias | A Blade Icons set with a provider that registers icon aliases |
| Infolist | The entries and layouts of a record's View page | Infolist |
| Input | The typed values that an action's modal, a resource's extra fields, a filter's form or an export's or import's options collect | The action's data |
| Join row | The row that links two records of a many-to-many relationship | Pivot |
| Label | Words, or a catalog key read in the request's locale, that name or explain something on a page | Label |
| Layout | A component that places others, such as a grid, a section or tabs | Layout component |
| Lens | Another list of a resource's records, with its own table and query | None |
| Live field | A field whose change or blur asks the server for the form's state | Live field |
| MCP server | The panel's endpoint of resource tools for AI clients, under the user's policies and the credential's scopes | None |
| Model | The application's data type behind stored records | Eloquent model |
| Model column | A typed reference to a model's column, which a field, a column or an entry takes | A column's name as a string |
| Navigation group | A labelled set of navigation items, identified by its label | Navigation group |
| Navigation item | A destination in the sidebar, the top bar or a sub-navigation | Navigation item |
| Nested resource | A resource routed and scoped under a parent record | Nested resource |
| Notification | A message that a toast or the notification bell shows | Notification |
| Operation | What a form does with its record: Create, Edit or View | Operation |
| Origin | Where a write came from: a panel page, an MCP client, the HTTP API or the assistant | None |
| Ownership | How a record belongs to a tenant: through a column, a parent or a join table | Tenant ownership relationship |
| Page | A panel screen served through Inertia: a resource's page, a record page, a schema page, a custom page or a dashboard | Page |
| Page component | The Inertia name of a page that a renderer draws, such as `Halogen/Resources/Index` | The page's Livewire component |
| Panel | An application area with a path, an access rule, a renderer, resources and pages | Panel |
| Panel user | Someone who signs in to a panel, whatever their role | User |
| Password field | A field whose value no page sends to the browser, which a blank input leaves as it was | Password input |
| Plugin | A package that adds resources, pages, assets or settings to the panels that install it | Plugin |
| Policy | The type whose abilities govern access to records | Policy |
| Projection | The record attributes that a page sends for its fields, columns and entries, and no others | None |
| Query | A database query that a callback can narrow | Eloquent query |
| Record | One stored model instance or record store item | Record |
| Record page | A page of its own for one record, beside its View and Edit pages | Custom page with `InteractsWithRecord` |
| Record store | A resource's data source other than a model's table | None |
| Related value | A field's value that rows outside the record hold, which the save writes in its transaction | A field with a relationship |
| Relation manager | A table and its operations over an owner record's related records | Relation manager |
| Relation page | A relation manager shown as a page of the record's sub-navigation | ManageRelatedRecords |
| Render hook | A named place where the layout draws an application component | Render hook |
| Renderer | The frontend that draws a panel's schema and hosts its extensions | None: Livewire and Blade render on the server |
| Replaced write | A write that the resource or an action supplies inside the resource's usual write path | `handleRecordCreation()` and its siblings |
| Resource | The list, form and record pages over a model or a record store | Resource |
| Resource action | An operation on the resource as a whole, on no record | Header action |
| Resource slug | A resource's path in the panel, such as `orders` | Resource slug |
| Row | What a table draws for a record, or a value of a table source | Row |
| Rule | A Laravel validation rule | Validation rule |
| Saved view | A named list query and column layout that a user keeps | A third-party plugin |
| Schema | The versioned JSON that the builders write and a renderer draws | A schema, which Livewire renders on the server |
| Schema page | A page that server builders compose | A page with a schema |
| Scope | The restriction that each of a resource's reads and writes observes | `getEloquentQuery()` |
| Secret | Text that a form takes and never shows back, such as a payment gateway's key | None |
| Simple resource | A resource that creates and edits records in the list's modals | Simple resource |
| Soft delete | A reversible removal into the trash | Soft delete |
| Stale save | A write from a version that another write has overtaken | None |
| State | What a field holds in the browser and sends as JSON | State |
| Sub-navigation | The pages of a record or a cluster, as tabs or a side list | Sub-navigation |
| Tab | A preset restriction of a table's records, with its badge | Tab |
| Table source | A provider of a table's rows apart from a model's query | Custom table records |
| Tenant | The publication, team or store under which a panel user works | Tenant |
| Theme | What a renderer looks like: a stylesheet over the renderer's, with no component or script | Theme |
| Theme contract | The design tokens and CSS hooks that a packaged theme may rely on, under one version | None |
| Toast | A transient message at the window's edge, which the flash's `toasts` array carries | Notification |
| Trigger | The button, link or menu item that starts an action | Trigger |
| Undo | An authorized reversal of a finished operation | None |
| Value | The typed value of a model column or a member of an input | Dehydrated state |
| Version | The record's version that a write carries, so that a stale save is detected | None |
| Widget | A stats, chart, table or custom block on a dashboard or a resource page | Widget |
| Wire | Everything that the backend and a renderer exchange: props, queries, flash and broadcasts | None |
| Write | A create, update, delete or action run that changes a record | Save |
| Write event | The event that a successful write dispatches, with its actor, origin and changed fields | Model event |

## Declarations and conditions

A setter says by its name what it takes and where that runs:

- **A fixed value** applies as written, or turns a setting on.
- **An operation** applies the setting on Create, Edit or View.
- **An expression** runs in the browser and again on the server, over the form's state.
- **A callback** runs on the server alone, and can read the record, the user and the database.
- **An ability** asks the policy on the server.
- **A container size** applies the setting from that width of the component's container up.

Each language spells these with its own suffixes. Calling all of them callbacks hides where each runs and what it can read.

## Shared boundaries

- A renderer draws the schema, and a theme only styles it. An asset module registers the code that a renderer loads for the application's components.
- A custom element is one way to write a component, while a custom page names a page whose whole content the application draws.
- A record is an instance of its model, and a row is what a table draws for it.
- Record attributes keep their columns' names, while schema properties are camelCase.

## See also

- Explanation: [How Halogen fits together](../rust/concepts/index.md)
- Reference: [Schema identifiers](schema.md)
- Reference: [Filament name map](../rust/reference/filament-map.md)
