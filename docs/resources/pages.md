---
title: Resource pages
description: Configure list actions, redirects, section saves and read-only views, or keep short forms in list modals.
type: how-to
related:
  - resources/definition
  - resources/labels-and-urls
  - resources/relation-managers
  - resources/record-pages
  - resources/lifecycle-hooks
filament: Resource
---

Use a resource's list for work across records and its Create, Edit and View pages for one record at a time.

## List page

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with a Cancel unpaid orders button in its header, a search field and three order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/actions/orders.go#resources/pages/1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Header | `index_header_actions` | `IndexHeaderActions` | Place actions that run without a record. Include :rust[`add_import`]:go[`NewImportAction`] and :rust[`add_export`]:go[`NewExportAction`] to keep [file transfers](exports.md) here. |
| Widgets | `header_widgets`, `footer_widgets` | `HeaderWidgets`, `FooterWidgets` | Place [summaries](../widgets/dashboards.md#resource-widgets) above or below the table. |
| Tabs | `tabs` | `Tabs` | Offer named subsets of the list. |
| Empty list | `empty_state_heading`, `empty_state_description`, `empty_state_icon`, `empty_state_action` | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon`, `EmptyStateAction` | Explain why there are no rows and offer an action. |
| Page width | `max_content_width` | `MaxContentWidth` | Override the panel width. |
| Heading | `page_heading` | `PageHeadingFunc` | Set the [title and breadcrumb](labels-and-urls.md). |
| Panel defaults | `resources_with` | `ResourcesFunc` | Choose additions for each registration. |

An action that queries orders must keep the [resource scope](../users-and-access/authorization.md). The action checks its own authorization. Use :rust[`add_resource_action`]:go[`NewResourceAction`] for a header action without a record.

### Show a summary and split the list

Limit the widget to the list. Give each tab a filter and leave **All** unfiltered.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/widgets/orders.go#resources/pages/2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/3]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/tabs/orders.go#resources/pages/3]{meta='title="admin/orders.go"'}

Set the empty state on the table and the width on the resource.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/4]

::include[../../go/examples/shop/docs/resources/pages/emptystate/orders.go#resources/pages/4]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/width/orders.go#resources/pages/5]{meta='title="admin/orders.go"'}

### Extend several lists

Use the slug to choose which lists receive additions. Choose unique names across the resource and its lenses.

| Option | Rust | Go | Does |
|---|---|---|---|
| Actions | `add_header_action`, `add_record_action`, `add_record_header_action`, `add_bulk_action` | `AddHeaderAction`, `AddRecordAction`, `AddRecordHeaderAction`, `AddBulkAction` | Add a list, row, record header or selection action. |
| Feedback | `success_notification_title`, `failure_notification_title` | `SuccessNotificationTitle`, `FailureNotificationTitle` | Name the outcome. |
| Atomic operation | `atomic` | `Atomic` | Roll back a bulk write if one record fails. |
| Column | `add_column`, `PanelColumn::new` | `AddColumn`, `NewPanelColumn` | Load values by route key. |
| Column visibility | `toggleable`, `toggled_hidden_by_default` | `Toggleable`, `ToggleableHiddenByDefault` | Allow users to hide a column or start with it hidden. |
| Filter | `add_filter`, `PanelFilter::new` | `AddFilter`, `NewPanelFilter` | Restrict the query to matching keys. |
| Presentation | `label`, `placeholder`, `multiple`, `always_visible` | `Label`, `Placeholder`, `Multiple`, `AlwaysVisible` | Name the filter, prompt for choices, allow several or keep it visible. |
| Choices | `options`, `search_results_with`, `option_labels_with` | `Options`, `SearchResultsFunc`, `OptionLabelsFunc` | Supply fixed options or pair a search with a lookup for selected labels. |
| List action | `PanelResourceAction` | `NewPanelResourceAction` | Check list access before the action's own authorization. |
| Row action | `PanelRecordAction` | `NewPanelRecordAction` | Check update access by default. |
| Selection action | `PanelBulkAction` | `NewPanelBulkAction` | Check each selected record. |
| Permission | `ABILITY` | `Ability` | Choose the policy check. |

A panel filter returns a query selecting primary keys. Return one column. In Shop, filtering by tag selects product IDs from the join table.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/panel/panel.go#resources/pages/6]{meta='title="admin/panel.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/tagged-filter]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/filter/panel.go#resources/pages/tagged-filter]{meta='title="admin/panel.go"'}

## Create page

| Option | Rust | Go | Does |
|---|---|---|---|
| Destination | `create_page_redirect`, `resource_create_page_redirect` | `CreatePageRedirectFunc`, `ResourceCreatePageRedirect` | Override the panel destination for one resource or set it across the panel. |
| Repeat entry | `without_create_another` | `WithoutCreateAnother` | Remove **Create & create another** through the table. |
| Header | `create_header_actions` | `CreateHeaderActions` | Add actions to the empty header. |
| Confirmation | `created_notification` | `CreatedNotificationFunc` | Customize the toast or return :rust[`None`]:go[`nil`] to suppress it. |
| Form width | `max_width` | `MaxWidth` | Narrow the form on Create and Edit. |
| Buttons | `without_sticky_form_actions` | `WithoutStickyFormActions` | Leave the buttons at the end of the form. |

Create normally opens Edit. If the chosen record page is unavailable, Halogen tries Edit, View and finally the list. Repeat entry clears the form after success and stays on Create.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/create-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/pages/create-page-1]{meta='title="admin/customers.go"'}

## Edit page

| Option | Rust | Go | Does |
|---|---|---|---|
| Destination | `edit_page_redirect`, `resource_edit_page_redirect` | `EditPageRedirectFunc`, `ResourceEditPageRedirect` | Leave Edit after a full save. The resource takes precedence over the panel. |
| Confirmation | `saved_notification` | `SavedNotificationFunc` | Customize the toast or suppress it. |
| Header | `edit_header_actions` | `EditHeaderActions` | Replace View and Delete. |
| Lock | `form_locked` | `FormLockedFunc` | Return a reason to prevent changes through the form. |
| Section save | `footer_actions`, `SaveSectionAction` | `FooterActions`, `NewSaveSectionAction` | Save one section without leaving Edit. |

### Return to the list

Edit stays on the record by default. Choose a destination on the resource or set both panel defaults.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/pages/edit-page-1]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/panel.go#resources/pages/edit-page-2]{meta='title="admin/panel.go"'}

### Confirm a save and size the form

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/pages/edit-page-4]{meta='title="admin/customers.go"'}

### Control changes to an order

An action checks its own ability even when the form is locked. Halogen checks the lock again inside the update transaction.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-5]{meta='title="src/admin/resources/orders.rs" preview="The Edit page of order 10265 with a Cancel order button and a menu of more actions in its header, above the order’s Number field."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-6]{meta='title="admin/orders.go"'}

### Save pricing separately

A section save submits its fields and the record version. Other edits stay in the form. Validation, hooks and [conflict checks](lifecycle-hooks.md#stale-saves) still apply.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-7]{meta='title="src/admin/resources/products.rs" preview="The Edit page of Pulse Sport Earbuds with a Details section of its name and description, and a Pricing and inventory section with its own Save button."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-7]{meta='title="admin/products.go"'}

## View page

View shows the form read-only unless you supply an [infolist](../rust/infolists/index.md).

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with an Edit button, showing its customer, Shipped status, total, dates, destination, two items and delivery notes."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/orders.go#resources/pages/view-page-1]{meta='title="admin/orders.go"'}

### Separate reading from editing

Give the policy a :rust[`view`]:go[`View`] ability if readers may open orders they can't update. Otherwise View falls back to :rust[`update`]:go[`Update`].

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-2]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/policies/orders.go#resources/pages/view-page-2]{meta='title="policies/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-3]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263, showing its number, with an Edit button in its header."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/reading/orders.go#resources/pages/view-page-3]{meta='title="admin/orders.go"'}

Use :rust[`view_header_actions`]:go[`ViewHeaderActions`] to keep **Edit** beside a packing slip. For a quick look from the list, configure the row's View action with :rust[`in_modal`]:go[`InModal`]. :rust[Apply it through `add_with`.]:go[Start with `NewViewAction`.]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-4]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with Packing slip and Edit buttons in its header."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/header/orders.go#resources/pages/view-page-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-5]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/categories.go#resources/pages/view-page-5]{meta='title="admin/categories.go"'}

## Simple resources

Set :rust[`simple`]:go[`Simple`] for short forms. Create and Edit open in list modals and have no separate page headers. View keeps its page. [Typed links](labels-and-urls.md#linking) open the appropriate modal.

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-1]{meta='title="src/admin/resources/categories.rs" preview="A Categories list showing Headphones and its headphones slug."'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/admin/categories.go#resources/pages/simple-resources-1]{meta='title="admin/categories.go"'}

A successful save refreshes the list. Validation errors keep the modal open. To replace the modal save, use [:rust[`EditAction::save_with`]:go[`SaveFunc`]](lifecycle-hooks.md#replacing-writes). Use :rust[`slide_over`]:go[`SlideOver`] and :rust[`modal_width`]:go[`ModalWidth`] on Edit for a side panel. Use the table's repeat entry setting to limit creation to one record.

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/slide/categories.go#resources/pages/simple-resources-2]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/single/categories.go#resources/pages/simple-resources-3]{meta='title="admin/categories.go"'}
