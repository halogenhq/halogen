# Relationship Select

Let your team choose related records, create one without leaving the form or pick one from a tree.

## Introduction

A relationship select lets your team choose a record of another model, such as the customer of an order. Pass the foreign key and the column to show as the label to `Select::relationship`:

```rs title="src/admin/resources/orders.rs" preview="An open Customer select offering Ethan Carter, who is chosen, Hugo Fontaine and Poppy Turner."
use halogen::form::{Form, Select};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([Select::relationship(Order::customer_id, Customer::name)
            .label("Customer")
            .required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

Your team sees the customers' names, and the key of the chosen one is saved in `customer_id`.

The options load when someone opens the list. As they type, Halogen searches the records on the server. The list loads 50 records at a time, and more as someone scrolls to its end.

By default, a search reads every related record. If there are many and your database is PostgreSQL, let the table of the related resource search the same column by [trigrams](../tables/searching.md#trigram), and create the trigram index of that column. The select then reads the same index.

For options that aren't records, use a plain [select](select.md). Both have the same methods for the [placeholder and messages](select.md#customizing-the-empty-state), the [search delay](select.md#changing-the-search-delay) and the [icons and text beside the field](select.md#adding-text-or-an-icon-beside-the-field).

### Which records appear

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start.

The select offers the records that this resource lets the user list. It follows the resource's query and its `view_any` [policy](../users/policies.md). When the form is saved, the server checks that the chosen record is one of them. A record that was already chosen may stay, even if the user can't list it.

## Setting a default record

You may choose a record in advance on the create page by passing its key to the `default` method:

```rs title="src/admin/resources/products.rs" preview="A Category select on a create page, with Audio chosen in advance."
// The key of Audio, which most of the shop's products belong to.
Select::relationship(Product::category_id, Category::name)
    .label("Category")
    .required()
    .default(1),
```

If the default depends on who is creating the record, pass a function that returns the key to `default_with`, as you would for any [select](select.md#setting-a-default-option).

## Many-to-many relationships

To choose several records through a join table, use `Select::belongs_to_many`. In this example, a product has many tags:

```rs title="src/admin/resources/products.rs" preview="A Tags select holding Wireless, Noise cancelling, Bestseller and Travel, open on the list of six tags."
Select::belongs_to_many(Product::tags, Tag::name),
```

When the form is saved, Halogen adds and removes rows in the join table to match the choice. It does this in the same transaction as the record, so a failure undoes both.

For a short list of records, you may show them all as a [checkbox list](checkbox-list.md#choosing-related-records) instead. To let your team fill in columns of each join row, use a [repeater](repeater.md#editing-a-join-table).

### Limiting the number of records

You may set how many records your team must choose using `min_items`, and how many they may choose using `max_items`:

```rs title="src/admin/resources/products.rs"
Select::belongs_to_many(Product::tags, Tag::name)
    .min_items(1)
    .max_items(10),
```

If nothing is chosen, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

By default, a request may hold 500 keys. You may [change this limit](select.md#limiting-the-size-of-a-request) as you would for any select.

### Saving values to the join table

Your join table may have columns of its own. If the form should always write the same values to them, use the `pivot_data` method. Here, every tag that the form saves is marked as curated:

```rs title="src/admin/resources/products.rs"
Select::belongs_to_many(Product::tags, Tag::name)
    .preload()
    .create_option_form()
    .pivot_data(joined!(ProductTag { curated: true })),
```

Halogen writes these values to the rows it adds and to the rows it keeps.

## Limiting the records

You may offer only some of the records using the `scope` method. Your function receives the query. If the choice depends on the user, use `query_with`, whose function also receives the user. If you use both, both apply. In this example, staff who take phone orders can only choose customers in Canada:

```rs title="src/admin/resources/orders.rs"
// The phone line serves Canada, so its orders go to Canadian customers.
Select::relationship(Order::customer_id, Customer::name)
    .required()
    .scope(|query| query.filter(Customer::country.eq("Canada"))),
```

The same query applies when the form is saved, so the server refuses any other record.

By default, the records are in the order of the label's column. If your query orders them, the list follows that order.

### Leaving out the record being edited

Some models relate to themselves, such as a category with a parent category. A record shouldn't be its own parent, so you may leave it out using the `ignore_record` method:

```rs title="src/admin/resources/categories.rs"
Select::tree(Category::parent_id, Category::name, Category::parent_id)
    .label("Parent")
    .ignore_record(),
```

This example shows the categories as a [tree](#tree-selects). In a tree, the method also leaves out every record below the one being edited.

## Searching other columns

By default, the search looks in the column that you show as the label. You may search other columns using the `searchable_columns` method:

```rs title="src/admin/resources/orders.rs"
Select::relationship(Order::customer_id, Customer::name)
    .required()
    .searchable_columns([Customer::name, Customer::email]),
```

These columns replace the label's, so add that one to the list if your team should still search by it. To search columns of different types, call the method once for each type.

## Customizing the options

### Changing the label

If one column can't tell two records apart, you may build the label yourself using the `option_label_with` method:

```rs title="src/admin/resources/orders.rs" preview="An open Customer select with each customer’s email in brackets after the name."
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required()
    .option_label_with(|customer: &Customer| {
        format!("{} ({})", customer.name, customer.email)
    }),
```

This only changes the label. The search and the order still use the column that you chose.

### Adding descriptions

You may show a line of text under each label using the `option_description_with` method:

```rs title="src/admin/resources/orders.rs" preview="An open Customer select with each customer’s email under the name."
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required()
    .option_description_with(|customer: &Customer| {
        Some(customer.email.clone())
    }),
```

Return `None` for a record that has nothing to show.

### Adding images

You may show an image before each label using the `option_image_with` method. Your function returns the URL of the image:

```rs title="src/admin/resources/products.rs" preview="An open Category select with a small round picture before each category."
Select::relationship(Product::category_id, Category::name)
    .label("Category")
    .required()
    .option_image_with(|category: &Category| {
        category
            .image
            .as_ref()
            .map(|path| format!("/storage/{path}"))
    }),
```

Return `None` for a record without an image.

## Loading the options

By default, the options load when someone opens the list. You may load them with the page instead using the `preload` method:

```rs title="src/admin/resources/orders.rs"
Select::relationship(Order::customer_id, Customer::name)
    .required()
    .preload(),
```

The list then opens without a wait, but the page makes one more request each time someone opens it.

The list holds 50 records at a time. You may change this number using the `options_limit` method:

```rs title="src/admin/resources/orders.rs"
Select::relationship(Order::customer_id, Customer::name)
    .required()
    .options_limit(20),
```

## Creating a record from the select

Your team may need a record that doesn't exist yet. You may let them create it without leaving the form using the `create_option_form` method:

```rs title="src/admin/resources/products.rs"
Select::belongs_to_many(Product::tags, Tag::name).create_option_form(),
```

When someone types a name in the list, the last option offers to create a record with it. A window opens with the form of the related resource, and the name is filled in already. Once the record is saved, the select chooses it.

The record is created as it would be on the related resource's own page, with the same policy, validation and [hooks](../resources/lifecycle-hooks.md). The option only appears for users who may list the related records and create one.

### Using a shorter form

The full form may be more than your team needs at that moment. You may ask for fewer fields using the `create_option_form_with` method:

```rs title="src/admin/resources/orders.rs"
// A caller gives a name, an email and a country, and the phone comes later.
Select::relationship(Order::customer_id, Customer::name)
    .required()
    .create_option_form_with(|form: Form<Customer>| {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }),
```

Each field must also be in the related resource's own form, or the panel doesn't start.

Include every field that a new record needs. Halogen doesn't check this when the panel starts, so your team only sees the error when they save the form.

### Editing the chosen record

You may also let your team correct the chosen record using the `edit_option_form` method. It adds a pencil button inside the field:

```rs title="src/admin/resources/orders.rs" preview="An order’s Edit page with a pencil button inside the Customer select, where Ethan Carter is chosen."
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required()
    .create_option_form()
    .edit_option_form(),
```

The button opens the form of the related resource. Saving it works as it does on that resource's own edit page, with the same validation and hooks. The label in the select then changes to match.

The button appears for users who may list the related records. To open the form and save it, they must also be allowed to update the chosen record.

A select of several records can't have this button. The code doesn't compile.

### Where a select may open a form

A select may create and edit its options in:

- the form of a resource or a [relation manager](../resources/managing-relationships.md)
- an item of a [repeater](repeater.md) or a [builder](builder.md), and the fields of a [related record](sections.md#edit-one-related-record)
- the modal of a resource's or a relation manager's [action](../actions/modals.md#collecting-input)

The select that opened the window chooses the record, so a new speaker lands in the item that asked for one. In a modal, the user must be allowed to run the action too.

The panel doesn't start if you use these methods in a filter, a page or a dashboard, or in the options of an export or an import.

## Choosing a record from a table

A name isn't always enough to find the right record. You may let your team choose from the table of the related resource using the `table_select` method:

```rs title="src/admin/resources/orders.rs" preview="An order’s Edit page with a table button inside the Customer select, where Ethan Carter is chosen."
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required()
    .table_select::<CustomerResource>(),
```

Pass the related resource as the type. The button opens the table in a window, with its columns, search, sorting, filters and tabs. The table only lists the records that the select offers, and it leaves out the resource's actions. The button only appears for users who may list those records.

Your team may still search in the select itself. The table works in the form of a resource or a [relation manager](../resources/managing-relationships.md). An item and a modal can't open one.

## Tree selects

If your records form a tree, such as categories within categories, you may show them that way. Pass the foreign key, the label's column and the column that holds the parent's key to `Select::tree`:

```rs title="src/admin/resources/products.rs" preview="An open Category tree with Headphones chosen under Audio, and Kitchen closed."
Select::tree(Product::category_id, Category::name, Category::parent_id)
    .label("Category")
    .required(),
```

By default, the tree opens the branches that lead to the chosen record. You may open every branch using the `expanded` method:

```rs title="src/admin/resources/products.rs" preview="An open Category tree with the branches of Audio and Kitchen open."
Select::tree(Product::category_id, Category::name, Category::parent_id)
    .label("Category")
    .required()
    .expanded(),
```

A tree loads its records at once and has no search. By default, it takes the first 1,000, in the order of their labels. You may change this number using the `options_limit` method. For a long list, use a relationship select.

You may limit the records of a tree using `scope`. If your query leaves out a record, the records below it don't appear either.

## Choosing between several models

A polymorphic relationship may point to records of more than one model. For example, a banner on the store's home page may open a product or a category:

```rs title="src/models/banner.rs"
use laravel::model::{MorphTo, MorphType, model, morph};

use crate::models::{Category, Product};

/// What a banner on the store's home page opens.
#[morph]
pub enum BannerTarget {
    Product(Product),
    Category(Category),
}

#[model]
pub struct Banner {
    pub id: i64,
    pub heading: String,
    pub target_type: MorphType<BannerTarget>,
    pub target_id: i64,

    #[morph_to]
    pub target: MorphTo<BannerTarget>,
}
```

You may edit both columns of the relationship with one field. Your team chooses the type first, then a record of that type. Pass the two columns to `MorphToSelect::new` with a `MorphToSelectType` for each model:

```rs title="src/admin/resources/banners.rs" preview="An Opens field with Product chosen as the type and Aria Wireless Headphones as the record."
MorphToSelect::new(
    Banner::target_type,
    Banner::target_id,
    (
        MorphToSelectType::new(Product::name),
        MorphToSelectType::new(Category::name),
    ),
)
.label("Opens"),
```

Each type takes the column to show as the label of its records. When someone changes the type, the chosen record is cleared.

Each model needs a resource in the panel, and the field follows the [same rules](#which-records-appear) as any relationship select. You may add each model once. A field takes up to 32 types.

If either column can't be null, the field is required without calling `required`. If both can be null, your team may leave both empty, but not only one.

The field also has the methods from the [fields page](fields.md) that set its label and placeholder, require it, disable it, hide it or place it in the grid.

### Customizing each type

By default, the label of a type comes from the model's morph name, so `blog_post` becomes "Blog post". You may change it using the `label` method of the type. Each type also has its own query, search columns and options:

```rs title="src/admin/resources/banners.rs" preview="A field with Catalog product chosen, open on three products with a product code under each name."
MorphToSelectType::new(Product::name)
    .label("Catalog product")
    .scope(|products| {
        products.filter(Product::status.eq(ProductStatus::Active))
    })
    .searchable_columns([Product::name, Product::sku])
    .option_description_with(|product| Some(product.sku.clone())),
```

A type has the same methods as a relationship select for [labels, descriptions and images](#customizing-the-options) and for the [number of records](#loading-the-options) to load.

You may also let your team create, edit or choose the records of a type in a window:

```rs title="src/admin/resources/banners.rs"
MorphToSelectType::new(Product::name).table_select(),
MorphToSelectType::new(Category::name)
    .create_option_form()
    .edit_option_form(),
```

Here, `table_select` doesn't take a resource, since the type already names the model.

### Using the field in a repeater

You may use the field in a [repeater](repeater.md) too. Its types can't open forms or tables there, so leave out those methods. Put both columns on the item:

```rs title="src/models/carousel.rs"
/// A slide of the home page's carousel, which opens a product or a category.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Slide {
    pub heading: String,
    pub target_type: MorphType<BannerTarget>,
    pub target_id: i64,
}

#[model]
pub struct Carousel {
    pub id: i64,
    pub slides: Json<Vec<Slide>>,
}
```

Then add the field to the form of the item:

```rs title="src/admin/resources/carousels.rs"
form.components([Repeater::new(Carousel::slides).schema(|slide| {
    slide.components((
        TextInput::new(Slide::heading).required().max_length(80),
        MorphToSelect::new(
            Slide::target_type,
            Slide::target_id,
            (
                MorphToSelectType::new(Product::name),
                MorphToSelectType::new(Category::name),
            ),
        ),
    ))
})])
```

## Available methods

A relationship select also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| One record | `Select::relationship` | Save the key of the chosen record. |
| Several records | `Select::belongs_to_many` | Save the selection through a join table. |
| Starting record | `default`, `default_with` | Choose a record in advance on the create page. |
| Count | `min_items`, `max_items` | Bound the number of selected records. |
| Join values | `pivot_data` | Write fixed values to the join rows. |
| Records | `scope`, `query_with` | Limit the records that can be found and saved. |
| Own record | `ignore_record` | Leave out the record being edited. |
| Search | `searchable_columns` | Search other columns than the label's. |
| Details | `option_label_with`, `option_description_with`, `option_image_with` | Build a label, a description or an image from each record. |
| Loading | `preload`, `options_limit` | Load the options with the page or change how many load at a time. |
| Create | `create_option_form`, `create_option_form_with` | Create a record in a window, with its full form or a shorter one. |
| Edit | `edit_option_form` | Edit the chosen record in a window. |
| Table | `table_select` | Choose from the related resource's table. |
| Tree | `Select::tree`, `expanded` | Show the records as a tree and open its branches. |
| Several models | `MorphToSelect::new`, `MorphToSelectType::new` | Choose a type, then one of its records. |
