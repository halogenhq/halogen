# Filters

Narrow a table by a choice, a date, a yes or no question or a condition you write.

## Introduction

Filters let your team narrow a [table](index.md) without typing a search. Pass them to the `filters` method, in the order you want them to appear:

```rs title="src/admin/resources/orders.rs" preview="The open Filters panel over a list of orders, with a Status select on All, empty From and To dates under Placed, and an Apply button."
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, SelectFilter, Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)]).filters((
            SelectFilter::new(Order::status).enum_options(),
            DateFilter::new(Order::placed_at).label("Placed"),
        ))
    }
}
```

By default, Halogen names each filter after its column. You may choose another name using `label`, as the date filter does.

Each active filter appears above the table as a chip. Your team may click a chip to change its filter, or remove it with the button at its end. **Add filter** after the last chip turns on another one. These changes apply at once.

The filters are part of the URL, so your team may share a filtered table as a link. If a link holds a filter that Halogen can't read, the table opens without it and names it in a notice.

If a policy hides a column from a user, its filters are hidden too.

This page covers four kinds of filters. There is also a [query builder](query-builder.md) for rules that your team combines, and a filter for [deleted records](../resources/deleting-records.md).

## Select filter

A select filter keeps the records with the chosen value. Pass the choices to the `options` method:

```rs title="src/admin/resources/orders.rs" preview="An open Status filter offering All, Waiting for payment and Being packed."
SelectFilter::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Being packed"),
]),
```

If the column holds an [enum](../resources/enums.md), use `enum_options` to offer its values with their labels:

```rs title="src/admin/resources/orders.rs"
SelectFilter::new(Order::status).enum_options(),
```

A filter with more than seven choices gets a search box. To always show one, use `searchable`.

### Choosing several values

You may let your team pick more than one value using `multiple`. The table then keeps the records that match any of them:

```rs title="src/admin/resources/products.rs" preview="An open Status filter with checkboxes for Draft, Active and Archived."
SelectFilter::new(Product::status).enum_options().multiple(),
```

### Changing the placeholder

Until someone chooses a value, the filter shows **All**. You may show another text using `placeholder`:

```rs title="src/admin/resources/products.rs" preview="A Status filter showing Any status."
SelectFilter::new(Product::status)
    .enum_options()
    .placeholder("Any status"),
```

### Finding records with no value

Some customers have no region. To let your team find them, use `empty_option`. The choice is called **None** unless you set `empty_option_label`:

```rs title="src/admin/resources/customers.rs" preview="An open Region filter offering All, No region, California, New York and Texas."
SelectFilter::new(Customer::region)
    .options([("CA", "California"), ("NY", "New York"), ("TX", "Texas")])
    .empty_option()
    .empty_option_label("No region"),
```

This works on a column or a relationship, as long as the filter takes one value.

### Loading the choices

If the choices come from your database, use `options_with`. The function receives the user and runs on each visit:

```rs title="src/admin/resources/orders.rs"
SelectFilter::new(Order::shipping_country).options_with(
    |_user: User| async move {
        let countries: Vec<String> = Order::query()
            .distinct()
            .order_by(Order::shipping_country)
            .pluck(Order::shipping_country)
            .await?;
        Ok(countries
            .into_iter()
            .map(|country| (country.clone(), country))
            .collect::<Vec<_>>())
    },
),
```

Use only one of `options`, `enum_options` and `options_with` on a filter.

:::warning
The choices don't limit what a user may read, because a URL can hold a value that isn't among them. Set that limit in your [resource's scope](../resources/index.md).
:::

## Filtering by a related record

You may filter by a belongs-to relationship, such as an order's customer. Pass the relationship and the field that names each record to `SelectFilter::relationship`:

```rs title="src/admin/resources/orders.rs" preview="A Customer filter showing All."
SelectFilter::relationship(Order::customer, Customer::name),
```

The panel needs a resource for the related model. The filter offers the records that this resource shows the user, and none if they can't open its list.

The filter loads up to 50 records with the page. If there are more, your team may search the rest by typing. To search a shorter list too, use `searchable`. It loads no records at first unless you add the `preload` method:

```rs title="src/admin/resources/orders.rs"
SelectFilter::relationship(Order::customer, Customer::name)
    .searchable()
    .preload(),
```

### Choosing which records to offer

You may narrow the related records using `scope`. In this example, the filter only offers categories that sit under another one:

```rs title="src/admin/resources/products.rs"
SelectFilter::relationship(Product::category, Category::name)
    .scope(|query| query.filter(Category::parent_id.is_not_null())),
```

If the URL names a record that you left out, the table shows no results.

### Changing the label of each record

If two customers share a name, you may add their email address using `option_label_with`:

```rs title="src/admin/resources/orders.rs"
SelectFilter::relationship(Order::customer, Customer::name)
    .option_label_with(|customer: &Customer| {
        format!("{} ({})", customer.name, customer.email)
    }),
```

The filter still searches the field you named, which is the customer's name here.

## Filtering by a value elsewhere

Sometimes you want to filter by a detail of a related record, not by the record itself. For example, you may filter orders by the country their customer lives in. Give the filter a name using `SelectFilter::query`, then write the query in the `query_with` method:

```rs title="src/admin/resources/orders.rs"
SelectFilter::query("customer_country")
    .label("Customer’s country")
    .multiple()
    .search_results_with(countries_matching)
    .option_labels_with(country_labels)
    .query_with(
        |query: Builder<Order>, _user: &User, countries: &[String]| {
            let customers = Customer::query()
                .filter(Customer::country.is_in(countries.to_vec()))
                .select_column(Customer::id);
            query.filter(Order::customer_id.is_in(customers))
        },
    ),
```

If you know the choices, pass them to `options` as usual. Here, two functions supply them. The one in `search_results_with` finds the choices as the user types. The one in `option_labels_with` finds the label of a value that is already chosen:

```rs title="src/admin/resources/orders.rs"
/// The first 50 countries that customers live in whose name holds `search`.
async fn countries_matching(
    search: String,
) -> laravel::Result<Vec<(String, String)>> {
    let countries: Vec<String> = Customer::query()
        .filter(Customer::country.contains(&search))
        .distinct()
        .order_by(Customer::country)
        .limit(50)
        .pluck(Customer::country)
        .await?;
    Ok(countries
        .into_iter()
        .map(|country| (country.clone(), country))
        .collect())
}

/// The countries of `countries` that a customer lives in.
async fn country_labels(
    countries: Vec<String>,
) -> laravel::Result<Vec<(String, String)>> {
    let known: Vec<String> = Customer::query()
        .filter(Customer::country.is_in(countries))
        .distinct()
        .pluck(Customer::country)
        .await?;
    Ok(known
        .into_iter()
        .map(|country| (country.clone(), country))
        .collect())
}
```

A search needs both functions. If the second one has no label for a value, Halogen ignores the value.

## Ternary filter

A ternary filter asks a yes or no question. On a boolean column, **Yes** keeps the records that are true:

```rs title="src/admin/resources/products.rs" preview="An open Featured filter offering All, Yes and No."
TernaryFilter::new(Product::featured),
```

On any other column that may be empty, **Yes** keeps the records that have a value. You may give each answer a better name using `placeholder`, `true_label` and `false_label`:

```rs title="src/admin/resources/orders.rs" preview="An open Shipped filter offering Shipped or not, Shipped and Not shipped yet."
TernaryFilter::new(Order::shipped_at)
    .label("Shipped")
    .placeholder("Shipped or not")
    .true_label("Shipped")
    .false_label("Not shipped yet"),
```

### Asking about other records

If no column holds the answer, give the filter a name using `TernaryFilter::query`. Then write the query for both answers in the `query_with` method. This one asks whether a customer has ordered anything:

```rs title="src/admin/resources/customers.rs"
TernaryFilter::query("has_orders")
    .label("Has ordered")
    .query_with(|query: Builder<Customer>, _user: &User, value| {
        if value {
            query.has(Customer::orders)
        } else {
            query.doesnt_have(Customer::orders)
        }
    }),
```

## Date filter

A date filter keeps the records between two days:

```rs title="src/admin/resources/orders.rs" preview="A Placed filter with empty From and To dates."
DateFilter::new(Order::placed_at).label("Placed"),
```

Both days are included, and your team may leave either one empty.

The calendar also lists ranges that move with today, such as **Last 7 days**, **This week** and **Before today**. The URL and a saved view keep the range by its name, as in `filter[placed_at]=last_7_days`, so they show the last seven days whenever your team opens them. A week starts on the same day as in the calendar, which your panel's [number and date format](../panels/languages.md#write-numbers-in-the-readers-locale) decides. The [HTTP API](../ai-and-api/http-api.md) and AI take the same names.

If the column holds a time, you may let your team choose the hour and minute too, using `time`. An end time of 17:30 includes that whole minute:

```rs title="src/admin/resources/orders.rs" preview="A Placed filter with a date and a time for both From and To."
DateFilter::new(Order::placed_at).label("Placed").time(),
```

Days start and end in the user's time zone. To set it for the panel, use `timezone` or `timezone_with`, as described under [time zones](../panels/languages.md#time-zones).

A `civil::DateTime` column has no time zone, so its own times are used.

## Query filter

A query filter is a checkbox for a condition you write. Give it a name and a function that narrows the query:

```rs title="src/admin/resources/products.rs" preview="An unchecked Low stock checkbox in the Filters panel."
QueryFilter::new("low_stock")
    .label("Low stock")
    .scope(|query: Builder<Product>| query.filter(Product::stock.lt(10))),
```

To show a switch in place of the checkbox, add `toggle`:

```rs title="src/admin/resources/products.rs" preview="A Low stock switch turned off in the Filters panel."
QueryFilter::new("low_stock")
    .label("Low stock")
    .toggle()
    .scope(|query: Builder<Product>| query.filter(Product::stock.lt(10))),
```

### Asking for several values

If your condition needs more than a checkbox, you may give the filter a form. First, write a struct for its values:

```rs title="src/admin/resources/products.rs"
#[derive(Input, Serialize, Deserialize)]
pub struct PriceRange {
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
}
```

Then, build the form with the `schema` method and use its values in your query:

```rs title="src/admin/resources/products.rs" preview="A Price filter with From and To inputs, each with a dollar sign."
pub fn price() -> QueryFilter<Product, PriceRange> {
    QueryFilter::new("price")
        .label("Price")
        .schema(|form: Form<PriceRange>| {
            form.columns(2).components((
                TextInput::new(PriceRange::min).label("From").prefix("$"),
                TextInput::new(PriceRange::max).label("To").prefix("$"),
            ))
        })
        .query_with(
            |query: Builder<Product>, _user: &User, range: &PriceRange| {
                query
                    .when_some(range.min.clone(), |query, min| {
                        query.filter(Product::price.ge(min))
                    })
                    .when_some(range.max.clone(), |query, max| {
                        query.filter(Product::price.le(max))
                    })
            },
        )
}
```

The form checks its values like any other [form](../forms/validation.md). If one of them isn't valid, the filter does nothing.

A filter only narrows the list, so its form can't upload a file or change a field with `after_state_updated`.

If only some users may filter by a field, use `visible_for` on it. For everyone else, the filter ignores the field's value, even in a link. You may read more under [who may see a field](../forms/fields.md#deciding-who-may-see-or-change-a-field).

### Choosing a record in the form

Sometimes a filter needs a record and a few other values together. For example, your team may look for the large orders of one customer. Give the struct a value for the record's key:

```rs title="src/admin/resources/orders.rs"
#[derive(Input, Serialize, Deserialize)]
pub struct CustomerOrders {
    pub customer_id: Option<i64>,
    pub min_total: Option<Decimal>,
}
```

Then add a [relationship select](../forms/relationship-select.md) to the form:

```rs title="src/admin/resources/orders.rs" preview="An Orders of a customer filter with a Customer select and a Total from input with a dollar sign."
QueryFilter::new("orders_of")
    .label("Orders of a customer")
    .schema(|form: Form<CustomerOrders>| {
        form.columns(2).components((
            Select::relationship(CustomerOrders::customer_id, Customer::name)
                .label("Customer"),
            TextInput::new(CustomerOrders::min_total)
                .label("Total from")
                .prefix("$"),
        ))
    })
    .query_with(
        |query: Builder<Order>, _user: &User, orders: &CustomerOrders| {
            query
                .when_some(orders.customer_id, |query, customer| {
                    query.filter(Order::customer_id.eq(customer))
                })
                .when_some(orders.min_total.clone(), |query, total| {
                    query.filter(Order::total.ge(total))
                })
        },
    ),
```

The select searches on the server as it does in any form. It offers the records that the customers' resource shows the user, and none if they can't open its list. If the URL names a record that the select doesn't offer, the filter does nothing.

You may limit or label the records with the select's own methods, such as `scope` and `option_label_with`. A select in a filter can't create a record or open a table to choose from.

### Describing the active filter

By default, only the filter's label appears above the table. To show the chosen values, use `indicators_with`. It returns a list of labels, each made with `Indicator::new`:

```rs title="src/admin/resources/products.rs" preview="The labels From $50 and Up to $200 above the table, each with a remove button."
price().indicators_with(|range: &PriceRange| {
    let mut chips = Vec::new();
    if let Some(min) = &range.min {
        chips.push(
            Indicator::new(format!("From ${min}")).removing(PriceRange::min),
        );
    }
    if let Some(max) = &range.max {
        chips.push(
            Indicator::new(format!("Up to ${max}")).removing(PriceRange::max),
        );
    }
    chips
}),
```

Here, each price gets its own label. A label has no remove button unless you add one. Pass `removing` the name of the value that the button clears, so your team may clear one price and keep the other.

To clear the whole filter with one button, use `removable` instead:

```rs title="src/admin/resources/products.rs" preview="One label, In the price range, with a remove button above the table."
price().indicators_with(|_range: &PriceRange| {
    vec![Indicator::new("In the price range").removable()]
}),
```

## Setting default values

A table may open with some of its filters already on. Pass the values to the `default` method of a select filter:

```rs title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under an active filter reading Status: Pending, Processing."
SelectFilter::new(Order::status)
    .enum_options()
    .multiple()
    .default([OrderStatus::Pending, OrderStatus::Processing]),
```

A ternary filter takes `true` for yes or `false` for no:

```rs title="src/admin/resources/products.rs"
TernaryFilter::new(Product::featured).default(true),
```

A date filter takes a `DateRange`, such as the last seven days:

```rs title="src/admin/resources/orders.rs"
DateFilter::new(Order::placed_at)
    .label("Placed")
    .default(DateRange::Last7Days),
```

On a query filter, `default` takes no value and checks the box:

```rs title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under an active To ship filter."
QueryFilter::new("open").label("To ship").default().scope(
    |query: Builder<Order>| {
        query.filter(
            Order::status
                .is_in([OrderStatus::Pending, OrderStatus::Processing]),
        )
    },
),
```

Defaults apply while the URL sets none of the table's filters. Your team may still clear them.

## Using a column twice

If two filters use the same column, they need different names in the URL. You may set one using `name`:

```rs title="src/admin/resources/orders.rs"
table.columns([TextColumn::new(Order::number)]).filters((
    TernaryFilter::new(Order::shipped_at)
        .name("shipped")
        .label("Shipped"),
    DateFilter::new(Order::shipped_at).label("Shipped on"),
))
```

## Keeping a filter in view

If your table has many filters, use `always_visible` on the ones your team needs most. The others wait under **Add filter** until someone adds them or a link turns them on:

```rs title="src/admin/resources/orders.rs" preview="The Filters panel with only a Status select and an Add filter button."
table.columns([TextColumn::new(Order::number)]).filters((
    SelectFilter::new(Order::status)
        .enum_options()
        .always_visible(),
    DateFilter::new(Order::placed_at).label("Placed"),
    TernaryFilter::new(Order::shipped_at).label("Shipped"),
))
```

## Changing where filters appear

By default, the filters open in a small panel under the **Filters** button. If they need more room, you may open them in a modal using `filters_layout`:

```rs title="src/admin/resources/orders.rs" preview="A Filters modal with a Status select, From and To dates under Placed, and a Shipped select."
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
        TernaryFilter::new(Order::shipped_at).label("Shipped"),
    ))
    .filters_layout(FiltersLayout::Modal)
```

You may also keep them on the page, above, below or on either side of the table:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
        TernaryFilter::new(Order::shipped_at).label("Shipped"),
    ))
    .filters_layout(FiltersLayout::BeforeContentCollapsible)
```

These are the layouts, each a value of `FiltersLayout`:

| Place | In code |
|---|---|
| Panel under the button | `Dropdown` |
| Modal | `Modal` |
| Above the table | `AboveContent`, `AboveContentCollapsible` |
| Below the table | `BelowContent` |
| Before the table | `BeforeContent`, `BeforeContentCollapsible` |
| After the table | `AfterContent`, `AfterContentCollapsible` |

Filters before or after the table stay in view while the page scrolls. A collapsible layout has a button that hides the filters.

When the table has little room, every layout goes back to the **Filters** button. On a phone, the button opens a sheet at the bottom of the screen.

### Putting a filter beside the search

If your team uses a filter all day, you may give it a button of its own next to the search using `promoted`:

```rs title="src/admin/resources/orders.rs" preview="A Status button between the search and the Filters button."
table.columns([TextColumn::new(Order::number)]).filters((
    SelectFilter::new(Order::status).enum_options().promoted(),
    DateFilter::new(Order::placed_at).label("Placed"),
    TernaryFilter::new(Order::shipped_at).label("Shipped"),
))
```

It works at once, and the button shows the chosen value. The filter also stays under **Filters** with the others, where your team finds it when the table is narrow. If you promote every filter, the **Filters** button only appears then.

Keep it to the few filters that your team needs most, since more than three take a row of their own under the search. A layout that shows the filters on the page has no use for `promoted`, so nothing changes there.

### Waiting for the Apply button

In a panel, a modal or a phone's sheet, the filters wait until the user presses **Apply**. To filter as soon as something changes, use `without_deferred_filters`:

```rs title="src/admin/resources/orders.rs" preview="The Filters panel with Status and Placed and no Apply button."
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
    ))
    .without_deferred_filters()
```

Filters that stay on the page do the opposite and work immediately. If your query is slow, you may add the button there using `defer_filters`:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
        TernaryFilter::new(Order::shipped_at).label("Shipped"),
    ))
    .filters_layout(FiltersLayout::AboveContent)
    .defer_filters()
```

### Arranging filters in columns

By default, filters use up to four columns when there is room. To set the number yourself, use `filters_form_columns`:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
        TernaryFilter::new(Order::shipped_at).label("Shipped"),
    ))
    .filters_layout(FiltersLayout::AboveContent)
    .filters_form_columns(3)
```

You may also change the number with the width of the form, passing a `Responsive` value:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
        TernaryFilter::new(Order::shipped_at).label("Shipped"),
    ))
    .filters_layout(FiltersLayout::AboveContent)
    .filters_form_columns(
        Responsive::new(1)
            .from(ContainerSize::Sm, 2)
            .from(ContainerSize::Lg, 3),
    )
```

### Changing the size

You may set the width of the panel or modal using `filters_form_width`. To make the filters scroll past a certain height, use `filters_form_max_height`:

```rs title="src/admin/resources/orders.rs" preview="A wider Filters modal with Status and Placed side by side and Shipped below them."
table
    .columns([TextColumn::new(Order::number)])
    .filters((
        SelectFilter::new(Order::status).enum_options(),
        DateFilter::new(Order::placed_at).label("Placed"),
        TernaryFilter::new(Order::shipped_at).label("Shipped"),
    ))
    .filters_layout(FiltersLayout::Modal)
    .filters_form_width(Width::ThreeExtraLarge)
    .filters_form_max_height("70vh")
```

The height is a positive number with a unit: `px`, `rem`, `em`, `vh`, `dvh` or `svh`.

### Grouping filters

You may arrange your filters in grids and sections using `filters_form_schema`. Give a grid its number of columns and a section its heading. Then list the names of the filters that go inside using the `filters` method:

```rs title="src/admin/resources/products.rs" preview="A Filters modal with Status beside Featured, above a Store page section holding On sale and Has a manual."
table
    .columns([TextColumn::new(Product::name)])
    .filters((
        SelectFilter::new(Product::status).enum_options(),
        TernaryFilter::new(Product::featured),
        TernaryFilter::new(Product::sale_price).label("On sale"),
        TernaryFilter::new(Product::manual).label("Has a manual"),
    ))
    .filters_layout(FiltersLayout::Modal)
    .filters_form_schema((
        FiltersGrid::new(2).filters(["status", "featured"]),
        FiltersSection::new("Store page")
            .description("What customers see beside the photos.")
            .columns(2)
            .collapsible()
            .filters(["sale_price", "manual"]),
    ))
```

A section may have a `description` and its own `columns`. If you add `collapsible`, your team can fold it.

Filters that you don't name come after the groups. If you name one twice or misspell it, the panel won't start.

## Available methods

These methods go on a filter:

| Option | Method | Does |
|---|---|---|
| Label | `label` | Change the filter's name. |
| URL name | `name` | Tell two filters on one column apart. |
| In view | `always_visible` | Keep the filter in view and move others under **Add filter**. |
| Beside the search | `promoted` | Give the filter a button of its own. |
| Default | `default` | Turn the filter on when the table opens. |
| Choices | `options`, `enum_options`, `options_with` | List the choices of a select filter or load them. |
| Several values | `multiple` | Let your team choose more than one value. |
| Placeholder | `placeholder` | Change the text of the choice that clears the filter. |
| No value | `empty_option`, `empty_option_label` | Offer the records without a value, under a label. |
| Relationship | `SelectFilter::relationship` | Filter by a related record. |
| Searching choices | `searchable`, `preload` | Search the choices and load the first ones with the page. |
| Record labels | `option_label_with` | Write the label of each related record. |
| Your own select | `SelectFilter::query` | Offer choices for a query you write. |
| Found choices | `search_results_with`, `option_labels_with` | Find choices as the user types and label the chosen ones. |
| Answers | `true_label`, `false_label` | Rename **Yes** and **No** in a ternary filter. |
| Your own question | `TernaryFilter::query` | Ask a yes or no question with a query you write. |
| Time | `time` | Add hours and minutes to a date filter. |
| Ranges | `DateRange` | Name the range that a date filter opens on. |
| Query | `scope`, `query_with` | Write the query, or narrow the related records on offer. |
| Switch | `toggle` | Show a switch in place of a checkbox. |
| Form | `schema` | Give a query filter several inputs. |
| Record in a form | `Select::relationship` | Choose a related record beside the form's other inputs. |
| Active labels | `indicators_with`, `Indicator::new` | Describe the chosen values above the table. |
| Removing a label | `removable`, `removing` | Add a button that clears the whole filter or one of its values. |

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Filters | `filters` | Add filters to the table. |
| Layout | `filters_layout` | Choose where the filters appear. |
| Apply button | `defer_filters`, `without_deferred_filters` | Wait for **Apply** or filter at once. |
| Columns | `filters_form_columns` | Set the number of columns. |
| Size | `filters_form_width`, `filters_form_max_height` | Set the width and the height at which filters scroll. |
| Groups | `filters_form_schema`, `FiltersGrid::new`, `FiltersSection::new` | Arrange the filters in grids and sections. |
| Inside a group | `filters` | List the filters of a grid or a section by name. |
| Section | `description`, `columns`, `collapsible` | Explain a section, set its columns or let it fold. |
