---
title: Glossary
description: Distinguish the terms Halogen uses for declarations, stored data, access checks, browser state and client protocols.
type: reference
related:
  - shared/schema
  - shared/pages
  - shared/records
---

A resource describes how people work with records. A table draws a row for each record it shows. A form edits the record through fields. For familiar names from Filament, see the [Filament map](../rust/reference/filament-map.md).

## Panels and pages

| Term | Meaning |
|---|---|
| Panel | An area of the application with its own path, access rule, renderer and registrations. |
| Panel user | Someone signed in to the panel. |
| Tenant | The store, team or other group a user works in. |
| Ownership | How a record belongs to a tenant through a column, parent or join table. |
| Resource | A declaration of pages and operations over a model or record store. |
| Resource slug | Path identifying a resource registration. |
| Simple resource | A resource with create and edit modals on its list. |
| Nested resource | A resource reached through a parent record. |
| Page | An Inertia destination at a URL. |
| Page component | The name Inertia sends to select the frontend page. |
| Schema page | A page assembled from declared components. |
| Custom page | An application component with its own page props. |
| Record page | A page under one record's route key. |
| Relation manager | A table for working with a record's relationship. |
| Relation page | A record page dedicated to a relation manager. |
| Cluster | Pages and resources sharing a path prefix and navigation. |
| Navigation item, navigation group | A destination and a labelled collection of destinations. |
| Sub-navigation | Links within a record or cluster. |
| Dashboard, widget | A page of widgets and an individual display of data. |
| Global search | Search across allowed destinations. |
| Command palette | Keyboard interface for finding destinations and running commands. |
| Side panel | Space beside the page shared by discussions and the assistant. |

## Records and lists

| Term | Meaning |
|---|---|
| Model, model column | The application's data type and one stored member. |
| Record, attribute | One stored instance and a projected column value. |
| Record store | A resource's alternative to a model table. |
| Projection | Attributes selected for a particular reader and page. |
| Query | A database request a callback can narrow. |
| Scope | A resource restriction applied to reads and writes. |
| Table source | Provider of rows outside a model query. |
| Row, column | One displayed item and a way to present its data. |
| Editable column | A column that accepts changes within a row. |
| Lens | Another list for a resource with its own query and table. |
| Filter, tab | A query control and a named list choice. |
| Saved view | A stored list query and optional layout. |
| Join row | The link between records in a many-to-many relationship. |
| Related value | Data stored outside a record and saved in its transaction. |

## Declarations and conditions

| Term | Meaning |
|---|---|
| Field, state | An input control and the data it holds in the browser. |
| Value | Typed contents of a column or input member. |
| Input | Typed data collected by a modal, filter, extra fields or transfer options. |
| Form data | Typed values that resource hooks read or change. |
| Password field | A field whose stored value stays off the page. Blank input preserves it. |
| Secret | Text with redacted debug output. Storage still needs protection. |
| Live field | A field that asks the server to recompute form state. |
| Infolist, entry | Read-only presentation and one displayed value. |
| Layout, content component | Arrangement of children and fixed content among them. |
| Fixed value | A setting that applies as declared. |
| Operation | Create, Edit or View. |
| Container size | Width at which a responsive setting begins to apply. |
| Expression | Calculation over form state evaluated by both browser and server. |
| Rule | A Laravel validation requirement. |
| Callback, hook | Server function and a callback named for when it runs. |
| Ability, policy | An access check and the type grouping checks for a record. |
| Boot check | Verification of declarations at startup. |

## Actions and writes

| Term | Meaning |
|---|---|
| Action, trigger | An operation a user invokes and the control that invokes it. |
| Action group | Actions collected under one trigger. |
| Resource action | Runs without selecting a record. |
| Bulk action | Runs on a selection. |
| Form action | Works with unsaved input. |
| Write, replaced write | A record change and an implementation supplied within the usual write path. |
| Version, stale save | A concurrency token and a write refused because that token is outdated. |
| Soft delete | Removal that retains a restorable record. |
| Undo | A follow-up action reversing a change. |
| Origin, write event | Where a change started and the event reporting its actor, origin and fields. |
| Activity log | Stored history of operations. |
| Discussion | Messages attached to a record or page. |
| Notification, toast | A message and its temporary on-screen presentation. |
| Database notification | A stored message in the user's inbox. |

## Shared boundaries

| Term | Meaning |
|---|---|
| Wire, contract | Exchanged JSON and the rules defining it. |
| Schema | Versioned description produced by builders. |
| Renderer | Frontend that draws the schema. |
| Plugin | Package contributing panel behavior or presentation. |
| Component, custom component | A named part and an application-defined part. |
| Asset module | Browser code registering extensions. |
| Custom element | A browser element following Halogen's property and event contract. |
| Render hook | A named place to insert content. |
| Catalog, label | Translated messages and words or a key naming something. |
| Icon alias, icon set | A replaceable icon location and a package of drawings or assignments. |
| Theme, theme contract | A stylesheet and its supported styling interface. |
| Design token, CSS hook | A style variable and a selectable panel part. |
| Assistant | Conversational interface inside the panel. |
| MCP server, HTTP API | Tools for clients and endpoints for scripts. |
| Credential, credential scope | Personal or OAuth access token and the operations it permits, such as `read`, `write`, `delete` or `actions`. |
| Conformance suite | Shared cases checking implementations against the contract. |
