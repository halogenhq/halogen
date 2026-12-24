---
title: Glossary
description: Look up a word that these docs use and find out what it means.
type: reference
related:
  - getting-started/how-it-works
  - reference/method-names
  - reference/filament-map
  - shared/schema
---

## Introduction

These docs use one word for one thing. If a word is unclear, look it up here.

Three of them appear on almost every page. A **resource** describes how your team works with one kind of record. Its **table** lists the records, and its **form** changes them.

If you know the words from Filament, use the [Filament map](filament-map.md).

## Panels and pages

These words name the places that a user visits:

| Word | Meaning |
|---|---|
| Panel | A part of your application with an address, a menu and users of its own. |
| Panel user | Someone who is signed in to the panel. |
| Tenant | The store, team or other group that a user works in. |
| Ownership | How a record belongs to a tenant: through a column, a parent or a join table. |
| Resource | The pages and rules for one kind of record, such as products. |
| Resource slug | The part of the address that names a resource, such as `products`. |
| Simple resource | A resource that creates and edits its records in a modal on the list. |
| Nested resource | A resource whose records you reach through a parent record. |
| Page | Anything with an address of its own in the panel. |
| Page component | The name of the frontend component that draws a page. |
| Schema page | A page you build from fields, entries and layouts, without any frontend code. |
| Custom page | A page that your own component draws. |
| Record page | A page about one record. |
| Relation manager | A table of related records under a record, such as the lines of an order. |
| Relation page | A page of its own for a relation manager. |
| Cluster | Pages and resources that share one menu item and the start of their address. |
| Navigation item | One link in the menu. |
| Navigation group | Several links in the menu under one heading. |
| Sub-navigation | A second menu, inside a cluster or a record. |
| Dashboard | A page of widgets. |
| Widget | A box that shows a number, a chart or a table. |
| Global search | The search that finds records of every resource you add to it. |
| Command palette | The box that opens with `mod+k`, to go to a page or run a command. |
| Side panel | The space beside the page, for discussions and the assistant. |

## Records and lists

These words name your data and the ways to list it:

| Word | Meaning |
|---|---|
| Model | A :rust[type]:go[type]:php[class] in your code that stands for a table in the database. |
| Record | One row of that table, such as one product. |
| Attribute | One value of a record, as the browser receives it. |
| Record store | Your own code that reads and saves records, in place of a model. |
| Projection | Sending the browser only the values that a page shows and the user may see. |
| Query | A request to the database. You may narrow it to fewer records. |
| Scope | A limit on the records of a resource, for reading and for saving. |
| Table source | Your own code that gives a table its rows, in place of a model. |
| Row | One record in a table. |
| Column | One value in every row of a table. |
| Editable column | A column whose value the user changes in the table itself. |
| Lens | Another list of the same resource, with its own columns and query. |
| Filter | A control that narrows the list. |
| Tab | A ready-made choice above the list, such as "Pending". |
| Saved view | A search, a sort and filters that a user has saved under a name. |
| Join row | The row that links two records in a many-to-many relationship. |
| Related value | A value kept outside the record and saved together with it. |

## Forms and conditions

These words name the parts of a form and what decides how they behave:

| Word | Meaning |
|---|---|
| Field | One input of a form. |
| State | What the fields of an open form hold in the browser. |
| Value | What a column or a field holds, in its own type. |
| Input | The values a modal, a filter or an export asks for. |
| Form data | The values of a sent form, which your own code may read or change. |
| Password field | A field that never shows what is saved. If it stays empty, the saved value stays too. |
| Secret | A value that nobody may read, such as a password or a key. :rust[It reads `[redacted]` when your code prints it. Turned into JSON, it keeps its real value, so you still have to store it safely.]:go[It reads `[redacted]` when your code prints it. Turned into JSON, it keeps its real value, so you still have to store it safely.]:php[Your hooks receive it as plain text, so store it hashed or encrypted.] |
| Live field | A field that asks the server for changes to the form as the user types. |
| Infolist | The view page of a record, which you read but can't edit. |
| Entry | One value in an infolist. |
| Layout | A part that arranges others, such as a section, a grid or tabs. |
| Content component | Fixed content between fields, such as a text or an image. |
| Fixed value | A setting that is the same for everyone. |
| Operation | What the page does: create, edit or view. |
| Container size | The width from which a setting applies. |
| Expression | A condition or a sum over the fields. The browser and the server both work it out. |
| Rule | A validation rule, as in Laravel. |
| Callback | A function of yours that Halogen calls on the server. |
| Hook | A callback that runs at a certain moment, such as before a save. |
| Ability | One question about a user, such as "may they delete this order?" |
| Policy | The :rust[type]:go[type]:php[class] that answers these questions for a resource. |
| Boot check | A check of the whole panel that runs :rust[when the application starts]:go[when the application starts]:php[in its test, in `halogen:cache` and while `APP_DEBUG` is on]. |

## Actions and saving

These words name what a user does, and what happens next:

| Word | Meaning |
|---|---|
| Action | Something a user may run, such as "Mark as shipped". |
| Trigger | The button or link that starts an action. |
| Action group | Several actions behind one button. |
| Resource action | An action that needs no record. |
| Bulk action | An action on the selected records. |
| Form action | An action that works with a form before it is saved. |
| Write | Any change to a record. |
| Replaced write | A save that your own code does in place of Halogen. |
| Version | A mark that tells whether a record has changed since you opened it. |
| Stale save | A save that is refused because someone else saved first. |
| Soft delete | A delete that you can take back. |
| Undo | The button that takes back what an action did. |
| Origin | Where a change came from: the panel, an AI app, the HTTP API or the assistant. |
| Write event | The event that tells your code who changed what, and from where. |
| Activity log | The saved history of these changes. |
| Discussion | Messages about a record or a page. |
| Notification | A message to a user. |
| Toast | A notification that appears for a moment on the page. |
| Database notification | A notification that stays in the user's inbox. |

## Looks, plugins and other programs

These words matter when you extend the panel or connect something to it:

| Word | Meaning |
|---|---|
| Schema | The description of a page that your code builds and sends to the browser. |
| Renderer | The frontend that draws this description. There is one for React, one for Vue and one for Svelte. |
| Wire | The JSON that goes between the server and the browser. |
| Contract | The rules for that JSON. |
| Conformance suite | The tests that every renderer and every language of Halogen must pass. |
| Plugin | A package that adds something to a panel. |
| Component | One part that a page is made of. |
| Custom component | A part that you draw yourself. |
| Asset module | A JavaScript file that adds your components to the panel. |
| Custom element | A component made with the browser's own standard, for any frontend framework. |
| Render hook | A place in the panel where you may add content. |
| Catalog | The texts of the panel in one language. |
| Label | The text that names something. Halogen shows its translation if you have one. |
| Icon alias | The name of a place that shows an icon, so that you can replace it. |
| Icon set | A package of icons. |
| Theme | A stylesheet that changes how the panel looks. |
| Theme contract | The list of what a theme may change. |
| Design token | One value of the design, such as a color or a spacing. |
| CSS hook | An attribute or a class on a part of the panel, for your styles. |
| Assistant | The chat with an AI model inside the panel. |
| MCP server | What lets an AI client outside the panel work with your records. |
| HTTP API | What lets your scripts work with your records. |
| Credential | A token that lets a program act for a user. |
| Credential scope | What such a token may do: `read`, `write`, `delete` or `actions`. |
