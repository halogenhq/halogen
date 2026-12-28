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

The list is the page your team sees when they choose a resource in the sidebar. The :rust[`table`]:go[`Table`]:php[`table`] method chooses its columns.

You may put tabs above the table using the :rust[`tabs`]:go[`Tabs`]:php[`tabs`] method. Give each tab a filter. A tab without one, such as **All**, shows every order the user may see:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/3]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three searchable order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/tabs/orders.go#resources/pages/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Tabs/OrderResource.php#resources/pages/3]{meta='title="app/Admin/OrderResource.php"'}

A tab keeps the same columns. If you need different columns as well, give the resource a [lens](lenses.md).

The tables section covers [columns](../tables/columns.md), [search](../tables/searching.md) and showing a count on each [tab](../tables/tabs-and-saved-views.md).

## Adding actions to the header

Some actions apply to the whole list, so your team shouldn't have to select a row first. You may put them above the table using :rust[`index_header_actions` and `add_resource_action`]:go[`IndexHeaderActions` and `NewResourceAction`]:php[`indexHeaderActions`]. For example, an admin may cancel every order that has waited more than two weeks for payment:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/1]{meta='title="src/admin/resources/orders.rs" preview="An Orders list with Cancel unpaid orders above the search box and three order numbers."'}

::include[../../go/examples/shop/docs/resources/pages/actions/orders.go#resources/pages/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#resources/pages/1]{meta='title="app/Policies/OrderPolicy.php"'}

::include[../../php/examples/shop/docs/app/Pages/Unpaid/CancelUnpaidOrders.php#resources/pages/1]{meta='title="app/Admin/Actions/CancelUnpaidOrders.php"'}

::include[../../php/examples/shop/docs/app/Pages/Unpaid/OrderResource.php#resources/pages/1]{meta='title="app/Admin/OrderResource.php"'}

The [action](../actions/index.md) checks who may run it and asks for confirmation. Start its query with :rust[`scoped_query`]:go[`ScopedQuery`]:php[`scopedQuery`], so it only changes orders the user can reach. The search and the selected tab don't narrow this query.

### Keeping Import and Export

If you set up [imports and exports](exporting.md), both actions appear in the header.

:rust[When you replace the header, use `add_import` and `add_export` to keep both actions. For example, you may call `transfers(actions)` in `index_header_actions`:]:go[When you replace the header, use `NewImportAction` and `NewExportAction` to keep both actions. For example, you may call `transfers(orders)` when setting up the resource:]:php[When you replace the header, both actions stay, after your own. List them to choose their order or their place:]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/listing-records/transfers]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/actions/orders.go#resources/listing-records/transfers]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Exports/OrderResource.php#resources/listing-records/transfers]{meta='title="app/Admin/OrderResource.php"'}

### Choosing actions for a row or selection

By default, each row's menu offers **Edit** and **Delete**, and the toolbar offers **Delete** when someone selects records. You may replace these lists using the :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`] and :rust[`toolbar_actions`]:go[`ToolbarActions`]:php[`toolbarActions`] methods.

For example, a resource that [keeps deleted records](deleting-records.md) can offer **Restore** in both places:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/listing-records/restore]{meta='title="src/admin/resources/customers.rs" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."'}

::include[../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/listing-records/restore]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Trash/CustomerResource.php#resources/listing-records/restore]{meta='title="app/Admin/CustomerResource.php"'}

## Showing a summary

You may show [widgets](../widgets/index.md) above the table using the :rust[`header_widgets`]:go[`HeaderWidgets`]:php[`headerWidgets`] method, and below it using :rust[`footer_widgets`]:go[`FooterWidgets`]:php[`footerWidgets`]. A resource's widgets appear on its record pages too. To keep one on the list, use the :rust[`on`]:go[`On`]:php[`on`] method:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/pages/widgets/orders.go#resources/pages/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Summary/OrderResource.php#resources/pages/2]{meta='title="app/Admin/OrderResource.php"'}

## Explaining an empty list

When a list has no records, you may tell your team what to expect. Use :rust[`empty_state_heading`]:go[`EmptyStateHeading`]:php[`emptyStateHeading`], :rust[`empty_state_description`]:go[`EmptyStateDescription`]:php[`emptyStateDescription`] and :rust[`empty_state_icon`]:go[`EmptyStateIcon`]:php[`emptyStateIcon`] to change the message and its icon:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/4]{meta='preview="An empty Orders list with a shopping cart, No orders yet and a message about checkout."'}

::include[../../go/examples/shop/docs/resources/pages/emptystate/orders.go#resources/pages/4]

::include[../../php/examples/shop/docs/resources/listing-records.php#resources/pages/4]{meta='title="app/Admin/OrderResource.php"'}

If the user can do something to fill the list, you may offer an action there using the :rust[`empty_state_action`]:go[`EmptyStateAction`]:php[`emptyStateActions`] method. The action must be in the list's header too. For example, an admin may sync the supplier's catalog:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/action/products.go#tables/layout/empty-state-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/EmptyList/ProductResource.php#tables/layout/empty-state-2]{meta='title="app/Admin/ProductResource.php"'}

::include[../../php/examples/shop/docs/app/Tables/EmptyList/SyncSupplierCatalog.php#tables/layout/empty-state-2]{meta='title="app/Admin/Actions/SyncSupplierCatalog.php"'}

## Making room for more columns

A resource's pages use the panel's content width. If your table has many columns, you may let them fill the window using the :rust[`max_content_width`]:go[`MaxContentWidth`]:php[`maxContentWidth`] method:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/5]{meta='title="src/admin/resources/orders.rs" preview="The Orders list using the full page width for the Number column."'}

::include[../../go/examples/shop/docs/resources/pages/width/orders.go#resources/pages/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Appearance/OrderResource.php#resources/pages/5]{meta='title="app/Admin/OrderResource.php"'}

To change the title, subheading or last breadcrumb, use [page headings](labels-and-urls.md#name-individual-records).

## Creating and editing in modals [#simple-resources]

If the form is short, your team may not need to leave the list. The :rust[`simple`]:go[`Simple`]:php[`isSimple`] method opens Create and Edit in modals over the table:

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-1]{meta='title="src/admin/resources/categories.rs" preview="The Categories list with the actions menu open for Headphones, offering Edit and Delete."'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/admin/categories.go#resources/pages/simple-resources-1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Pages/Simple/CategoryResource.php#resources/pages/simple-resources-1]{meta='title="app/Admin/CategoryResource.php"'}

If validation fails, the modal stays open so the user can correct the fields. Saving refreshes the list.:rust[ You may [replace the modal's save](lifecycle-hooks.md#replacing-writes) without changing how other edits are saved.]:go[ You may [replace the modal's save](lifecycle-hooks.md#replacing-writes) without changing how other edits are saved.]

The modals are as wide as the [form](editing-records.md#adjusting-the-form-width), if you set its width. They have no header actions. [Links to Create and Edit](labels-and-urls.md#linking) open the same modals. View keeps its own page.

:::rust
By default, the create form has a second button that saves the record and starts another. You may remove it using the `without_create_another` method on the table:
:::

:::go
By default, the create form has a second button that saves the record and starts another. You may remove it using the `WithoutCreateAnother` method on the table:
:::

:::php
By default, the create form has a second button that saves the record and starts another. You may remove it by calling `withoutCreateAnother` on the table.
:::

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/single/categories.go#resources/pages/simple-resources-3]{meta='title="admin/categories.go"'}

### Sliding the form in from the side

To open the Edit form in a side panel, use the :rust[`slide_over`]:go[`SlideOver`]:php[`slideOver`] method on the Edit action. You may set its width using :rust[`modal_width`]:go[`ModalWidth`]:php[`modalWidth`]:

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/slide/categories.go#resources/pages/simple-resources-2]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Pages/SlideOver/CategoryResource.php#resources/pages/simple-resources-2]{meta='title="app/Admin/CategoryResource.php"'}

## Extending several resources [#extend-several-lists]

If several lists need the same action, column or filter, you may add it once using the :rust[`resources_with`]:go[`ResourcesFunc`]:php[`resourcesUsing`] method on the panel. Halogen calls your function for each resource, so you may choose which ones to change by their slug:php[, class or model].

Give each action, column and filter a name that the resource and its lenses don't already use.

### Adding a column and a row action

In this example, your team can flag any record for an admin, and the customers list shows how often each customer changed:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/panel/panel.go#resources/pages/6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/AdminPanelProvider.php#resources/pages/6]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/SeveralLists/FlagForAdmin.php#resources/pages/6]{meta='title="app/Admin/Actions/FlagForAdmin.php"'}

:rust[`add_column`]:go[`AddColumn`]:php[`addColumns`] adds the column, and :rust[`PanelColumn::new`]:go[`NewPanelColumn`]:php[`TextColumn::loaded`] loads its values for a whole page of records at once. Your function receives the :rust[route keys of the listed records and returns a value for each]:go[route keys of the listed records and returns a value for each]:php[listed records and returns the value of each by its key]. The :rust[`label`]:go[`Label`]:php[`label`] method sets the heading, and :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`] shows a zero when there is no value. The :rust[`toggleable`]:go[`Toggleable`]:php[`toggleable`] method lets the user hide the column, and :rust[`toggleable_hidden_by_default`]:go[`ToggleableHiddenByDefault`]:php[`toggleableHiddenByDefault`] starts with it hidden.

:::php
You may add any column that you'd put in a `table` method.
:::

:rust[`add_record_action`]:go[`AddRecordAction`]:php[`addRecordActions`] adds :rust[`PanelRecordAction`]:go[`NewPanelRecordAction`]:php[an action] to each row. :rust[By default, the user needs permission to update the record.]:go[By default, the user needs permission to update the record.]:php[Set its `$model` to `Model::class` to let it run on the records of any resource.] In this example, :rust[`ABILITY`]:go[`Ability`]:php[`ability`] lets anyone who can view a record flag it.

### Offering actions in other places

You may also add an action to the list's header, to a record's page or to a selection:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/listing-records/placements]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/panel/panel.go#resources/listing-records/placements]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Placed/AdminPanelProvider.php#resources/listing-records/placements]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Placed/RequestReview.php#resources/listing-records/placements]{meta='title="app/Admin/Actions/RequestReview.php"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Placed/FlagSelection.php#resources/listing-records/placements]{meta='title="app/Admin/Actions/FlagSelection.php"'}

- :rust[`add_header_action`]:go[`AddHeaderAction`]:php[`addHeaderActions`] takes :rust[`PanelResourceAction`]:go[`NewPanelResourceAction`]:php[a `ResourceAction`], which runs on the whole list. :rust[By default, the user needs access to the list. You may ask for another ability with `ABILITY`.]:go[By default, the user needs access to the list. You may ask for another ability with `Ability`.]:php[Its `model` method returns the model of the list that it runs on.]
- :rust[`add_record_header_action`]:go[`AddRecordHeaderAction`]:php[`addRecordHeaderActions`] puts a record action above an individual record.
- :rust[`add_bulk_action`]:go[`AddBulkAction`]:php[`addBulkActions`] takes :rust[`PanelBulkAction`]:go[`NewPanelBulkAction`]:php[a `BulkAction`], which runs on the selected records. Halogen checks each record separately and reports the ones it refused.

If an error on one record should undo the changes to the others, use the :rust[`atomic`]:go[`Atomic`]:php[`atomic`] method. It needs a resource with a model.

You may change the messages your team sees using :rust[`success_notification_title`]:go[`SuccessNotificationTitle`]:php[`successNotificationTitle`] and :rust[`failure_notification_title`]:go[`FailureNotificationTitle`]:php[`failureNotificationTitle`].

### Filtering by related records

You may add a filter to the resources you choose using :rust[`add_filter`]:go[`AddFilter`]:php[`addFilters`] with :rust[`PanelFilter::new`]:go[`NewPanelFilter`]:php[`SelectFilter::query`]. This filter finds products by their tags:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/tagged-filter]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/filter/panel.go#resources/pages/tagged-filter]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/SeveralLists/Tagged/AdminPanelProvider.php#resources/pages/tagged-filter]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[Its query must select a single column containing the matching primary keys. Here the join table supplies the product IDs for the chosen tags.]:go[Its query must select a single column containing the matching primary keys. Here the join table supplies the product IDs for the chosen tags.]:php[Your `queryUsing` function narrows the list's query. Here it keeps the products that have one of the chosen tags.]

The :rust[`multiple`]:go[`Multiple`]:php[`multiple`] method lets the user choose several tags. The :rust[`always_visible`]:go[`AlwaysVisible`]:php[`alwaysVisible`] method keeps the filter on the page, so the user doesn't have to pick it from **Add filter** first.

The :rust[`search_results_with`]:go[`SearchResultsFunc`]:php[`searchResultsUsing`] method finds tags as the user types. You also need :rust[`option_labels_with`]:go[`OptionLabelsFunc`]:php[`optionLabelsUsing`], which returns the names of tags that are already chosen, such as when someone follows a link to the filtered list.

If there are only a few choices, you may pass their values and labels to :rust[`options`]:go[`Options`]:php[`options`] instead:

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
| Files | `add_import`, `add_export` | `NewImportAction`, `NewExportAction` | `ImportAction`, `ExportAction` | Place the file actions in a header of your own. |
| Rows | `record_actions`, `toolbar_actions` | `RecordActions`, `ToolbarActions` | `recordActions`, `toolbarActions` | Choose row and bulk actions. |
| Summaries | `header_widgets`, `footer_widgets`, `on` | `HeaderWidgets`, `FooterWidgets`, `On` | `headerWidgets`, `footerWidgets`, `on` | Put widgets above or below the list. |
| Empty list | `empty_state_heading`, `empty_state_description`, `empty_state_icon`, `empty_state_action` | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon`, `EmptyStateAction` | `emptyStateHeading`, `emptyStateDescription`, `emptyStateIcon`, `emptyStateActions` | Explain an empty table and offer a header action. |
| Width | `max_content_width` | `MaxContentWidth` | `maxContentWidth` | Change the width of the resource's pages. |
| Modals | `simple`, `slide_over`, `modal_width` | `Simple`, `SlideOver`, `ModalWidth` | `isSimple`, `slideOver`, `modalWidth` | Create and edit over the list. |
| Repeat entry | `without_create_another` | `WithoutCreateAnother` | `withoutCreateAnother` | Hide **Create and add another**. |
| Several resources | `resources_with` | `ResourcesFunc` | `resourcesUsing` | Extend each resource on the panel. |
| Column | `add_column`, `PanelColumn::new` | `AddColumn`, `NewPanelColumn` | `addColumns`, `TextColumn::loaded` | Load values for the listed records. |
| Visibility | `toggleable`, `toggleable_hidden_by_default` | `Toggleable`, `ToggleableHiddenByDefault` | `toggleable`, `toggleableHiddenByDefault` | Let users choose when the column appears. |
| List action | `add_header_action`, `PanelResourceAction` | `AddHeaderAction`, `NewPanelResourceAction` | `addHeaderActions`, `ResourceAction` | Act on a list. |
| Record action | `add_record_action`, `add_record_header_action`, `PanelRecordAction` | `AddRecordAction`, `AddRecordHeaderAction`, `NewPanelRecordAction` | `addRecordActions`, `addRecordHeaderActions`, `Action` | Act on a row or record page. |
| Selection | `add_bulk_action`, `PanelBulkAction`, `atomic` | `AddBulkAction`, `NewPanelBulkAction`, `Atomic` | `addBulkActions`, `BulkAction`, `atomic` | Act on the selected records, all or none if you choose. |
| Permission | `ABILITY` | `Ability` | `ability` | Choose the policy check. |
| Feedback | `success_notification_title`, `failure_notification_title` | `SuccessNotificationTitle`, `FailureNotificationTitle` | `successNotificationTitle`, `failureNotificationTitle` | Set the result messages. |
| Filter | `add_filter`, `PanelFilter::new` | `AddFilter`, `NewPanelFilter` | `addFilters`, `SelectFilter::query` | Filter the list by related records. |
| Text | `label`, `placeholder` | `Label`, `Placeholder` | `label`, `placeholder` | Set column or filter text. |
| Choices | `multiple`, `always_visible`, `promoted`, `options` | `Multiple`, `AlwaysVisible`, `Promoted`, `Options` | `multiple`, `alwaysVisible`, `promoted`, `options` | Allow several values, keep the filter visible, put it beside the search or supply choices. |
| Search | `search_results_with`, `option_labels_with` | `SearchResultsFunc`, `OptionLabelsFunc` | `searchResultsUsing`, `optionLabelsUsing` | Search for choices and name the chosen ones. |
