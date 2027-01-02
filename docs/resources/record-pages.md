---
title: Record Pages
description: Give a record its own pages for one task or for a table of related records, and link them in its sub-navigation.
---

## Introduction

A record has a View page and an Edit page. You may add more pages for it, each with its own address and permission. For example, a **Stock** page may let the whole team count a product's stock, although only an admin edits the product.

The links to a record's pages are its sub-navigation. You may add three kinds of link:

- a form for one task
- a table of related records
- the list of a [nested resource](nested-resources.md)

## Adding a page with a form [#add-a-record-page]

This command writes a page of an order, with a form to save:

:::rust
```bash
laravel make:halogen-page Shipping --record Order --form
```
:::

:::go
```bash
laravel make:halogen-page Shipping --record Order
```
:::

:::php
```bash
php artisan make:halogen-page Shipping --record=Order --form
```
:::

A record page has a form of its own. Describe the data of the form with a :rust[struct]:go[struct]:php[class], since it often differs from the model. :rust[Then name the resource and the title in `#[halogen::page]` and implement `RecordPage`:]:go[Then name the resource and the title using `NewRecordPage`:]:php[Then name that class in `$data` and extend `RecordFormPage`:]

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/1]{meta='title="src/admin/pages/stock.rs" preview="The form of the Stock page, with a field for the number of units."'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/stock_page.go#resources/record-pages/1]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/StockLevel.php#resources/record-pages/1]{meta='title="app/Admin/StockLevel.php"'}

::include[../../php/examples/shop/docs/app/RecordPages/StockPage.php#resources/record-pages/1]{meta='title="app/Admin/StockPage.php"'}

The page has three parts:

- :rust[`components`]:go[`Form`]:php[`form`] builds the form from the usual [fields](../forms/fields.md).
- :rust[`mount`]:go[`MountFunc`]:php[`mount`] reads the current values from the record when the page opens.
- :rust[`submit`]:go[`SubmitFunc`]:php[`submit`] receives the validated data, writes it and returns the message to show.

:::rust
If you leave out `submit`, the form is read-only.
:::

:::go
If you return no message, your team sees "Saved". If you leave out `SubmitFunc`, the form is read-only.
:::

:::php
Name your own model and class as the types of the parameters, as above. If `submit` returns nothing, your team sees "Saved". For a read-only form, extend `RecordPage`, which has no `submit`.

The `submit` method runs in a transaction, with the record locked.
:::

Like the Edit page, a record page refuses to save over [someone else's change](editing-records.md#stale-saves).

The page writes the record itself, so the resource's save hooks don't run. The change still dispatches [`RecordUpdated`](../reference/events.md) and appears in the [activity log](activity-log.md), unless the resource turns the log off.

### Adding the page to the sub-navigation

A page only opens once you add it to the resource. List the record's pages in the order you want using the :rust[`record_sub_navigation`]:go[`RecordSubNavigation`]:php[`recordSubNavigation`] method:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/register]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/register]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/ProductResource.php#resources/record-pages/register]{meta='title="app/Admin/ProductResource.php"'}

:rust[`view`]:go[`View`]:php[`view`] and :rust[`edit`]:go[`Edit`]:php[`edit`] are the two standard pages. :rust[`page`]:go[`Page`]:php[`page`] adds a page of your own, and :rust[`resource`]:go[`Resource`]:php[`resource`] adds the list of a [nested resource](nested-resources.md#linking-from-the-parents-pages). Users only see the links they may open.

### Deciding who can open and save a page

By default, a user who can view the record can open the page, and a user who can update the record can save it. You may ask for another ability. Here the policy has a `restock` ability, so your team can count stock without permission to update the product:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/policy]{meta='title="src/policies/stock_policy.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/policy]{meta='title="policies/stock.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/ProductPolicy.php#resources/record-pages/policy]{meta='title="app/Policies/ProductPolicy.php"'}

:rust[`policy`]:go[`VisibleFor`]:php[`ability`] names the ability that opens the page, and :rust[`authorize_submit`]:go[`SubmitFor`]:php[`submitAbility`] names the one that saves it. To open the page, a user must also be able to view the product. If they may open it but not save it, the form is read-only.

:::rust
The `policy` argument writes the page's `authorize` function for you. If a policy isn't enough, leave it out and implement `authorize` yourself.
:::

### Changing the name, URL and width

:rust[By default, the URL comes from the name of the page's type, so `StockPage` is at `stock`. The title is the text of the link.]:go[By default, the title gives the page its URL and the text of its link.]:php[By default, the URL and the title come from the name of the page's class, so `StockPage` is at `stock` and called Stock. The title is also the text of the link.]

You may change each part, along with the icon and the width of the content:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/names]{meta='title="src/admin/pages/search.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/names]{meta='title="admin/search.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Search/SearchPage.php#resources/record-pages/names]{meta='title="app/Admin/SearchPage.php"'}

This page opens at `/admin/products/{slug}/seo`. The slug can't be one that the record already uses, such as `edit`.

To change the text of the save button, :rust[return it from `submit_label`, which receives the user, the record and the form's data]:go[call `SubmitLabel("Save the count")`]:php[return it from `submitLabel`].

### Writing the heading

By default, the heading is the page's title. You may build one from the record and the form's data using the :rust[`heading`]:go[`HeadingFunc`]:php[`heading`] method:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/heading]{meta='title="src/admin/pages/search.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/heading]{meta='title="admin/search.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Search/SearchPage.php#resources/record-pages/heading]{meta='title="app/Admin/SearchPage.php"'}

### Adding header actions

The header may have buttons and links for the record, a line below the heading and widgets above the form:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/header]{meta='title="src/admin/pages/search.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/header]{meta='title="admin/search.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Header/SearchPage.php#resources/record-pages/header]{meta='title="app/Admin/SearchPage.php"'}

::include[../../php/examples/shop/docs/app/RecordPages/Header/UnitsSold.php#resources/record-pages/header]{meta='title="app/Admin/Widgets/UnitsSold.php"'}

These are the [actions](../actions/index.md) of the View page. Each one asks the product's policy, as it does there. The page's own ability only decides who may open the page, so **Edit** stays out for a user who can't update the product.

The widgets receive the record, as [on the View page](../widgets/dashboards.md#showing-figures-for-one-record). To show some below the form, use :rust[`footer_widgets`]:go[`FooterWidgets`]:php[`footerWidgets`].

### Linking to the page

To link to the page from an action or a notification, pass the record to the page's :rust[`url`]:go[`URL`]:php[`url`]:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/url]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/url]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/StockLinks.php#resources/record-pages/url]{meta='title="app/Admin/StockLinks.php"'}

## Using selects, unique rules and uploads

A page's form may use relationship selects and file uploads. This **Shelf** page moves a product to another category and stores its manual:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/2]{meta='title="src/admin/pages/shelf.rs" preview="The form of the Shelf page, with the SKU of a product, its category and an upload for the manual."'}

::include[../../go/examples/shop/docs/resources/record-pages/shelf/shelf.go#resources/record-pages/2]{meta='title="admin/shelf.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Shelf/Shelf.php#resources/record-pages/2]{meta='title="app/Admin/Shelf.php"'}

::include[../../php/examples/shop/docs/app/RecordPages/Shelf/ShelfPage.php#resources/record-pages/2]{meta='title="app/Admin/ShelfPage.php"'}

- **Unique values**: the form's data isn't a table, so name the column to check using the :rust[`unique_in`]:go[`UniqueIn`]:php[`uniqueIn`] method. It ignores the product you're editing.
- **Uploads**: an uploaded file belongs to this page and this field. Another form can't save it.
- **Relationship selects**: register a resource for the related model in the panel. The options follow that resource's scope and policy.

The form can't call the server while your team types. If you use any of these, :rust[the panel doesn't start]:go[the panel doesn't start]:php[the panel's test fails]:

- :rust[`after_state_updated`]:go[`AfterStateUpdated`]:php[`afterStateUpdated`] on a field
- :rust[`after_validation`]:go[`AfterValidation`]:php[`afterValidation`] on a wizard step
- a server action inside the form
- a form that creates or edits a select's option

## Showing related records on their own page [#show-a-manager-on-its-own-page]

A [relation manager](managing-relationships.md) usually sits below the record's form. If a customer has many orders, you may give the table a page of its own using the :rust[`relation`]:go[`Relation`]:php[`relation`] method:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/relation/customers.go#resources/record-pages/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Orders/CustomerResource.php#resources/record-pages/4]{meta='title="app/Admin/CustomerResource.php"'}

The orders of customer 12 are then at `/admin/customers/12/orders`. The last part is the relation's name with dashes, so :rust[`support_tickets`]:go[`support_tickets`]:php[`supportTickets`] becomes `support-tickets`.

To open the page, a user needs permission to view the customer and to list orders. The orders' policy decides what they can change there. If the manager's :rust[`is_visible`]:go[`VisibleFunc`]:php[`isVisible`] hides it for a customer, the page has no link and its address answers `404`.

### Linking to the related records

To link to this page from an action or a notification, use the resource's :rust[`relation_url`]:go[`RelationURL`]:php[`relationUrl`] method. Pass :rust[the manager as a type and the customer's route key]:go[the customer and the manager]:php[the customer and the manager's class]:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/relation-url]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/relation/customers.go#resources/record-pages/relation-url]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Orders/OrderLinks.php#resources/record-pages/relation-url]{meta='title="app/Admin/OrderLinks.php"'}

:rust[This links to the `Admin` panel. Use `relation_url_in::<Support, OrdersRelationManager>` to choose another one.]:go[This links to the request's panel. Use `RelationURLIn` to choose another one.]:php[This links to the request's panel.]

:::go
If the resource has no page for the manager, you get an error.
:::

:::php
If the resource has no page for the manager, you get an exception.
:::

## Moving the sub-navigation

By default, the links are in a column before the content. You may move them for every record in the panel using the :rust[`sub_navigation_position`]:go[`SubNavigationPosition`]:php[`subNavigationPosition`] method:

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/position/panel.go#resources/record-pages/5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/RecordPages/Snippets.php#resources/record-pages/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

`Top` shows the links as tabs above the content, which suits a short list. `End` puts the column after the content.

## Available methods

These methods build a record's pages and arrange their links.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Sub-navigation | `record_sub_navigation`, `SubNavigation` | `RecordSubNavigation`, `NewSubNavigation` | `recordSubNavigation`, `SubNavigationPage` | List the record's pages in order. |
| Standard pages | `view`, `edit` | `View`, `Edit` | `view`, `edit` | Link to the View and Edit pages. |
| Form page | `page` | `Page` | `page` | Add a page with a form. |
| Related records | `relation`, `resource` | `Relation`, `Resource` | `relation`, `resource` | Add a manager's page or a nested resource. |
| Position | `sub_navigation_position` | `SubNavigationPosition` | `subNavigationPosition` | Move the links in the whole panel. |
| Page | `#[halogen::page]`, `RecordPage` | `NewRecordPage` | `RecordPage`, `RecordFormPage` | Declare a page with its title. |
| Form | `components`, `mount` | `Form`, `MountFunc` | `form`, `mount` | Build the form and read its values. |
| Save | `submit` | `SubmitFunc` | `submit` | Write the validated data. |
| Permission to open | `policy`, `authorize` | `VisibleFor` | `ability` | Check another ability than the resource's View. |
| Permission to save | `authorize_submit` | `SubmitFor` | `submitAbility` | Check another ability than the resource's Update. |
| URL | `slug`, `url` | `Slug`, `URL` | `#[Slug]`, `slug`, `url` | Change the path or link to the page. |
| Related records' URL | `relation_url`, `relation_url_in` | `RelationURL`, `RelationURLIn` | `relationUrl` | Link to a manager's page. |
| Link | `navigation_label`, `navigation_icon` | `NavigationLabel`, `NavigationIcon` | `title`, `#[Navigation]`, `navigationIcon` | Change the link's text and icon. |
| Heading | `heading` | `HeadingFunc` | `heading` | Write the heading from the record. |
| Header | `header_actions`, `subheading` | `HeaderActions`, `SubheadingFunc` | `headerActions`, `subheading` | Add buttons, links and a line below the heading. |
| Widgets | `header_widgets`, `footer_widgets` | `HeaderWidgets`, `FooterWidgets` | `headerWidgets`, `footerWidgets` | Show widgets above or below the form. |
| Width | `max_content_width` | `MaxContentWidth` | `maxContentWidth` | Limit the width of the content. |
| Button | `submit_label` | `SubmitLabel` | `submitLabel` | Change the text of the button. |
