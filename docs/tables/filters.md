---
title: Filters
description: Filter records by choices, dates, custom conditions or rules the user combines.
type: reference
related:
  - tables/search
  - tables/saved-views
  - tables/column-basics
  - resources/soft-deletes
---

Add filters to let staff narrow the list without typing a search.

::include[../../rust/examples/shop/docs/tables-filters/src/filters.rs#tables/filters/1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a Status: Pending, Processing chip beside Reset."'}

::include[../../go/examples/shop/docs/tables/filters/admin/orders.go#tables/filters/1]{meta='title="admin/orders.go"'}

## Declare the controls [#tablefilters]

| Option | Rust | Go | Does |
|---|---|---|---|
| Filters | `filters` | `Filters` | Add controls in declaration order. |
| Label | `label` | `Label` | Replace the label derived from the name. |
| Query name | `name` | `Name` | Give a field filter its own key when two filters use the same field. |
| Persistent control | `always_visible` | `AlwaysVisible` | Keep this control visible. Other filters appear when active or chosen from **Add filter**. |
| Initial value | `default` | `Default` | Set a ternary choice, select value or checkbox while the query sets no filters. |

A column withheld by policy takes its field filters with it. To include or isolate deleted records, see [soft deletes](../rust/resources/soft-deletes.md).

## Filter layout [#filter-layout]

| Option | Rust | Go | Does |
|---|---|---|---|
| Placement | `filters_layout` | `FiltersLayout` | Open a popover or modal, or put controls above, below or beside the list. |
| Application | `defer_filters`, `without_deferred_filters` | `DeferFilters`, `WithoutDeferredFilters` | Wait for **Apply** or run the query as each control changes. |
| Columns | `filters_form_columns` | `FiltersFormColumns`, `ResponsiveFiltersFormColumns` | Use equal columns or vary the count by container size. |
| Size | `filters_form_width`, `filters_form_max_height` | `FiltersFormWidth`, `FiltersFormMaxHeight` | Set the popover or modal width and the height at which it scrolls. |
| Groups | `filters_form_schema` | `FiltersFormSchema` | Arrange named filters in grids and sections. |
| Grid | `FiltersGrid`, `filters` | `NewFiltersGrid`, `NewResponsiveFiltersGrid`, `Filters` | Place controls in order across a grid. |
| Section | `FiltersSection`, `description`, `columns`, `collapsible`, `filters` | `NewFiltersSection`, `Description`, `Columns`, `ResponsiveColumns`, `Collapsible`, `Filters` | Group controls under a heading with optional help and folding. |

:::rust
Choose a `FiltersLayout` variant. `Dropdown` and `Modal` open over the list. `AboveContent` and `BelowContent` span its width. `BeforeContent` and `AfterContent` put controls at either side.
:::

:::go
Use `schema.FiltersLayoutDropdown` or `schema.FiltersLayoutModal` to open over the list. `schema.FiltersLayoutAboveContent` and `schema.FiltersLayoutBelowContent` span its width. `schema.FiltersLayoutBeforeContent` and `schema.FiltersLayoutAfterContent` put controls at either side.
:::

The default **Filters** button opens a popover. Below `md`, all layouts open a sheet. Active chips stay above the list. The layouts above and on either side of the list also have collapsible variants.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/products.go#tables/filters/filter-layout-1]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-2]{meta='title="admin/orders.go"'}

### Apply several changes together

Popovers, modals and sheets wait for **Apply** by default. Inline controls apply immediately.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-3]

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-4]

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-5]

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-5]{meta='title="admin/orders.go"'}

### Group related filters

Name each filter at most once. An unknown or repeated name stops registration. Unassigned filters follow the groups.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/products.go#tables/filters/filter-layout-6]{meta='title="admin/products.go"'}

## TernaryFilter [#ternary-filter]

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/orders.go#tables/filters/ternary-filter-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `placeholder`, `true_label`, `false_label` | `Placeholder`, `TrueLabel`, `FalseLabel` | Rename **All**, **Yes** and **No**. |
| Custom condition | `TernaryFilter::query`, `query_with` | `NewQueryTernaryFilter`, `QueryFunc` | Choose what each boolean answer keeps. |

A boolean field matches true or false. Another nullable field matches set or missing. **All** leaves both in the list.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-3]

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/products.go#tables/filters/ternary-filter-3]{meta='title="admin/products.go"'}

### Ask a question about other records [#ternaryfilterquery]

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/customers.go#tables/filters/ternary-filter-4]{meta='title="admin/customers.go"'}

## SelectFilter [#select-filter]

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/products.go#tables/filters/select-filter-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `options`, `enum_options`, `options_with` | `Options`, `EnumOptions`, `OptionsFunc` | Supply pairs, enum choices or options loaded for the user. |
| Prompt | `placeholder` | `Placeholder` | Rename the choice that clears the filter. |
| Several values | `multiple` | `Multiple` | Keep records matching any chosen value. Supply a list for the default. |
| Missing values | `empty_option`, `empty_option_label` | `EmptyOption`, `EmptyOptionLabel` | Offer **None** or give it a label of your own. |
| Relationship | `SelectFilter::relationship` | `NewRelationshipSelectFilter` | Choose a related record by title. |
| Option search | `searchable`, `preload` | `Searchable`, `Preload` | Search choices and optionally load the first related records with the list. |
| Related records | `query_with`, `option_label_with` | `QueryFunc`, `OptionLabelFunc` | Narrow the related query and label each choice and chip. |
| Custom query | `SelectFilter::query`, `query_with` | `NewQuerySelectFilter`, `QueryFunc` | Apply the selected values to your own query. |
| Remote choices | `search_results_with`, `option_labels_with` | `SearchResultsFunc`, `OptionLabelsFunc` | Find choices as the user types and resolve labels for selected values. |

### Supply choices [#options_with]

Use one source of options. When a callback loads choices for the current user, keep access restrictions in the resource’s scope. A list of choices alone doesn’t restrict access.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-3]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-4]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-4]{meta='title="admin/products.go"'}

### Find records with no value [#empty_option]

Choose **None** to find categories without a parent. The empty option works on a single-choice field or relationship filter.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-5]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-5]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-6]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-6]{meta='title="admin/orders.go"'}

### Search related records

The related resource’s list policy and scope determine the records on offer. Without that resource or list access, the filter offers none.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-7]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-8]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-8]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-9]

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-9]{meta='title="admin/orders.go"'}

### Filter by a customer’s country [#selectfilterquery]

Use a named query filter when the value belongs to another record. For remote choices, provide both callbacks so a saved selection has a label before the first search.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-customer-country]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-customer-country]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-countries]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-countries]{meta='title="admin/orders.go"'}

## DateFilter [#date-filter]

::include[../../rust/examples/shop/docs/tables-filters/src/filters/date_filter.rs#tables/filters/date-filter-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/date-filter/admin/orders.go#tables/filters/date-filter-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Precision | `time` | `Time` | Add hours and minutes to each end of a range on a field that holds time. |

Leave either end open for a one-sided range. For timestamps, days follow the request’s time zone, set by the panel’s :rust[`timezone` or `timezone_with`]:go[`Timezone` or `TimezoneFunc`]. The end includes the entire selected day or minute.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/date_filter.rs#tables/filters/date-filter-5]

::include[../../go/examples/shop/docs/tables/filters/date-filter/admin/orders.go#tables/filters/date-filter-5]{meta='title="admin/orders.go"'}

## QueryFilter [#query-filter]

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/admin/products.go#tables/filters/query-filter-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Condition | `query_with` | `QueryFunc` | Narrow the current query for the user. |
| Switch | `toggle` | `Toggle` | Show a switch in place of the checkbox. |
| Form | `schema` | `NewFormQueryFilter` | Collect and validate several inputs for one condition. |
| Chips | `indicators_with` | `IndicatorsFunc` | Describe the applied values above the table. |
| Clearing | `removable`, `removing` | `Removable`, `Removing` | Let a chip clear the whole filter or one field. |

Turn on a checkbox by default when the team usually needs the narrower list.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-4]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a To ship chip beside Reset."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/admin/orders.go#tables/filters/query-filter-4]{meta='title="admin/orders.go"'}

### Collect a range of prices [#schema]

Give the filter a form and use the validated bounds in the query. If each bound has a chip, clearing the lower bound can leave the upper bound in place.

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/price/products.go#tables/filters/query-filter-5]{meta='title="admin/products.go"'}

## QueryBuilder [#query-builder]

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/admin/order_segment.go#tables/filters/query-builder-1]{meta='title="admin/order_segment.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Rules | `constraints` | `Constraints` | Choose which fields and relationships the user can constrain. |
| Limits | `max_rules`, `max_depth` | `MaxRules`, `MaxDepth` | Lower the limits of 100 rules and five levels. A depth of one excludes **or** blocks. |
| Text | `TextConstraint` | `NewTextConstraint` | Match part, beginning, end or all of a string. |
| Numbers | `NumberConstraint` | `NewNumberConstraint` | Compare for equality or set a lower or upper bound. |
| Dates | `DateConstraint` | `NewDateConstraint` | Match before, after, on a day, in a month or in a year. |
| Boolean | `BooleanConstraint` | `NewBooleanConstraint` | Check for true or its inverse. |
| Choices | `SelectConstraint`, `options` | `NewSelectConstraint`, `Options`, `EnumOptions` | Match one of the declared choices. |
| Relationship | `RelationshipConstraint` | `NewRelationshipConstraint` | Check for related records. |
| Available comparisons | `operators` | `Operators` | Restrict and order comparisons for text, numbers or dates. |
| Presence | `nullable` | `Nullable` | Offer **is filled** on nullable number and select constraints. |

### Combine rules

All rules in a group must hold. An **or** block accepts any of its groups. Use a label to explain a field in the team’s terms. To narrow the available comparisons, pass :rust[`TextOperator`, `NumberOperator` or `DateOperator` values for the field’s type]:go[`schema.QueryOperator` values supported by the field’s type] to :rust[`operators`]:go[`Operators`].

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-3]

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/filters/query-builder-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-4]

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/filters/query-builder-4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-5]

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/filters/query-builder-5]{meta='title="admin/products.go"'}
