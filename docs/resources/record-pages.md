---
title: Record Pages
description: Give a record its own pages for one task or for a table of related records, and link them in its sub-navigation.
type: how-to
related:
  - resources/managing-relationships
  - resources/nested-resources
  - resources/editing-records
  - panels/custom-pages
filament: getRecordSubNavigation
---

## Introduction

A record has a View page and an Edit page. You may add more pages under the same record, each with its own URL and permission. For example, a **Stock** page may let the whole team count a product's stock, although only an admin edits the product.

The links to a record's pages are its sub-navigation. This page shows how to add three kinds of link:

- a form for one task
- a table of related records
- the list of a [nested resource](nested-resources.md)

## Adding a page with a form [#add-a-record-page]

A record page has a form of its own. Describe the form's data with a struct, since it often differs from the model. Then name the resource and the title :rust[in `#[halogen::page]` and implement `RecordPage`:]:go[using `NewRecordPage`:]

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/1]{meta='title="src/admin/pages/stock.rs" preview="The form of the Stock page, with a field for the number of units."'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/1]{meta='title="admin/stock.go"'}

The page has three parts:

- :rust[`components`]:go[`Form`] builds the form with the usual [fields](../forms/fields.md).
- :rust[`mount`]:go[`MountFunc`] reads the current values from the record when the page opens.
- :rust[`submit`]:go[`SubmitFunc`] receives the validated data and writes it. It returns the message to show.

:::rust
If you leave out `submit`, the form is read-only.
:::

:::go
If you return no message, your team sees "Saved." If you leave out `SubmitFunc`, the form is read-only.
:::

Like the Edit page, a record page refuses to save over [someone else's change](editing-records.md#stale-saves).

The resource's save hooks don't run here, because the page writes the record itself. The change still dispatches [`RecordUpdated`](../reference/events.md). It also appears in the [activity log](activity-log.md), unless the resource turns the log off.

### Adding the page to the sub-navigation

A page opens only after you add it to the resource. Use :rust[`record_sub_navigation`]:go[`RecordSubNavigation`] to list the record's pages in the order you want:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/register]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/register]{meta='title="admin/products.go"'}

Use :rust[`view`]:go[`View`] and :rust[`edit`]:go[`Edit`] to include the two standard pages. :rust[`page`]:go[`Page`] adds a page of your own, and :rust[`resource`]:go[`Resource`] adds the list of a [nested resource](nested-resources.md#linking-from-the-parents-pages). A user only sees the links they may open.

### Deciding who can open and save a page

By default, a user who can view the record can open the page. A user who can update the record can save it. The Stock page asks for its own `restock` ability in both cases, so your team can count stock without permission to update the product:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/policy]{meta='title="src/policies/stock_policy.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/policy]{meta='title="policies/stock.go"'}

The page checks this ability through :rust[`policy`]:go[`VisibleFor`] when it opens, and through :rust[`authorize_submit`]:go[`SubmitFor`] when it saves. Opening it always asks for permission to view the product too.

:::rust
The `policy` argument writes the page's `authorize` function for you. If a policy isn't enough, leave it out and implement `authorize` yourself.
:::

If a user may open the page but not save it, they see the form read-only.

### Changing the name, URL and width

:rust[By default, the URL comes from the name of the page's type, so `StockPage` is at `stock`. The title is the text of the link.]:go[By default, the title gives the page its URL and the text of its link.] You may change each part, along with the icon and the width of the content:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/names]{meta='title="src/admin/pages/search.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/names]{meta='title="admin/search.go"'}

This page opens at `/admin/products/{slug}/seo`. The slug can't be one that the record already uses, such as `edit`.

To change the text of the save button, :rust[return it from `submit_label`, which receives the user, the record and the form's data]:go[call `SubmitLabel("Save the count")`].

### Writing the heading

By default, the heading is the page's title. You may write one from the record and the form's data using :rust[`heading`]:go[`HeadingFunc`]:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/heading]{meta='title="src/admin/pages/search.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/heading]{meta='title="admin/search.go"'}

### Linking to the page

:rust[Pass the record to the page's `url`]:go[Pass the record to the page's `URL`] to link to it from an action or a notification:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/url]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/url]{meta='title="admin/links.go"'}

## Using selects, unique rules and uploads

A page's form may use relationship selects and file uploads. This **Shelf** page moves a product to another category and stores its manual:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/2]{meta='title="src/admin/pages/shelf.rs" preview="The form of the Shelf page, with the SKU of a product, its category and an upload for the manual."'}

::include[../../go/examples/shop/docs/resources/record-pages/shelf/shelf.go#resources/record-pages/2]{meta='title="admin/shelf.go"'}

The form's data isn't a table, so a unique rule must name the column to check. Use :rust[`unique_in`]:go[`UniqueIn`] for that. It ignores the product you're editing.

An uploaded file belongs to this page and this field. Another form can't save it, so your team has to upload it again there.

To fill the category select, register a resource for categories in the panel. The options then follow that resource's scope and policy.

The form can't call the server while your team types. If you use any of these, the panel doesn't start:

- :rust[`after_state_updated`]:go[`AfterStateUpdated`] on a field
- :rust[`after_validation`]:go[`AfterValidation`] on a wizard step
- a server action inside the form
- a form that creates or edits a select's option

## Showing related records on their own page [#show-a-manager-on-its-own-page]

A [relation manager](managing-relationships.md) usually sits below the record's form. If a customer has many orders, you may give the table a page of its own using :rust[`relation`]:go[`Relation`]:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/relation/customers.go#resources/record-pages/4]{meta='title="admin/customers.go"'}

The orders of customer 12 are then at `/admin/customers/12/orders`. The last part is the relation's name with dashes, so `support_tickets` becomes `support-tickets`. To open the page, a user needs permission to view the customer and to list orders. The orders' policy decides what they can change there.

If the manager has :rust[`is_visible`]:go[`VisibleFunc`], the page follows it. A customer without the manager has no link to the page, and opening its address answers `404`.

### Linking to the related records

Use the resource's :rust[`relation_url`]:go[`RelationURL`] to link to this page from an action or a notification. Pass :rust[the manager as a type and the customer's route key]:go[the customer and the manager]:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/relation-url]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/relation/customers.go#resources/record-pages/relation-url]{meta='title="admin/links.go"'}

:rust[This links to the `Admin` panel. Use `relation_url_in::<Support, OrdersRelationManager>` to choose another one.]:go[This links to the request's panel. Use `RelationURLIn` to choose another one.]

:::go
If the resource has no page for the manager, you get an error.
:::

## Moving the sub-navigation

By default, the links appear in a column before the content. You may move them for every record in the panel using :rust[`sub_navigation_position`]:go[`SubNavigationPosition`]:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/position/panel.go#resources/record-pages/5]{meta='title="admin/panel.go"'}

`Top` shows the links as tabs above the content, which suits a short row. `End` places the column after the content.

## Available methods

These methods build a record's pages and arrange their links.

| Option | Rust | Go | Does |
|---|---|---|---|
| Sub-navigation | `record_sub_navigation`, `SubNavigation` | `RecordSubNavigation`, `NewSubNavigation` | List the record's pages in order. |
| Standard pages | `view`, `edit` | `View`, `Edit` | Link to the View and Edit pages. |
| Form page | `page` | `Page` | Add a page with a form. |
| Related records | `relation`, `resource` | `Relation`, `Resource` | Add a manager's page or a nested resource. |
| Position | `sub_navigation_position` | `SubNavigationPosition` | Move the links in the whole panel. |
| Page | `#[halogen::page]`, `RecordPage` | `NewRecordPage` | Declare a page with its title. |
| Form | `components`, `mount` | `Form`, `MountFunc` | Build the form and read its values. |
| Save | `submit` | `SubmitFunc` | Write the validated data. |
| Permission to open | `policy`, `authorize` | `VisibleFor` | Check another ability than the resource's View. |
| Permission to save | `authorize_submit` | `SubmitFor` | Check another ability than the resource's Update. |
| URL | `slug`, `url` | `Slug`, `URL` | Change the path or link to the page. |
| Related records' URL | `relation_url`, `relation_url_in` | `RelationURL`, `RelationURLIn` | Link to a manager's page. |
| Link | `navigation_label`, `navigation_icon` | `NavigationLabel`, `NavigationIcon` | Change the link's text and icon. |
| Heading | `heading` | `HeadingFunc` | Write the heading from the record. |
| Width | `max_content_width` | `MaxContentWidth` | Limit the width of the content. |
| Button | `submit_label` | `SubmitLabel` | Change the text of the button. |
