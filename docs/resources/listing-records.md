---
title: Listing Records
description: Help your team find records, work from the list and use the same actions and filters on several resources.
type: how-to
related:
  - tables/index
  - tables/tabs-and-saved-views
  - resources/creating-records
  - resources/lenses
  - actions/index
filament: ListRecords
---

## Introduction

The list is the page your team sees when they choose a resource in the sidebar. Use :rust[`table`]:go[`Table`]:php[`table`] to choose its columns. For example, your team may want to search by order number and switch between pending and shipped orders.

Use :rust[`tabs`]:go[`Tabs`]:php[`tabs`] to put these choices above the table. Give each tab a filter except **All**, which shows every order the user may see:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/3]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three searchable order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/tabs/orders.go#resources/pages/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Tabs/OrderResource.php#resources/pages/3]{meta='title="app/Admin/OrderResource.php"'}

Choosing **Pending** keeps the same columns and shows just the orders waiting for payment. If you need a different set of columns as well, you may give the resource a [lens](lenses.md).

You may also choose which [columns](../tables/columns.md) to [search](../tables/searching.md) or show a count beside each [tab](../tables/tabs-and-saved-views.md).

## Adding actions to the header

If an action applies to the list as a whole, your team shouldn't have to select a row. You may put it above the table using :rust[`index_header_actions` and `add_resource_action`]:go[`IndexHeaderActions` and `NewResourceAction`]:php[`indexHeaderActions`].

For example, an admin may want to cancel every order that has waited more than two weeks for payment:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with Cancel unpaid orders above the search box and three order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/actions/orders.go#resources/pages/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#resources/pages/1]{meta='title="app/Policies/OrderPolicy.php"'}

::include[../../php/examples/shop/docs/app/Pages/Unpaid/CancelUnpaidOrders.php#resources/pages/1]{meta='title="app/Admin/Actions/CancelUnpaidOrders.php"'}

::include[../../php/examples/shop/docs/app/Pages/Unpaid/OrderResource.php#resources/pages/1]{meta='title="app/Admin/OrderResource.php"'}

The [action](../actions/index.md) checks who may run it and asks for confirmation. It starts with :rust[`scoped_query`]:go[`ScopedQuery`]:php[`scopedQuery`] so it only changes orders the current user can reach. The search box and selected tab don't narrow this query.

### Keeping Import and Export

If you configure [imports and exports](exporting.md), both actions appear in the header by default. You may move them to the toolbar.

:rust[When you replace the header, use `add_import` and `add_export` to keep both actions. For example, you may call `transfers(actions)` in `index_header_actions`:]:go[When you replace the header, use `NewImportAction` and `NewExportAction` to keep both actions. For example, you may call `transfers(orders)` when setting up the resource:]:php[When you replace the header, both actions stay, after your own. List them to choose their order or their place:]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/listing-records/transfers]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/actions/orders.go#resources/listing-records/transfers]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Exports/OrderResource.php#resources/listing-records/transfers]{meta='title="app/Admin/OrderResource.php"'}

### Choosing actions for a row or selection

By default, each row's menu offers **Edit** and **Delete**. The toolbar offers **Delete** when someone selects records. You may replace these lists using :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`] and :rust[`toolbar_actions`]:go[`ToolbarActions`]:php[`toolbarActions`].

For example, a resource that [keeps deleted records](deleting-records.md) can offer **Restore** in both places:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/listing-records/restore]{meta='title="src/admin/resources/customers.rs" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."'}

::include[../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/listing-records/restore]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Trash/CustomerResource.php#resources/listing-records/restore]{meta='title="app/Admin/CustomerResource.php"'}

## Showing a summary

By default, there are no widgets around the table. Use :rust[`header_widgets`]:go[`HeaderWidgets`]:php[`headerWidgets`] to show a chart above the list and :rust[`footer_widgets`]:go[`FooterWidgets`]:php[`footerWidgets`] for one below it.

Here the team can compare orders by status and revenue by week. Restrict each [widget](../widgets/dashboards.md) to the list using :rust[`on`]:go[`On`]:php[`on`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/widgets/orders.go#resources/pages/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Summary/OrderResource.php#resources/pages/2]{meta='title="app/Admin/OrderResource.php"'}

## Explaining an empty list

Before a store makes its first sale, you may want to tell the team when to expect an order. Use :rust[`empty_state_heading`]:go[`EmptyStateHeading`]:php[`emptyStateHeading`], :rust[`empty_state_description`]:go[`EmptyStateDescription`]:php[`emptyStateDescription`] and :rust[`empty_state_icon`]:go[`EmptyStateIcon`]:php[`emptyStateIcon`] to change the message and its icon:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/4]{meta='preview="An empty Orders list with a shopping cart, No orders yet and a message about checkout."'}

::include[../../go/examples/shop/docs/resources/pages/emptystate/orders.go#resources/pages/4]

::include[../../php/examples/shop/docs/resources/listing-records.php#resources/pages/4]{meta='title="app/Admin/OrderResource.php"'}

:::rust
If the user can do something to fill the list, use `empty_state_action` to offer an action there. Register it in the list's header too. For example, an admin may sync the supplier's catalog:
:::

:::go
If the user can do something to fill the list, use `EmptyStateAction` to offer an action there. Register it in the list's header too. For example, an admin may sync the supplier's catalog:
:::

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/action/products.go#tables/layout/empty-state-2]{meta='title="admin/products.go"'}

## Making room for more columns

By default, the resource uses the panel's content width. You may let its pages fill the window using :rust[`max_content_width`]:go[`MaxContentWidth`]:php[`maxContentWidth`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/5]{meta='title="src/admin/resources/orders.rs" preview="The Orders list using the full page width for the Number column."'}

::include[../../go/examples/shop/docs/resources/pages/width/orders.go#resources/pages/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Appearance/OrderResource.php#resources/pages/5]{meta='title="app/Admin/OrderResource.php"'}

To change the title, subheading or last breadcrumb, use [page headings](labels-and-urls.md#name-individual-records).

## Creating and editing in modals [#simple-resources]

If the form is short, you may want to keep the list in sight. Use :rust[`simple`]:go[`Simple`]:php[`isSimple`] to open Create and Edit in modals over the table:

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-1]{meta='title="src/admin/resources/categories.rs" preview="The Categories list with the actions menu open for Headphones, offering Edit and Delete."'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/admin/categories.go#resources/pages/simple-resources-1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Pages/Simple/CategoryResource.php#resources/pages/simple-resources-1]{meta='title="app/Admin/CategoryResource.php"'}

The modals are as wide as the [form's own width](editing-records.md#adjusting-the-form-width), if you set one. They have no page header actions. [Links to Create and Edit](labels-and-urls.md#linking) open the same modals. View keeps its own page.

If validation fails, the modal stays open so the user can correct the fields. Saving refreshes the list.:rust[ You may [replace the modal's save](lifecycle-hooks.md#replacing-writes) without changing how other edits are saved.]:go[ You may [replace the modal's save](lifecycle-hooks.md#replacing-writes) without changing how other edits are saved.]

### Sliding the form in from the side

Use :rust[`slide_over`]:go[`SlideOver`]:php[`slideOver`] on the Edit action to open a side panel. You may set its width using :rust[`modal_width`]:go[`ModalWidth`]:php[`modalWidth`]:

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/slide/categories.go#resources/pages/simple-resources-2]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Pages/SlideOver/CategoryResource.php#resources/pages/simple-resources-2]{meta='title="app/Admin/CategoryResource.php"'}

:::rust
Use `without_create_another` on the table to hide **Create and add another**:
:::

:::go
Use `WithoutCreateAnother` on the table to hide **Create and add another**:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/single/categories.go#resources/pages/simple-resources-3]{meta='title="admin/categories.go"'}

## Extending several resources [#extend-several-lists]

If your team needs the same action or column on several lists, use :rust[`resources_with`]:go[`ResourcesFunc`]:php[`resourcesUsing`] on the panel. Halogen calls your function for each registration. You may choose which resources to change by their slug:php[, class or model].

### Adding a column and a row action

For example, your team may want to flag any record for an admin and check how often a customer changed. Use :rust[`add_column`]:go[`AddColumn`]:php[`addColumns`] with :rust[`PanelColumn::new`]:go[`NewPanelColumn`]:php[`TextColumn::loaded`] to load the counts for a page at a time. Your function receives the :rust[route keys of the listed records and returns a value for each]:go[route keys of the listed records and returns a value for each]:php[listed records and returns the value of each by its key].

The :rust[`label`]:go[`Label`]:php[`label`] method sets the column heading and :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`] shows zero when the log has no entry. Use :rust[`toggleable`]:go[`Toggleable`]:php[`toggleable`] to let the user hide the column and :rust[`toggled_hidden_by_default`]:go[`ToggleableHiddenByDefault`]:php[`toggleableHiddenByDefault`] to start with it hidden.

:::php
You may add any column and filter that you'd put in a `table` method.
:::

Add :rust[`PanelRecordAction`]:go[`NewPanelRecordAction`]:php[an action] to each row using :rust[`add_record_action`]:go[`AddRecordAction`]:php[`addRecordActions`]. :rust[By default, the user needs permission to update the record.]:go[By default, the user needs permission to update the record.]:php[Set its `$model` to `Model::class` to let it run on the records of any resource.] Here :rust[`ABILITY`]:go[`Ability`]:php[`ability`] lets anyone who can view it flag it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/panel/panel.go#resources/pages/6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/AdminPanelProvider.php#resources/pages/6]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/SeveralLists/FlagForAdmin.php#resources/pages/6]{meta='title="app/Admin/Actions/FlagForAdmin.php"'}

Keep action, column and filter names unique within each resource and its lenses.

### Offering actions in other places

Use :rust[`add_header_action`]:go[`AddHeaderAction`]:php[`addHeaderActions`] with :rust[`PanelResourceAction`]:go[`NewPanelResourceAction`]:php[a `ResourceAction`] to request a review of the whole list. :rust[By default, the user needs access to the list. You may ask for another ability with `ABILITY`.]:go[By default, the user needs access to the list. You may ask for another ability with `Ability`.]:php[Its `model` method returns the model of the list that it runs on.] Use :rust[`add_record_header_action`]:go[`AddRecordHeaderAction`]:php[`addRecordHeaderActions`] to offer a record action above an individual record.

For a selection, pass :rust[`PanelBulkAction`]:go[`NewPanelBulkAction`]:php[a `BulkAction`] to :rust[`add_bulk_action`]:go[`AddBulkAction`]:php[`addBulkActions`]. Halogen checks each record separately and reports the ones it refused. On a model resource, you may use :rust[`atomic`]:go[`Atomic`]:php[`atomic`] so that an error on one record undoes the changes to the others.

You may change the messages your team sees using :rust[`success_notification_title`]:go[`SuccessNotificationTitle`]:php[`successNotificationTitle`] and :rust[`failure_notification_title`]:go[`FailureNotificationTitle`]:php[`failureNotificationTitle`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/listing-records/placements]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/panel/panel.go#resources/listing-records/placements]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Placed/AdminPanelProvider.php#resources/listing-records/placements]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Placed/RequestReview.php#resources/listing-records/placements]{meta='title="app/Admin/Actions/RequestReview.php"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Placed/FlagSelection.php#resources/listing-records/placements]{meta='title="app/Admin/Actions/FlagSelection.php"'}

### Filtering by related records

Use :rust[`add_filter`]:go[`AddFilter`]:php[`addFilters`] with :rust[`PanelFilter::new`]:go[`NewPanelFilter`]:php[`SelectFilter::query`] to add a filter to the model resources you choose. :rust[Its query must select a single column containing the matching primary keys. Here the join table supplies the product IDs for the chosen tags.]:go[Its query must select a single column containing the matching primary keys. Here the join table supplies the product IDs for the chosen tags.]:php[Your `queryUsing` function narrows the list's query. Here it keeps the products that have one of the chosen tags.]

Use :rust[`label`]:go[`Label`]:php[`label`] and :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`] for the heading and prompt. The :rust[`multiple`]:go[`Multiple`]:php[`multiple`] method lets the user choose several tags. Use :rust[`always_visible`]:go[`AlwaysVisible`]:php[`alwaysVisible`] to show it without having to choose it from **Add filter**.

The :rust[`search_results_with`]:go[`SearchResultsFunc`]:php[`searchResultsUsing`] method finds tags as the user types. Supply :rust[`option_labels_with`]:go[`OptionLabelsFunc`]:php[`optionLabelsUsing`] too, so the filter can show the selected names when someone follows a link:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/tagged-filter]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/filter/panel.go#resources/pages/tagged-filter]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Tagged/AdminPanelProvider.php#resources/pages/tagged-filter]{meta='title="app/Providers/AdminPanelProvider.php"'}

For a short list, you may give :rust[`options`]:go[`Options`]:php[`options`] the values and labels directly. Use the tag IDs from your store:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/listing-records/fixed-tags]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/filter/panel.go#resources/listing-records/fixed-tags]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Fixed/AdminPanelProvider.php#resources/listing-records/fixed-tags]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Available methods

These methods arrange the list and extend the resources on a panel.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| List | `table`, `tabs` | `Table`, `Tabs` | `table`, `tabs` | Define columns and switch between subsets. |
| Header | `index_header_actions`, `add_resource_action` | `IndexHeaderActions`, `NewResourceAction` | `indexHeaderActions` | Run an action without a record. |
| Scope | `scoped_query` | `ScopedQuery` | `scopedQuery` | Query the records this user can reach. |
| Files | `add_import`, `add_export` | `NewImportAction`, `NewExportAction` | | Keep the file actions in a custom header. |
| Rows | `record_actions`, `toolbar_actions` | `RecordActions`, `ToolbarActions` | `recordActions`, `toolbarActions` | Choose row and bulk actions. |
| Summaries | `header_widgets`, `footer_widgets`, `on` | `HeaderWidgets`, `FooterWidgets`, `On` | | Put widgets above or below the list. |
| Empty list | `empty_state_heading`, `empty_state_description`, `empty_state_icon`, `empty_state_action` | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon`, `EmptyStateAction` | `emptyStateHeading`, `emptyStateDescription`, `emptyStateIcon` | Explain an empty table and offer a header action. |
| Width | `max_content_width` | `MaxContentWidth` | `maxContentWidth` | Override the panel's width. |
| Modals | `simple`, `slide_over`, `modal_width` | `Simple`, `SlideOver`, `ModalWidth` | `isSimple`, `slideOver`, `modalWidth` | Create and edit over the list. |
| Repeat entry | `without_create_another` | `WithoutCreateAnother` | | Hide **Create and add another**. |
| Registrations | `resources_with` | `ResourcesFunc` | `resourcesUsing` | Extend each resource on the panel. |
| Column | `add_column`, `PanelColumn::new` | `AddColumn`, `NewPanelColumn` | `addColumns`, `TextColumn::loaded` | Load values by route key. |
| Visibility | `toggleable`, `toggled_hidden_by_default` | `Toggleable`, `ToggleableHiddenByDefault` | `toggleable`, `toggleableHiddenByDefault` | Let users choose when the column appears. |
| List action | `add_header_action`, `PanelResourceAction` | `AddHeaderAction`, `NewPanelResourceAction` | `addHeaderActions`, `ResourceAction` | Act on a list. |
| Record action | `add_record_action`, `add_record_header_action`, `PanelRecordAction` | `AddRecordAction`, `AddRecordHeaderAction`, `NewPanelRecordAction` | `addRecordActions`, `addRecordHeaderActions`, `Action` | Act on a row or record page. |
| Selection | `add_bulk_action`, `PanelBulkAction`, `atomic` | `AddBulkAction`, `NewPanelBulkAction`, `Atomic` | `addBulkActions`, `BulkAction`, `atomic` | Check each record and optionally share a transaction. |
| Permission | `ABILITY` | `Ability` | `ability` | Choose the policy check. |
| Feedback | `success_notification_title`, `failure_notification_title` | `SuccessNotificationTitle`, `FailureNotificationTitle` | `successNotificationTitle`, `failureNotificationTitle` | Set the result messages. |
| Filter | `add_filter`, `PanelFilter::new` | `AddFilter`, `NewPanelFilter` | `addFilters`, `SelectFilter::query` | Select matching primary keys. |
| Text | `label`, `placeholder` | `Label`, `Placeholder` | `label`, `placeholder` | Set column or filter text. |
| Choices | `multiple`, `always_visible`, `promoted`, `options` | `Multiple`, `AlwaysVisible`, `Promoted`, `Options` | `multiple`, `alwaysVisible`, `promoted`, `options` | Allow several values, keep the control visible, put it beside the search or supply choices. |
| Search | `search_results_with`, `option_labels_with` | `SearchResultsFunc`, `OptionLabelsFunc` | `searchResultsUsing`, `optionLabelsUsing` | Search and resolve selected values. |
