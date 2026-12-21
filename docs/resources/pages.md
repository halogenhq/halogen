---
title: Resource pages
description: Configure list actions, redirects, section saves, read-only views, record navigation and modal forms.
type: how-to
related:
  - resources/definition
  - resources/labels-and-urls
  - resources/relation-managers
  - resources/record-pages
  - resources/lifecycle-hooks
filament: Resource
---

Manage records together on the list or individually on Create, Edit and View.

## List page

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with a Cancel unpaid orders button in its header, a search field and three order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/actions/orders.go#resources/pages/1]{meta='title="admin/orders.go"'}

| Option | Does |
|---|---|
| :rust[`index_header_actions`]:go[`IndexHeaderActions`] | Keep :rust[`add_import` and `add_export`]:go[`NewImportAction` and `NewExportAction`] for [file transfers](exports.md). |
| :rust[`header_widgets`, `footer_widgets`]:go[`HeaderWidgets`, `FooterWidgets`] | Place [summaries](../widgets/dashboards.md#resource-widgets) around the table. |
| :rust[`tabs`]:go[`Tabs`] | Filter by tab. |
| :rust[`empty_state_heading`, `empty_state_description`, `empty_state_icon`, `empty_state_action`]:go[`EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon`, `EmptyStateAction`] | Explain an empty list and offer an action. |
| :rust[`max_content_width`]:go[`MaxContentWidth`] | Override panel width. |
| :rust[`page_heading`]:go[`PageHeadingFunc`] | Set the [title and breadcrumb](labels-and-urls.md). |
| :rust[`resources_with`]:go[`ResourcesFunc`] | Extend resources per registration. |

Use :rust[`add_resource_action`]:go[`NewResourceAction`] for header actions without a record. Check authorization and keep the [resource scope](../users-and-access/authorization.md#scoping).

### Show a summary and split the list

Show the widget only here. Filter every tab except **All**.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/widgets/orders.go#resources/pages/2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/3]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/tabs/orders.go#resources/pages/3]{meta='title="admin/orders.go"'}

Set the empty state on the table and width on the resource.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/4]

::include[../../go/examples/shop/docs/resources/pages/emptystate/orders.go#resources/pages/4]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/width/orders.go#resources/pages/5]{meta='title="admin/orders.go"'}

### Extend several lists

Select by slug. Keep names unique across each resource and its lenses.

| Option | Does |
|---|---|
| :rust[`add_header_action`, `add_record_action`, `add_record_header_action`, `add_bulk_action`]:go[`AddHeaderAction`, `AddRecordAction`, `AddRecordHeaderAction`, `AddBulkAction`] | Add header, row, record header or bulk actions. |
| :rust[`success_notification_title`, `failure_notification_title`]:go[`SuccessNotificationTitle`, `FailureNotificationTitle`] | Customize notifications. |
| :rust[`atomic`]:go[`Atomic`] | Roll back failed bulk writes. |
| :rust[`add_column`, `PanelColumn::new`]:go[`AddColumn`, `NewPanelColumn`] | Load cells by route key. |
| :rust[`toggleable`, `toggled_hidden_by_default`]:go[`Toggleable`, `ToggleableHiddenByDefault`] | Allow hiding or start hidden. |
| :rust[`add_filter`, `PanelFilter::new`]:go[`AddFilter`, `NewPanelFilter`] | Filter by matching keys. |
| :rust[`label`, `placeholder`, `multiple`, `always_visible`]:go[`Label`, `Placeholder`, `Multiple`, `AlwaysVisible`] | Label the filter, prompt, allow multiple choices or keep it visible. |
| :rust[`options`, `search_results_with`, `option_labels_with`]:go[`Options`, `SearchResultsFunc`, `OptionLabelsFunc`] | Offer fixed or searchable choices. |
| :rust[`PanelResourceAction`]:go[`NewPanelResourceAction`] | Check list access before action permissions. |
| :rust[`PanelRecordAction`]:go[`NewPanelRecordAction`] | Require update access by default. |
| :rust[`PanelBulkAction`]:go[`NewPanelBulkAction`] | Check each record. |
| :rust[`ABILITY`]:go[`Ability`] | Choose the policy check. |

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/panel/panel.go#resources/pages/6]{meta='title="admin/panel.go"'}

Panel filters return one primary key column. Shop selects product IDs by tag.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/tagged-filter]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/filter/panel.go#resources/pages/tagged-filter]{meta='title="admin/panel.go"'}

## Create page

| Option | Does |
|---|---|
| :rust[`create_page_redirect`, `resource_create_page_redirect`]:go[`CreatePageRedirectFunc`, `ResourceCreatePageRedirect`] | Override the panel redirect or set its default. |
| :rust[`without_create_another`]:go[`WithoutCreateAnother`] | Remove **Create & create another**. |
| :rust[`create_header_actions`]:go[`CreateHeaderActions`] | Populate the empty header. |
| :rust[`created_notification`]:go[`CreatedNotificationFunc`] | Customize the toast or suppress it with :rust[`None`]:go[`nil`]. |
| :rust[`max_width`]:go[`MaxWidth`] | Narrow Create and Edit forms. |
| :rust[`without_sticky_form_actions`]:go[`WithoutStickyFormActions`] | Keep buttons at the form's end. |

Create opens Edit by default. Unavailable destinations fall back to Edit, View, then List. Repeat entry clears the form.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/create-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/pages/create-page-1]{meta='title="admin/customers.go"'}

## Edit page

| Option | Does |
|---|---|
| :rust[`edit_page_redirect`, `resource_edit_page_redirect`]:go[`EditPageRedirectFunc`, `ResourceEditPageRedirect`] | Redirect after saving. Resource settings override panel defaults. |
| :rust[`saved_notification`]:go[`SavedNotificationFunc`] | Customize or suppress the toast. |
| :rust[`edit_header_actions`]:go[`EditHeaderActions`] | Replace View and Delete. |
| :rust[`form_locked`]:go[`FormLockedFunc`] | Return a reason to block changes. |
| :rust[`footer_actions`, `SaveSectionAction`]:go[`FooterActions`, `NewSaveSectionAction`] | Save one section on Edit. |

### Return to the list

Edit stays open by default. If a save returns you to Edit or View, press `J` to [continue through the list](#move-through-the-list).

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

Halogen rechecks locks inside the update transaction. Actions still check their own abilities.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-5]{meta='title="src/admin/resources/orders.rs" preview="The Edit page of order 10265 with a Cancel order button and a menu of more actions in its header, above the order’s Number field."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-6]{meta='title="admin/orders.go"'}

### Save pricing separately

Submit the section's fields and record version. Other edits stay in the form. Validation, hooks and [conflict checks](lifecycle-hooks.md#stale-saves) apply.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-7]{meta='title="src/admin/resources/products.rs" preview="The Edit page of Pulse Sport Earbuds with a Details section of its name and description, and a Pricing and inventory section with its own Save button."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-7]{meta='title="admin/products.go"'}

## View page

View shows a read-only form unless you supply an [infolist](../rust/infolists/index.md).

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with an Edit button, showing its customer, Shipped status, total, dates, destination, two items and delivery notes."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/orders.go#resources/pages/view-page-1]{meta='title="admin/orders.go"'}

### Separate reading from editing

Define :rust[`view`]:go[`View`] for readers who can't edit. Otherwise View falls back to :rust[`update`]:go[`Update`].

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-2]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/policies/orders.go#resources/pages/view-page-2]{meta='title="policies/orders.go"'}

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-3]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263, showing its number, with an Edit button in its header."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/reading/orders.go#resources/pages/view-page-3]{meta='title="admin/orders.go"'}

Use :rust[`view_header_actions`]:go[`ViewHeaderActions`] to keep **Edit** beside a packing slip.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-4]{meta='title="src/admin/resources/orders.rs" preview="The View page of order 10263 with Packing slip and Edit buttons in its header."'}

::include[../../go/examples/shop/docs/resources/pages/view-page/header/orders.go#resources/pages/view-page-4]{meta='title="admin/orders.go"'}

Open View in a modal with :rust[`add_with` and `in_modal`]:go[`NewViewAction` and `InModal`].

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-5]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/admin/categories.go#resources/pages/view-page-5]{meta='title="admin/categories.go"'}

## Move through the list

Open an order from **Pending**. On View or Edit, choose **Next record** (`J`) or **Previous record** (`K`) in the header. Navigation continues across pages.

The [`list` query parameter](../shared/query.md#links-to-a-lists-records) preserves the tab, search, filters, grouping, sort and [lens](lenses.md) across reloads and shared links. Without it, or on a [record store](record-stores.md), neither button appears.

Halogen loads neighbours after the page opens, using the reader's tenant, scope and :rust[`view_any`]:go[`ViewAny`] permission. View skips records the reader cannot view. Edit skips those they cannot update. Each direction stops after 100 consecutive denials.

The header shows a position like **2 of 40**. It hides the total, then the position, as each exceeds 10,000 or the table's lower :rust[`count_limit`]:go[`CountLimit`]. With a column sort, an order leaving **Pending** loses its position but keeps its neighbours. Named sorts and relevance searches cover the first 1,000 records.

Use :rust[`without_record_navigation`]:go[`WithoutRecordNavigation`] when staff handle one customer per call. This frees `J` and `K` for actions.

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/view-page-without-record-navigation]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/view-page/customers/customers.go#resources/pages/view-page-without-record-navigation]{meta='title="admin/customers.go"'}

## Simple resources

:rust[`simple`]:go[`Simple`] opens Create and Edit in list modals without page headers, including through [typed links](labels-and-urls.md#linking). View keeps its page.

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-1]{meta='title="src/admin/resources/categories.rs" preview="A Categories list showing Headphones and its headphones slug."'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/admin/categories.go#resources/pages/simple-resources-1]{meta='title="admin/categories.go"'}

Saving refreshes the list. Validation errors keep modals open. Override saving with [:rust[`EditAction::save_with`]:go[`SaveFunc`]](lifecycle-hooks.md#replacing-writes).

Set :rust[`slide_over` and `modal_width`]:go[`SlideOver` and `ModalWidth`] on Edit for a side panel.

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/slide/categories.go#resources/pages/simple-resources-2]{meta='title="admin/categories.go"'}

Disable repeat entry on the table.

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/single/categories.go#resources/pages/simple-resources-3]{meta='title="admin/categories.go"'}
