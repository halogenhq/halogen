---
title: Record pages
description: Add a form or related table to a record's navigation and choose who can open it and save changes.
type: how-to
related:
  - resources/pages
  - resources/relation-managers
  - resources/labels-and-urls
  - forms/file-upload
---

A record page gives one task, such as restocking a product, its own URL under the record.

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/1]{meta='title="admin/products.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Navigation | `record_sub_navigation`, `SubNavigation` | `RecordSubNavigation`, `NewSubNavigation` | List destinations in display order. |
| Built-in pages | `view`, `edit` | `View`, `Edit` | Link to the record's View and Edit pages. |
| Task | `page` | `Page` | Register a record form. |
| Related records | `relation`, `resource` | `Relation`, `Resource` | Open a manager or [nested resource](relation-managers.md#nested-resources). |
| Access | `policy` | `VisibleFor` | Require a page ability in addition to View access. |
| Form | `components`, `mount` | `Form`, `MountFunc` | Declare the fields and populate them from the record. |
| Save | `submit`, `authorize_submit` | `SubmitFunc`, `SubmitFor` | Handle validated data and override the default update check. |
| Heading | `heading` | `HeadingFunc` | Use the record or form data in the page heading. |
| Location | `slug`, `navigation_label`, `navigation_icon` | `Slug`, `NavigationLabel`, `NavigationIcon` | Customize the path segment and navigation item. |
| Width | `max_content_width` | `MaxContentWidth` | Set the page's content width. |
| Position | `sub_navigation_position` | `SubNavigationPosition` | Place the panel's sub-navigation above or beside the content. |

## Add a record form [#add-a-record-page]

:::rust
Name the `resource` and `title` in `#[halogen::page]` and implement `RecordPage` with the page's data type.
:::

:::go
Pass the title to `NewRecordPage` with the form data and model types. Use `SubmitLabel` to change the button text.
:::

Mount the current stock level before the user edits it. Without a submit handler, or when submission is denied, the form is read-only. A separate submit ability lets staff restock without granting access to the full Edit form.

The page owns its write. The resource's :rust[`before_save`]:go[`BeforeSave`] and :rust[`after_save`]:go[`AfterSave`] hooks belong to Edit and don't run here. A change dispatches [`RecordUpdated`](../rust/reference/events.md). The resource's [:rust[`without_activity_log`]:go[`WithoutActivityLog`]](activity-log.md) applies.

## Choose related records, check unique values and upload files

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/2]{meta='title="src/admin/pages/shelf.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/shelf/shelf.go#resources/record-pages/2]{meta='title="admin/shelf.go"'}

Register the categories resource so the select can load options. The page's data has no table of its own. Use :rust[`unique_in`]:go[`UniqueIn`] to check the SKU against the product column. The [upload token](../rust/forms/file-upload.md) belongs to this page and field.

<details>
<summary>When a form fails to boot</summary>

Record forms send no intermediate state. Remove :rust[`after_state_updated`]:go[`AfterStateUpdated`], step callbacks such as :rust[`after_validation`]:go[`AfterValidation`], server form actions and select option forms.

</details>

## Give related records a page [#show-a-manager-on-its-own-page]

Use a relation destination when the orders need the width of a page. The user needs View access to the customer and permission to list orders. The manager's visibility check still applies. The related policy controls writes.

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/relation/customers.go#resources/record-pages/4]{meta='title="admin/customers.go"'}

## Position shared navigation

Choose the top for a short row of links or the start or end for a longer list. Apply the setting on the panel.

::include[../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/record-pages/position/panel.go#resources/record-pages/5]{meta='title="admin/panel.go"'}
