---
title: Filters
description: Narrow a table by a choice, a date, a yes or no question or a condition you write.
---

## Introduction [#tablefilters]

Filters let your team narrow a [table](index.md) without typing a search. Pass them to the :rust[`filters`]:go[`Filters`]:php[`filters`] method, in the order you want them to appear:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/mod.rs#tables/filters/1]{meta='title="src/admin/resources/orders.rs" preview="The open Filters panel over a list of orders, with a Status select on All, empty From and To dates under Placed, and an Apply button."'}

::include[../../go/examples/shop/docs/tables/filters/admin/resource.go#tables/filters/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Filters/OrderResource.php#tables/filters/1]{meta='title="app/Admin/OrderResource.php"'}

By default, Halogen names each filter after its column. You may choose another name using :rust[`label`]:go[`Label`]:php[`label`], as the date filter does.

Each active filter appears above the table as a chip. Your team may click a chip to change its filter, or remove it with the button at its end. **Add filter** after the last chip turns on another one. These changes apply at once.

The filters are part of the URL, so your team may share a filtered table as a link. If a link holds a filter that Halogen can't read, the table opens without it and names it in a notice.

If a policy hides a column from a user, its filters are hidden too.

This page covers four kinds of filters. There is also a [query builder](query-builder.md) for rules that your team combines, and a filter for [deleted records](../resources/deleting-records.md).

## Select filter [#select-filter]

A select filter keeps the records with the chosen value. Pass the choices to the :rust[`options`]:go[`Options`]:php[`options`] method:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-3]{meta='title="src/admin/resources/orders.rs" preview="An open Status filter offering All, Waiting for payment and Being packed."'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-3]{meta='title="app/Admin/OrderResource.php"'}

If the column holds an [enum](../resources/enums.md), use :rust[`enum_options`]:go[`EnumOptions`]:php[`SelectFilter::enum`] to offer its values with their labels:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-enum]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-enum]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-enum]{meta='title="app/Admin/OrderResource.php"'}

A filter with more than seven choices gets a search box. To always show one, use :rust[`searchable`]:go[`Searchable`]:php[`searchable`].

### Choosing several values

You may let your team pick more than one value using :rust[`multiple`]:go[`Multiple`]:php[`multiple`]. The table then keeps the records that match any of them:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-4]{meta='title="src/admin/resources/products.rs" preview="An open Status filter with checkboxes for Draft, Active and Archived."'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-4]{meta='title="app/Admin/ProductResource.php"'}

### Changing the placeholder

Until someone chooses a value, the filter shows **All**. You may show another text using :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-placeholder]{meta='title="src/admin/resources/products.rs" preview="A Status filter showing Any status."'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-placeholder]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-placeholder]{meta='title="app/Admin/ProductResource.php"'}

### Finding records with no value [#empty_option]

Some customers have no region. To let your team find them, use :rust[`empty_option`]:go[`EmptyOption`]:php[`emptyOption`]. The choice is called **None** unless you set :rust[`empty_option_label`]:go[`EmptyOptionLabel`]:php[`emptyOptionLabel`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-5]{meta='title="src/admin/resources/customers.rs" preview="An open Region filter offering All, No region, California, New York and Texas."'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-5]{meta='title="app/Admin/CustomerResource.php"'}

This works on a column or a relationship, as long as the filter takes one value.

### Loading the choices [#options_with]

If the choices come from your database, use :rust[`options_with`]:go[`OptionsFunc`]:php[`optionsUsing`]. The function receives the user and runs on each visit:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/options-with]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/options-with]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/options-with]{meta='title="app/Admin/OrderResource.php"'}

Use only one of :rust[`options`, `enum_options` and `options_with`]:go[`Options`, `EnumOptions` and `OptionsFunc`]:php[`options`, `SelectFilter::enum` and `optionsUsing`] on a filter.

:::warning
The choices don't limit what a user may read, because a URL can hold a value that isn't among them. Set that limit in your [resource's scope](../resources/index.md).
:::

## Filtering by a related record

You may filter by a belongs-to relationship, such as an order's customer. Pass the relationship and the field that names each record to :rust[`SelectFilter::relationship`]:go[`table.NewRelationshipSelectFilter`]:php[`SelectFilter::relationship`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-1]{meta='title="src/admin/resources/orders.rs" preview="A Customer filter showing All."'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-1]{meta='title="app/Admin/OrderResource.php"'}

The panel needs a resource for the related model. The filter offers the records that this resource shows the user, and none if they can't open its list.

The filter loads up to 50 records with the page. If there are more, your team may search the rest by typing. To search a shorter list too, use :rust[`searchable`]:go[`Searchable`]:php[`searchable`]. It loads no records at first unless you add the :rust[`preload`]:go[`Preload`]:php[`preload`] method:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-7]{meta='title="app/Admin/OrderResource.php"'}

### Choosing which records to offer

You may narrow the related records using :rust[`scope`]:go[`Scope`]:php[`queryUsing`]. In this example, the filter only offers categories that sit under another one:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-8]{meta='title="app/Admin/ProductResource.php"'}

If the URL names a record that you left out, the table shows no results.

### Changing the label of each record

If two customers share a name, you may add their email address using :rust[`option_label_with`]:go[`OptionLabelFunc`]:php[`optionLabelUsing`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-9]{meta='title="app/Admin/OrderResource.php"'}

The filter still searches the field you named, which is the customer's name here.

## Filtering by a value elsewhere [#selectfilterquery]

Sometimes you want to filter by a detail of a related record, not by the record itself. For example, you may filter orders by the country their customer lives in. Give the filter a name using :rust[`SelectFilter::query`]:go[`table.NewQuerySelectFilter`]:php[`SelectFilter::query`], then write the query in the :rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`] method:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-customer-country]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-customer-country]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-customer-country]{meta='title="app/Admin/QueryResource.php"'}

If you know the choices, pass them to :rust[`options`]:go[`Options`]:php[`options`] as usual. Here, two functions supply them. The one in :rust[`search_results_with`]:go[`SearchResultsFunc`]:php[`searchResultsUsing`] finds the choices as the user types. The one in :rust[`option_labels_with`]:go[`OptionLabelsFunc`]:php[`optionLabelsUsing`] finds the label of a value that is already chosen:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-countries]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-countries]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/countries.php#tables/filters/select-filter-countries]{meta='title="app/countries.php"'}

A search needs both functions. If the second one has no label for a value, Halogen ignores the value.

## Ternary filter [#ternary-filter]

A ternary filter asks a yes or no question. On a boolean column, **Yes** keeps the records that are true:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-3]{meta='title="src/admin/resources/products.rs" preview="An open Featured filter offering All, Yes and No."'}

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/products.go#tables/filters/ternary-filter-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/ternary-filter-3]{meta='title="app/Admin/ProductResource.php"'}

On any other column that may be empty, **Yes** keeps the records that have a value.:php[ Start this filter with `TernaryFilter::nullable`.] You may give each answer a better name using :rust[`placeholder`, `true_label` and `false_label`]:go[`Placeholder`, `TrueLabel` and `FalseLabel`]:php[`placeholder`, `trueLabel` and `falseLabel`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-1]{meta='title="src/admin/resources/orders.rs" preview="An open Shipped filter offering Shipped or not, Shipped and Not shipped yet."'}

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/orders.go#tables/filters/ternary-filter-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/ternary-filter-1]{meta='title="app/Admin/OrderResource.php"'}

### Asking about other records [#ternaryfilterquery]

If no column holds the answer, give the filter a name using :rust[`TernaryFilter::query`]:go[`table.NewQueryTernaryFilter`]:php[`TernaryFilter::query`]. Then write the query for both answers in the :rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`] method. This one asks whether a customer has ordered anything:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/customers.go#tables/filters/ternary-filter-4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/ternary-filter-4]{meta='title="app/Admin/QueryResource.php"'}

## Date filter [#date-filter]

A date filter keeps the records between two days:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/date_filter.rs#tables/filters/date-filter-1]{meta='title="src/admin/resources/orders.rs" preview="A Placed filter with empty From and To dates."'}

::include[../../go/examples/shop/docs/tables/filters/date-filter/admin/orders.go#tables/filters/date-filter-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/date-filter-1]{meta='title="app/Admin/OrderResource.php"'}

Both days are included, and your team may leave either one empty.

The calendar also lists ranges that move with today, such as **Last 7 days**, **This week** and **Before today**. The URL and a saved view keep the range by its name, as in `filter[placed_at]=last_7_days`, so they show the last seven days whenever your team opens them. A week starts on the same day as in the calendar, which your panel's [number and date format](../panels/languages.md#write-numbers-in-the-readers-locale) decides. The [HTTP API](../ai-and-api/http-api.md) and AI take the same names.

If the column holds a time, you may let your team choose the hour and minute too, using :rust[`time`]:go[`Time`]:php[`time`]. An end time of 17:30 includes that whole minute:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/date_filter.rs#tables/filters/date-filter-5]{meta='title="src/admin/resources/orders.rs" preview="A Placed filter with a date and a time for both From and To."'}

::include[../../go/examples/shop/docs/tables/filters/date-filter/admin/orders.go#tables/filters/date-filter-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/date-filter-5]{meta='title="app/Admin/OrderResource.php"'}

Days start and end in the user's time zone. To set it for the panel, use :rust[`timezone` or `timezone_with`]:go[`Timezone` or `TimezoneFunc`]:php[`timezone` or `timezoneUsing`], as described under [time zones](../panels/languages.md#time-zones).

:::rust
A `civil::DateTime` column has no time zone, so its own times are used.
:::

### Filtering by a date elsewhere [#datefilterquery]

If a related record holds the date, give the filter a name using :rust[`DateFilter::query`]:go[`table.NewQueryDateFilter`]:php[`DateFilter::query`]. Then write the query in the :rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`] method, which receives the period that the user chose. This one finds the orders of the customers who joined in that period:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/date_filter.rs#tables/filters/date-filter-customer-since]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/date-filter/admin/orders.go#tables/filters/date-filter-customer-since]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/date-filter-customer-since]{meta='title="app/Admin/QueryResource.php"'}

The period's :rust[`filter`]:go[`Filter`]:php[`filter`] method compares a column the same way that a date filter of that column does. Both ends are included, and the days are those of the user's time zone.

To write the comparison yourself, such as for bookings that overlap the period, read its two ends using :rust[`first` and `last`]:go[`First` and `Last`]:php[`first` and `last`]. An end that the user left open is :rust[`None`]:go[`nil`]:php[`null`].

## Query filter [#query-filter]

A query filter is a checkbox for a condition you write. Give it a name and a function that narrows the query:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-1]{meta='title="src/admin/resources/products.rs" preview="An unchecked Low stock checkbox in the Filters panel."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/admin/products.go#tables/filters/query-filter-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/query-filter-1]{meta='title="app/Admin/QueryResource.php"'}

To show a switch in place of the checkbox, add :rust[`toggle`]:go[`Toggle`]:php[`toggle`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-toggle]{meta='title="src/admin/resources/products.rs" preview="A Low stock switch turned off in the Filters panel."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/admin/products.go#tables/filters/query-filter-toggle]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/query-filter-toggle]{meta='title="app/Admin/QueryResource.php"'}

### Asking for several values [#schema]

If your condition needs more than a checkbox, you may give the filter a form. First, write a :rust[struct]:go[struct]:php[class] for its values:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/price-range]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/price/products.go#tables/filters/price-range]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/Filters/PriceRange.php#tables/filters/price-range]{meta='title="app/Admin/Filters/PriceRange.php"'}

Then, :rust[build the form with the `schema` method and use its values in your query]:go[pass the form to `table.NewFormQueryFilter` and use its values in your query]:php[pass the class to `FormFilter::make` with a function that returns the inputs, and use its values in your query]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-5]{meta='title="src/admin/resources/products.rs" preview="A Price filter with From and To inputs, each with a dollar sign."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/price/products.go#tables/filters/query-filter-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/query-filter-5]{meta='title="app/Admin/ProductResource.php"'}

The form checks its values like any other [form](../forms/validation.md). If one of them isn't valid, the filter does nothing.

A filter only narrows the list, so its form can't upload a file or change a field with :rust[`after_state_updated`]:go[`AfterStateUpdated`]:php[`afterStateUpdated`].

If only some users may filter by a field, use :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] on it. For everyone else, the filter ignores the field's value, even in a link. You may read more under [who may see a field](../forms/fields.md#deciding-who-may-see-or-change-a-field).

### Choosing a record in the form

Sometimes a filter needs a record and a few other values together. For example, your team may look for the large orders of one customer. Give the :rust[struct]:go[struct]:php[class] a value for the record's key:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/customer-orders]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/related/orders.go#tables/filters/customer-orders]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Filters/CustomerOrders.php#tables/filters/customer-orders]{meta='title="app/Admin/Filters/CustomerOrders.php"'}

Then add a [relationship select](../forms/relationship-select.md) to the form:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/form-relationship]{meta='title="src/admin/resources/orders.rs" preview="An Orders of a customer filter with a Customer select and a Total from input with a dollar sign."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/related/orders.go#tables/filters/form-relationship]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/form-relationship]{meta='title="app/Admin/OrderResource.php"'}

The select searches on the server as it does in any form. It offers the records that the customers' resource shows the user, and none if they can't open its list. If the URL names a record that the select doesn't offer, the filter does nothing.

You may limit or label the records with the select's own methods, such as :rust[`scope`]:go[`Scope`]:php[`queryUsing`] and :rust[`option_label_with`]:go[`OptionLabelFunc`]:php[`optionLabelUsing`]. A select in a filter can't create a record or open a table to choose from.

### Describing the active filter

By default, only the filter's label appears above the table. To show the chosen values, use :rust[`indicators_with`]:go[`IndicatorsFunc`]:php[`indicatorsUsing`]. It returns a list of labels, each made with :rust[`Indicator::new`]:go[`table.NewIndicator`]:php[`Indicator::make`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/indicators]{meta='title="src/admin/resources/products.rs" preview="The labels From $50 and Up to $200 above the table, each with a remove button."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/price/products.go#tables/filters/indicators]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/indicators]{meta='title="app/Admin/ProductResource.php"'}

Here, each price gets its own label. A label has no remove button unless you add one. Pass :rust[`removing`]:go[`Removing`]:php[`removing`] the name of the value that the button clears, so your team may clear one price and keep the other.

To clear the whole filter with one button, use :rust[`removable`]:go[`Removable`]:php[`removable`] instead:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/indicator-removable]{meta='title="src/admin/resources/products.rs" preview="One label, In the price range, with a remove button above the table."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/price/products.go#tables/filters/indicator-removable]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/indicator-removable]{meta='title="app/Admin/ProductResource.php"'}

## Setting default values

A table may open with some of its filters already on. Pass the values to the :rust[`default`]:go[`Default`]:php[`default`] method of a select filter:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/select_filter.rs#tables/filters/select-filter-6]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under an active filter reading Status: Pending, Processing."'}

::include[../../go/examples/shop/docs/tables/filters/select-filter/admin/filters.go#tables/filters/select-filter-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/select-filter-6]{meta='title="app/Admin/OrderResource.php"'}

A ternary filter takes `true` for yes or `false` for no:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/ternary_filter.rs#tables/filters/ternary-filter-default]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/ternary-filter/admin/products.go#tables/filters/ternary-filter-default]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/ternary-filter-default]{meta='title="app/Admin/ProductResource.php"'}

A date filter takes a :rust[`DateRange`]:go[`schema.DateRange`]:php[`DateRange`], such as the last seven days:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/date_filter.rs#tables/filters/date-filter-default]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/date-filter/admin/orders.go#tables/filters/date-filter-default]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/date-filter-default]{meta='title="app/Admin/OrderResource.php"'}

On a query filter, :rust[`default`]:go[`Default`]:php[`default`] takes no value and checks the box:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_filter.rs#tables/filters/query-filter-4]{meta='title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under an active To ship filter."'}

::include[../../go/examples/shop/docs/tables/filters/query-filter/admin/orders.go#tables/filters/query-filter-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/query-filter-4]{meta='title="app/Admin/QueryResource.php"'}

Defaults apply while the URL sets none of the table's filters. Your team may still clear them.

## Using a column twice

If two filters use the same column, they need different names in the URL. You may set one using :rust[`name`]:go[`Name`]:php[`name`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/mod.rs#tables/filters/name]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/admin/orders.go#tables/filters/name]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/name]{meta='title="app/Admin/OrderResource.php"'}

## Showing a filter to some users [#visible-for]

If only some users need a filter, pass a policy ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. The ability receives the user without a record. Here, only the admins who see what a product costs may look for the ones without a cost:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/mod.rs#tables/filters/visible-for]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/admin/orders.go#tables/filters/visible-for]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/visible-for]{meta='title="app/Admin/ProductResource.php"'}

Halogen checks the ability on every request. For a user who doesn't pass, the list has no such filter. A link or a saved view that sets it changes nothing, its default doesn't apply, and the API and MCP refuse it. A filter on a [column that the user can't see](columns.md#restricting-access-to-a-column) disappears without this method.

:::warning
This tidies the list, and the same records stay within reach without the filter. To keep records from a user, use the [policy and the query](../users/authorization.md).
:::

## Keeping a filter in view

If your table has many filters, use :rust[`always_visible`]:go[`AlwaysVisible`]:php[`alwaysVisible`] on the ones your team needs most. The others wait under **Add filter** until someone adds them or a link turns them on:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/mod.rs#tables/filters/always-visible]{meta='title="src/admin/resources/orders.rs" preview="The Filters panel with only a Status select and an Add filter button."'}

::include[../../go/examples/shop/docs/tables/filters/admin/orders.go#tables/filters/always-visible]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/always-visible]{meta='title="app/Admin/OrderResource.php"'}

## Changing where filters appear [#filter-layout]

By default, the filters open in a small panel under the **Filters** button. If they need more room, you may open them in a modal using :rust[`filters_layout`]:go[`FiltersLayout`]:php[`filtersLayout`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-1]{meta='title="src/admin/resources/orders.rs" preview="A Filters modal with a Status select, From and To dates under Placed, and a Shipped select."'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/filter-layout-1]{meta='title="app/Admin/OrderResource.php"'}

You may also keep them on the page, above, below or on either side of the table:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/filter-layout-2]{meta='title="app/Admin/OrderResource.php"'}

These are the layouts, each a value of :rust[`FiltersLayout`]:go[the `schema.FiltersLayout` type]:php[`FiltersLayout`]:

| Place | Rust | Go | PHP |
|---|---|---|---|
| Panel under the button | `Dropdown` | `FiltersLayoutDropdown` | `Dropdown` |
| Modal | `Modal` | `FiltersLayoutModal` | `Modal` |
| Above the table | `AboveContent`, `AboveContentCollapsible` | `FiltersLayoutAboveContent`, `FiltersLayoutAboveContentCollapsible` | `AboveContent`, `AboveContentCollapsible` |
| Below the table | `BelowContent` | `FiltersLayoutBelowContent` | `BelowContent` |
| Before the table | `BeforeContent`, `BeforeContentCollapsible` | `FiltersLayoutBeforeContent`, `FiltersLayoutBeforeContentCollapsible` | `BeforeContent`, `BeforeContentCollapsible` |
| After the table | `AfterContent`, `AfterContentCollapsible` | `FiltersLayoutAfterContent`, `FiltersLayoutAfterContentCollapsible` | `AfterContent`, `AfterContentCollapsible` |

Filters before or after the table stay in view while the page scrolls. A collapsible layout has a button that hides the filters.

When the table has little room, every layout goes back to the **Filters** button. On a phone, the button opens a sheet at the bottom of the screen.

### Putting a filter beside the search

If your team uses a filter all day, you may give it a button of its own next to the search using :rust[`promoted`]:go[`Promoted`]:php[`promoted`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/mod.rs#tables/filters/promoted]{meta='title="src/admin/resources/orders.rs" preview="A Status button between the search and the Filters button."'}

::include[../../go/examples/shop/docs/tables/filters/admin/orders.go#tables/filters/promoted]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/promoted]{meta='title="app/Admin/OrderResource.php"'}

It works at once, and the button shows the chosen value. The filter also stays under **Filters** with the others, where your team finds it when the table is narrow. If you promote every filter, the **Filters** button only appears then.

Keep it to the few filters that your team needs most, since more than three take a row of their own under the search. A layout that shows the filters on the page has no use for :rust[`promoted`]:go[`Promoted`]:php[`promoted`], so nothing changes there.

### Waiting for the Apply button

In a panel, a modal or a phone's sheet, the filters wait until the user presses **Apply**. To filter as soon as something changes, use :rust[`without_deferred_filters`]:go[`WithoutDeferredFilters`]:php[`withoutDeferredFilters`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/without-deferred-filters]{meta='title="src/admin/resources/orders.rs" preview="The Filters panel with Status and Placed and no Apply button."'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/without-deferred-filters]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/without-deferred-filters]{meta='title="app/Admin/OrderResource.php"'}

Filters that stay on the page do the opposite and work immediately. If your query is slow, you may add the button there using :rust[`defer_filters`]:go[`DeferFilters`]:php[`deferFilters`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/filter-layout-3]{meta='title="app/Admin/OrderResource.php"'}

### Arranging filters in columns

By default, filters use up to four columns when there is room. To set the number yourself, use :rust[`filters_form_columns`]:go[`FiltersFormColumns`]:php[`filtersFormColumns`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/form-columns]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/form-columns]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/form-columns]{meta='title="app/Admin/OrderResource.php"'}

You may also change the number with the width of the form, :rust[passing a `Responsive` value]:go[using `ResponsiveFiltersFormColumns`]:php[passing an array of widths]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/filter-layout-4]{meta='title="app/Admin/OrderResource.php"'}

### Changing the size

You may set the width of the panel or modal using :rust[`filters_form_width`]:go[`FiltersFormWidth`]:php[`filtersFormWidth`]. To make the filters scroll past a certain height, use :rust[`filters_form_max_height`]:go[`FiltersFormMaxHeight`]:php[`filtersFormMaxHeight`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-5]{meta='title="src/admin/resources/orders.rs" preview="A wider Filters modal with Status and Placed side by side and Shipped below them."'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/orders.go#tables/filters/filter-layout-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/filter-layout-5]{meta='title="app/Admin/OrderResource.php"'}

The height is a positive number with a unit: `px`, `rem`, `em`, `vh`, `dvh` or `svh`.

### Grouping filters

You may arrange your filters in grids and sections using :rust[`filters_form_schema`]:go[`FiltersFormSchema`]:php[`filtersFormSchema`]. Give a grid its number of columns and a section its heading. Then list the names of the filters that go inside:rust[ using the `filters` method]:go[ using the `Filters` method]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/filter_layout.rs#tables/filters/filter-layout-6]{meta='title="src/admin/resources/products.rs" preview="A Filters modal with Status beside Featured, above a Store page section holding On sale and Has a manual."'}

::include[../../go/examples/shop/docs/tables/filters/filter-layout/admin/products.go#tables/filters/filter-layout-6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/filters.php#tables/filters/filter-layout-6]{meta='title="app/Admin/ProductResource.php"'}

A section may have a :rust[`description`]:go[`Description`]:php[`description`] and its own :rust[`columns`]:go[`Columns`]:php[`columns`]. If you add :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`], your team can fold it.

Filters that you don't name come after the groups. If you name one twice or misspell it, the panel won't start.

:::go
To change the number of columns with the width, use `NewResponsiveFiltersGrid` for a grid or `ResponsiveColumns` on a section.
:::

:::php
To change the number of columns with the width, pass an array to `columns`, as you do to `filtersFormColumns`.
:::

## Available methods

These methods go on a filter:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Label | `label` | `Label` | `label` | Change the filter's name. |
| URL name | `name` | `Name` | `name` | Tell two filters on one column apart. |
| Some users | `visible_for` | `VisibleFor` | `visibleFor` | Show the filter only to the users who pass an ability. |
| In view | `always_visible` | `AlwaysVisible` | `alwaysVisible` | Keep the filter in view and move others under **Add filter**. |
| Beside the search | `promoted` | `Promoted` | `promoted` | Give the filter a button of its own. |
| Default | `default` | `Default` | `default` | Turn the filter on when the table opens. |
| Choices | `options`, `enum_options`, `options_with` | `Options`, `EnumOptions`, `OptionsFunc` | `options`, `SelectFilter::enum`, `optionsUsing` | List the choices of a select filter or load them. |
| Several values | `multiple` | `Multiple` | `multiple` | Let your team choose more than one value. |
| Placeholder | `placeholder` | `Placeholder` | `placeholder` | Change the text of the choice that clears the filter. |
| No value | `empty_option`, `empty_option_label` | `EmptyOption`, `EmptyOptionLabel` | `emptyOption`, `emptyOptionLabel` | Offer the records without a value, under a label. |
| Relationship | `SelectFilter::relationship` | `NewRelationshipSelectFilter` | `SelectFilter::relationship` | Filter by a related record. |
| Searching choices | `searchable`, `preload` | `Searchable`, `Preload` | `searchable`, `preload` | Search the choices and load the first ones with the page. |
| Record labels | `option_label_with` | `OptionLabelFunc` | `optionLabelUsing` | Write the label of each related record. |
| Your own select | `SelectFilter::query` | `NewQuerySelectFilter` | `SelectFilter::query` | Offer choices for a query you write. |
| Found choices | `search_results_with`, `option_labels_with` | `SearchResultsFunc`, `OptionLabelsFunc` | `searchResultsUsing`, `optionLabelsUsing` | Find choices as the user types and label the chosen ones. |
| Answers | `true_label`, `false_label` | `TrueLabel`, `FalseLabel` | `trueLabel`, `falseLabel` | Rename **Yes** and **No** in a ternary filter. |
| Your own question | `TernaryFilter::query` | `NewQueryTernaryFilter` | `TernaryFilter::query` | Ask a yes or no question with a query you write. |
| Time | `time` | `Time` | `time` | Add hours and minutes to a date filter. |
| Your own dates | `DateFilter::query` | `NewQueryDateFilter` | `DateFilter::query` | Filter by a date in a query you write. |
| Chosen period | `filter`, `first`, `last` | `Filter`, `First`, `Last` | `filter`, `first`, `last` | Compare a column with the period, or read its ends. |
| Ranges | `DateRange` | `schema.DateRange` | `DateRange` | Name the range that a date filter opens on. |
| Query | `scope`, `query_with` | `Scope`, `QueryFunc` | `queryUsing` | Write the query, or narrow the related records on offer. |
| Switch | `toggle` | `Toggle` | `toggle` | Show a switch in place of a checkbox. |
| Form | `schema` | `NewFormQueryFilter` | `FormFilter::make` | Give a query filter several inputs. |
| Record in a form | `Select::relationship` | `NewSelect`, `Relationship` | `Select::relationship` | Choose a related record beside the form's other inputs. |
| Active labels | `indicators_with`, `Indicator::new` | `IndicatorsFunc`, `NewIndicator` | `indicatorsUsing`, `Indicator::make` | Describe the chosen values above the table. |
| Removing a label | `removable`, `removing` | `Removable`, `Removing` | `removable`, `removing` | Add a button that clears the whole filter or one of its values. |

These methods go on the table:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Filters | `filters` | `Filters` | `filters` | Add filters to the table. |
| Layout | `filters_layout` | `FiltersLayout` | `filtersLayout` | Choose where the filters appear. |
| Apply button | `defer_filters`, `without_deferred_filters` | `DeferFilters`, `WithoutDeferredFilters` | `deferFilters`, `withoutDeferredFilters` | Wait for **Apply** or filter at once. |
| Columns | `filters_form_columns` | `FiltersFormColumns`, `ResponsiveFiltersFormColumns` | `filtersFormColumns` | Set the number of columns. |
| Size | `filters_form_width`, `filters_form_max_height` | `FiltersFormWidth`, `FiltersFormMaxHeight` | `filtersFormWidth`, `filtersFormMaxHeight` | Set the width and the height at which filters scroll. |
| Groups | `filters_form_schema`, `FiltersGrid::new`, `FiltersSection::new` | `FiltersFormSchema`, `NewFiltersGrid`, `NewResponsiveFiltersGrid`, `NewFiltersSection` | `filtersFormSchema`, `FiltersGrid::make`, `FiltersSection::make` | Arrange the filters in grids and sections. |
| Inside a group | `filters` | `Filters` | | List the filters of a grid or a section by name. |
| Section | `description`, `columns`, `collapsible` | `Description`, `Columns`, `ResponsiveColumns`, `Collapsible` | `description`, `columns`, `collapsible` | Explain a section, set its columns or let it fold. |
