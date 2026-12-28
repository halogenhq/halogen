# Lenses

Give your team a second list of the same records, with its own URL, columns and query.

## Introduction

A lens is another list of the same records, with its own columns and query. For example, the Products list shows the whole catalog, while a **To restock** lens shows the active products that are running out, lowest stock first.

The policy is the same on both lists. If your team needs the same columns with one more condition, a [tab](../tables/tabs-and-saved-views.md) or a [filter](../tables/filters.md) on the main list may be enough.

## Adding a lens

Return the lenses from the `lenses` method of your resource. Each one needs a name and a table with at least one column. This one also has a query:

```rs title="src/admin/resources/products.rs" preview="The To restock list, with the products under ten units and the lowest stock first."
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::{Icon, Lens};
use laravel::db::Builder;

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    /// The active products below 10 units, the next to restock.
    fn lenses() -> Vec<Lens<Product>> {
        vec![
            Lens::new("low-stock")
                .label("To restock")
                .icon(Icon::PackageMinus)
                .table(|table| {
                    table
                        .columns((
                            TextColumn::new(Product::name)
                                .description(Product::sku)
                                .searchable(),
                            TextColumn::relationship(
                                Product::category,
                                Category::name,
                            )
                            .label("Category"),
                            TextColumn::new(Product::stock).numeric(0).sortable(),
                        ))
                        .default_sort(Product::stock, SortDirection::Asc)
                })
                .scope(|query: Builder<Product>| {
                    query
                        .filter(Product::status.eq(ProductStatus::Active))
                        .filter(Product::stock.lt(10))
                }),
        ]
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::stock).required().min_value(0),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

Links to the main list and its lenses appear beside the table, in the order you return them.

### Naming the lens

The name you pass to `Lens::new` is part of the address. This lens is at `/admin/products/lenses/low-stock`. Write the name in kebab case, and use each name once per resource. It can't be the name of a tab on the main list, or a word that a record's address already uses, such as `edit` or `create`. 

By default, the label comes from the name. You may set another using the `label` method, and add an icon using `icon`.

### Choosing the records

By default, a lens lists every record that the main list can. To keep only some of them, use the `scope` method. The query you receive already follows the [resource's scope](../users/authorization.md), and your conditions add to it. If the list depends on who is reading it, use `query_with`, whose function also receives the user. If you use both, both apply.

Tabs, summaries, selected rows and [exports](exporting.md) on this page follow the query too.

### Building the table

The lens has its own `table`, which accepts the same columns, filters, tabs and groups as a resource's table. You can't make it `reorderable`, because it only shows some of the records in that order.

You may set the starting order using `default_sort`. If you hide a column from some users with `visible_for` on the main table, do it here too. The lens doesn't copy that rule.

The widgets of the main list don't appear on a lens.

## Opening a record from a lens

A product opens at its usual address, `/admin/products/{slug}`, with the resource's form. Once its stock reaches ten, or it isn't active, it leaves this lens but stays in the main list.

## Testing a lens

A good test has a record on each side of the limit:

```rs title="tests/products.rs"
use app::admin::resources::CategoryResource;
use app::models::{Product, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use resources_data::lenses::list_low_stock::ProductResource;

/// The shop's panel with the page's catalog. A test of the app's own panel leaves out
/// `app = ..`, and `#[laravel::test]` serves its app.
fn with_low_stock() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_low_stock)]
async fn the_low_stock_lens_lists_the_products_to_restock(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let low = create!(Product::factory() { stock: 9 }).await?;
    let enough = create!(Product::factory() { stock: 10 }).await?;

    app.halogen()
        .lens("low-stock")
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&low.slug])
        .assert_can_not_see_table_records([&enough.slug]);
    Ok(())
}
```

## Available methods

These methods define a lens and add it to its resource.

| Option | Method | Does |
|---|---|---|
| Registration | `lenses` | Add lenses to a resource in order. |
| Name | `Lens::new` | Create a lens and set the end of its URL. |
| Label | `label` | Change the text of the link and the heading. |
| Icon | `icon` | Add an icon to the link. |
| Table | `table` | Choose the columns, filters and order. |
| Query | `scope`, `query_with` | Choose the records. |
