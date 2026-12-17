---
title: "Glossary"
description: Shared meanings of panel, resource, schema, renderer and extension terms, with their Filament counterparts.
type: reference
related:
  - concepts
  - shared/schema
  - reference/filament-map
---

Halogen uses one word for each concept across editions, the wire and the browser. The table gives the meaning and closest Filament concept; implementation mechanisms differ by edition.

| Term | Meaning | Filament counterpart |
|---|---|---|
| Ability | A policy decision for one operation | Policy method |
| Action | An authorized operation with input and a result | Action |
| Action group | Several action triggers behind one menu | ActionGroup |
| Activity log | Stored actor, record, operation and change history | Plugin |
| Asset module | JavaScript entry registering application components | Registered JavaScript asset |
| Assistant | The panel's conversational client of authorized tools | No core equivalent |
| Boot check | Declaration checks run before serving requests | No direct equivalent |
| Bulk action | An operation on selected records with per-record authorization | BulkAction |
| Callback | Server code evaluated for a declaration or lifecycle moment | Closure |
| Catalog | Flat message keys and localized strings | Translation files |
| Cluster | Resources and pages sharing navigation and a URL prefix | Cluster |
| Column | A table value and its presentation | Column |
| Command palette | Searchable navigation, actions, recent records and global search | No direct equivalent |
| Conformance suite | Shared data and checks for backend or renderer behavior | No direct equivalent |
| Contract | JSON Schema definitions of everything crossing the wire | No direct equivalent |
| Custom component | Application drawing for a field, column, entry, widget or hook | Custom view |
| Custom element | Standard web component hosted through properties and events | No direct equivalent |
| Custom page | Page whose content is drawn by an application component | Custom page with a view |
| Dashboard | Page of widgets and optional filters | Dashboard |
| Database notification | Stored message reachable through the notification bell | Database notification |
| Discussion | Record or page message threads with replies and mentions | No direct equivalent |
| Editable column | Table control saving through resource checks | Editable column |
| Entry | Read-only value in an infolist or form | Entry |
| Expression | JSON condition evaluated in browser and server | Conditional closure |
| Field | Input bound to a model column or input member | Field |
| Filter | Table control restricting matching records | Filter |
| Form action | Operation on unsaved form state | Schema action |
| Global search | Authorized search across panel resources | Global search |
| Icon set | Package of custom icon drawings with an icon for each place where a panel shows its own | Blade Icons set with a provider that registers icon aliases |
| Infolist | Read-only entries and layout for a View page | Infolist |
| Layout component | Section, Grid, Tabs or another arrangement of content | Layout schema component |
| Lens | Another list of a resource, with its own table and query | No direct equivalent |
| Live field | Field whose change or blur requests server state | Live field |
| MCP server | Scoped resource-tools endpoint for external clients | No core equivalent |
| Model | Application data type behind stored records | Eloquent model |
| Nested resource | Resource routed and scoped beneath a parent record | Nested resource |
| Operation | Create, Edit or View context for a form | Operation |
| Page component | Inertia name selecting a renderer page | Page component |
| Panel | Application area with path, access rule, resources and pages | Panel |
| Panel user | Person using a panel, regardless of role | User |
| Plugin | Package contributing configured features and assets | Plugin |
| Policy | Rules deciding access to records and operations | Policy |
| Projection | Record attributes selected for a page and viewer | No direct equivalent |
| Query scope | Resource restriction applied to reads and writes | Resource query scope |
| Record | One stored row or item managed by a resource | Record |
| Record page | Additional page for one record | Custom record page |
| Record store | Resource data source outside model-table writes | No direct equivalent |
| Relation manager | Table and operations over a record's related records | Relation manager |
| Relation page | Relation manager displayed on its own record page | ManageRelatedRecords |
| Render hook | Named layout place for application content | Render hook |
| Renderer | Frontend drawing the schema and hosting extensions | No separate equivalent |
| Resource | List, form and record workflows over a model or store | Resource |
| Resource action | Operation on no individual record | Header action |
| Saved view | Named list query and column layout | Plugin |
| Schema | Versioned component JSON emitted by declarations | No direct equivalent |
| Schema page | Page composed through server builders | Page with a schema |
| Scope | Credential operation category or narrowed resource grant | No direct equivalent |
| Simple resource | Resource creating and editing in list modals | Simple resource |
| Soft delete | Reversible removal into trash | Soft delete |
| Stale save | Write based on a version overtaken by another write | No direct equivalent |
| State | Encoded value held and submitted by a field | State |
| Sub-navigation | Pages of a record or cluster | Sub-navigation |
| Table source | Query and row provider independent of a resource | Custom table records |
| Tenant | Store, team or account enclosing panel access | Tenant |
| Theme | Application stylesheet built from the renderer's stylesheet | Theme |
| Toast | Transient notification at a window edge | Notification |
| Undo | Authorized reversal of a completed operation | No direct equivalent |
| Value | Decoded application value of a field's state | State |
| Widget | Stats, chart, table or custom dashboard block | Widget |
| Write event | Successful record write or action event | Model or application event |

## Declarations and conditions

A fixed setting carries a value. An operation setting applies to Create, Edit or View. An expression runs on both sides; a callback runs only on the server; an ability is a policy check. Their setter spellings follow each edition's grammar. Calling all of them callbacks obscures where they run and what they can read.

## Shared boundaries

A renderer is distinct from a theme. A theme styles the renderer; an asset module registers code it can load. A custom element is one kind of component implementation, while a custom page identifies the whole page content. Record attributes retain their column names even though schema properties use camelCase.

## See also

- Explanation: [How Halogen fits together](../rust/concepts/index.md)
- Reference: [Schema identifiers](schema.md)
- Reference: [Filament name map](../rust/reference/filament-map.md)
