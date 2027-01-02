# Editable Columns

Let your team change a value in the list with a toggle, checkbox, select or text input.

## Introduction

Your team counts the stock and wants to type the numbers straight into the list. An editable column puts a control in each row, so nobody has to open the edit page:

```rs title="src/admin/resources/products.rs" preview="Products with a stock input, a status select and a Featured toggle in each row."
use halogen::form::{Form, Select, TextInput, Toggle};
use halogen::table::{
    SelectColumn, Table, TextColumn, TextInputColumn, ToggleColumn,
};
use halogen::{Color, Icon};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::stock).min_value(0).suffix("units"),
            Select::new(Product::status).enum_options().required(),
            Toggle::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextInputColumn::new(Product::stock)
                .suffix("units")
                .width("8rem"),
            SelectColumn::new(Product::status).enum_options(),
            ToggleColumn::new(Product::featured)
                .on_icon(Icon::Star)
                .on_color(Color::Warning),
        ))
    }
}
```

There are four editable columns: a [toggle](#toggle-column), a [checkbox](#checkbox-column), a [select](#select-column) and a [text input](#text-input-column). The options on the [columns](columns.md) page work for them too.

## Saving a change

A change in a cell is saved like a change on the edit page. This means that:

- the form must save the same value when it edits a record, or the panel doesn't start
- the field's rules check the value
- the user needs the `update` ability for the record
- the callbacks that run around a save also run here

If someone else changed the record after the list loaded, Halogen keeps their change. The user sees a message, and the list shows the current value. You may [turn this check off](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for the resource.

### Waiting for the server

By default, a cell shows the change at once. If the value breaks a rule, the old value returns with the error below it. To show the change only after it's saved, use `without_optimistic`:

```rs title="src/admin/resources/products.rs"
SelectColumn::new(Product::status)
    .enum_options()
    .without_optimistic(),
```

### Disabling a cell

You may turn off the control for some of the records using `disabled_with`. Here, the status of an order can't change once the order has shipped:

```rs title="src/admin/resources/orders.rs" preview="A shipped order with its status as plain text, above two orders with status selects."
SelectColumn::new(Order::status)
    .enum_options()
    .disabled_with(|order: &Order| order.shipped_at.is_some()),
```

A select then shows its value as plain text. The other controls stay in place, but the user can't change them. The server checks your function again and answers a refused change with a `403`. It answers the same if the form hides or disables the field for that record.

The same happens if a user may not update a record. In a [read-only table](layout.md#making-a-table-read-only), nobody can change a cell.

### Testing a cell

You may write to a cell from a test. This one checks that staff can't feature a product:

```rs title="tests/products.rs"
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_can_not_feature_a_product(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}
```

## Toggles

A toggle column turns a yes or no value on and off. This one decides which products appear on the store's home page:

```rs title="src/admin/resources/products.rs" preview="Products with an On the home page column of toggles, the first one switched on."
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn, ToggleColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Toggle::new(Product::featured)
                .helper_text("Shown on the store's home page."),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            ToggleColumn::new(Product::featured).label("On the home page"),
        ))
    }
}
```

You may place an icon inside the switch for each state using `on_icon` and `off_icon`:

```rs title="src/admin/resources/products.rs" preview="A switch that is on with a star, above a switch that is off with a crossed-out eye."
ToggleColumn::new(Product::featured)
    .on_icon(Icon::Star)
    .off_icon(Icon::EyeOff),
```

By default, the switch has your panel's primary color when it's on and is gray when it's off. You may choose other colors using `on_color` and `off_color`:

```rs title="src/admin/resources/products.rs" preview="A green switch that is on, above a red switch that is off."
ToggleColumn::new(Product::featured)
    .on_color(Color::Success)
    .off_color(Color::Danger),
```

## Checkboxes

A checkbox column does the same job as a toggle. It has no icons or colors of its own:

```rs title="src/admin/resources/products.rs" preview="Products with a Featured column of checkboxes, the first one checked."
use halogen::form::{Checkbox, Form, TextInput};
use halogen::table::{CheckboxColumn, Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Checkbox::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            CheckboxColumn::new(Product::featured).label("Featured"),
        ))
    }
}
```

## Selects

A select column changes a value to one of a few choices. If the choices are an enum, pass them using `enum_options`:

```rs title="src/admin/resources/orders.rs" preview="Orders with a status select in each row, set to Shipped, Processing and Pending."
use halogen::form::{Form, TextInput, ToggleButtons};
use halogen::table::{SelectColumn, Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            ToggleButtons::new(Order::status).enum_options(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).searchable(),
            SelectColumn::new(Order::status)
                .enum_options()
                .width("10rem"),
        ))
    }
}
```

If you want your own words, list the choices with the `options` method:

```rs title="src/admin/resources/orders.rs" preview="Three status selects with the words On its way, Packing and Waiting for payment."
SelectColumn::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Packing"),
    (OrderStatus::Shipped, "On its way"),
]),
```

List each value once, or the panel doesn't start. Each one must also be a value that the column can hold.

### Showing a color beside the value

You may show a small square of color before the value of each row. Return the color from `color_with`:

```rs title="src/admin/resources/orders.rs" preview="Orders with a status select in each row, with a dark square before Shipped, a blue one before Processing and an amber one before Pending."
SelectColumn::new(Order::status)
    .enum_options()
    .color_with(|order: &Order| Some(order.status.color())),
```

Your function receives the record. If it returns `None`, the row has no square. On a card, the square takes the place of the column's label.

If the color comes from a related record, such as the category of a product, load that record in the resource's `query`.

### Disabling a choice

An order may have to ship through an action that also records the date. To show a choice that nobody can pick, use `disabled_options_with`:

```rs title="src/admin/resources/orders.rs" preview="An open status select with Shipped grayed out."
// An order ships through Mark as shipped, which also records when it left.
SelectColumn::new(Order::status)
    .enum_options()
    .disabled_options_with(|value: &str| value == "shipped"),
```

The server refuses the choice too.

### Searching the choices

If the list is long, you may add a search box to it using `searchable_options`:

```rs title="src/admin/resources/customers.rs" preview="An open region select with a search box above a dash, California, New York and Texas."
SelectColumn::new(Customer::region)
    .options([
        ("California", "California"),
        ("New York", "New York"),
        ("Texas", "Texas"),
    ])
    .searchable_options(),
```

### Leaving a value empty

If the value may be empty in your model, the first choice is a dash that clears it. You may replace the dash with a `placeholder`:

```rs title="src/admin/resources/customers.rs" preview="Two region selects, one with California and one with No state."
SelectColumn::new(Customer::region)
    .options([
        ("California", "California"),
        ("New York", "New York"),
        ("Texas", "Texas"),
    ])
    .placeholder("No state"),
```

To stop your team from clearing a value once it's set, use `without_selectable_placeholder`:

```rs title="src/admin/resources/customers.rs" preview="An open region select with only California, New York and Texas."
SelectColumn::new(Customer::region)
    .options([
        ("California", "California"),
        ("New York", "New York"),
        ("Texas", "Texas"),
    ])
    .without_selectable_placeholder(),
```

### Choosing a related record

You may let your team move a product to another category from the list. Pass the product's foreign key to `SelectColumn::relationship`, followed by the column that names a category:

```rs title="src/admin/resources/products.rs" preview="Two category selects, set to Headphones and Speakers."
SelectColumn::relationship(Product::category_id, Category::name)
    .label("Category")
    .searchable_options(),
```

The select offers the records that the category resource lists. They load when the select opens, and a search asks the server. For this to work:

- the related resource must be in the same panel
- the user needs its `view_any` ability
- the form needs a [relationship select](../forms/relationship-select.md) for the same value

You can't add choices of your own to this select or disable some of them. If only some categories fit, limit them on the form's select with `scope`. The column still lists the others, but the server refuses them.

## Text inputs

A text input column changes text or a number. It saves when the user presses `Enter` or leaves the input. `Enter` also goes to the same column of the next row, and `Shift+Enter` to the one above. `Escape` brings back the old value:

```rs title="src/admin/resources/products.rs" preview="Products with a stock input in each row, followed by the word units."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn, TextInputColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::stock).min_value(0).suffix("units"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextInputColumn::new(Product::stock)
                .suffix("units")
                .width("8rem"),
        ))
    }
}
```

### Choosing the kind of input

For email addresses, use the `email` method. Phones then show a keyboard with an @ sign:

```rs title="src/admin/resources/customers.rs"
TextInputColumn::new(Customer::email).email(),
```

The column doesn't check the address. Add the `email` rule to the [form's text input](../forms/text-input.md) as well.

You may ask for another keyboard using `input_mode`. The `placeholder` method shows a hint while the input is empty:

```rs title="src/admin/resources/customers.rs" preview="A phone input with +1 415 555 0142, above an empty one that reads No phone."
TextInputColumn::new(Customer::phone)
    .input_mode(InputMode::Tel)
    .placeholder("No phone"),
```

If your products come in boxes of ten, you may let the arrows of a number input count in tens. Pass the size to `step`:

```rs title="src/admin/resources/products.rs" preview="Two number inputs with 25 and 64."
TextInputColumn::new(Product::stock).step(10),
```

### Adding text and icons

You may show a currency or a unit inside the input using `prefix` and `suffix`. Halogen doesn't save this text:

```rs title="src/admin/resources/products.rs" preview="Two price inputs with 249.00 and 129.00 after a dollar sign."
TextInputColumn::new(Product::price)
    .prefix("$")
    .width("9rem"),
```

For an icon at the start, use `prefix_icon`. You may color it using `prefix_icon_color`:

```rs title="src/admin/resources/customers.rs" preview="Two phone inputs that start with a phone icon."
TextInputColumn::new(Customer::phone)
    .prefix_icon(Icon::Phone)
    .prefix_icon_color(Color::Primary),
```

For an icon at the end, use `suffix_icon` and `suffix_icon_color`:

```rs title="src/admin/resources/customers.rs" preview="Two email inputs that end with a gray mail icon."
TextInputColumn::new(Customer::email)
    .email()
    .suffix_icon(Icon::Mail)
    .suffix_icon_color(Color::Gray),
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Column | `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | Choose the control. |
| Save first | `without_optimistic` | Show a change after it's saved. |
| Disabled | `disabled_with` | Turn off the control for some records. |

These methods work on a toggle:

| Option | Method | Does |
|---|---|---|
| Icons | `on_icon`, `off_icon` | Show an icon for each state. |
| Colors | `on_color`, `off_color` | Set the color of each state. |

These methods work on a select:

| Option | Method | Does |
|---|---|---|
| Choices | `enum_options`, `options` | Set the choices. |
| Color | `color_with` | Show a color before the value. |
| Disabled choices | `disabled_options_with` | Show choices that nobody can pick. |
| Search | `searchable_options` | Add a search box. |
| Empty choice | `placeholder` | Set the text for no value. |

| Required | `without_selectable_placeholder` | Remove the empty choice. |
| Related record | `SelectColumn::relationship` | Choose a related record. |

These methods work on a text input:

| Option | Method | Does |
|---|---|---|
| Email | `email` | Ask for an email address. |
| Keyboard | `input_mode` | Choose the keyboard on phones. |

| Hint | `placeholder` | Show text while the input is empty. |
| Step | `step` | Set how far the arrows move a number. |
| Text | `prefix`, `suffix` | Show text inside the input. |
| Icons | `prefix_icon`, `suffix_icon` | Show an icon inside the input. |
| Icon colors | `prefix_icon_color`, `suffix_icon_color` | Color the icons. |
