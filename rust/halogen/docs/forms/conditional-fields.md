# Conditional Fields

Show, require or change a field as your team fills in another one.

## Introduction

Some fields only matter once another one has a certain value. You may show a field depending on the rest of the form using `visible_when`:

```rs title="src/admin/resources/orders.rs" preview="A Shipped status above the Shipped at picker, which holds November 15, 2026."
use halogen::form::{DateTimePicker, Form, Select, field};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .visible_when(field(Order::status).is_in(["shipped", "delivered"])),
    ))
}
```

The picker appears as soon as someone selects "Shipped" or "Delivered", without a request to the server. When the form is saved, the server checks the same condition again. A hidden field isn't saved, so an edit keeps the value the record already has.

There are three tools on this page:

- A [condition](#writing-a-condition) looks at the values already in the form.
- A [live field](#live-fields) asks your server for something the browser doesn't know.
- A [function on the value](#transforming-values) changes it before or after the form.

## Writing a condition

A condition starts with `field` and a column of your model. You then call a method that tests its value.

### Matching a value

The `eq` method matches one value. The `is_in` method matches any value of a list, as in the first example.

If the field itself holds several values, such as a select with several choices, `is_in` holds as soon as one of them is in your list. The `eq` method compares the whole list, in the same order.

For a toggle or a checkbox, use `is_true`.

### Checking if a field is filled

You may check that a field has a value using `filled`. For example, a sale only needs an end date once it has a price:

```rs title="src/admin/resources/products.rs" preview="A Sale price of 199.00 above a Sale ends at picker holding December 1, 2026."
use halogen::form::{DateTimePicker, Form, TextInput, field};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sale_price).prefix("$"),
        DateTimePicker::new(Product::sale_ends_at)
            .visible_when(field(Product::sale_price).filled()),
    ))
}
```

The `blank` method checks the opposite. Spaces alone count as blank, and so does an empty list. A zero counts as filled, and so does a switch that is off.

### Comparing numbers and dates

You may compare a field with a value or with another field. The methods are `gt`, `gte`, `lt` and `lte`, and each one takes either of them. In this example, the form warns about a sale price that isn't lower than the price:

```rs title="src/admin/resources/products.rs" preview="A Price of 249.00 and a Sale price of 259.00 above a warning that the sale price isn’t lower than the price."
use halogen::Status;
use halogen::form::{Callout, Form, TextInput, field};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::price).prefix("$"),
        TextInput::new(Product::sale_price).prefix("$"),
        Callout::new("The sale price isn't lower than the price")
            .status(Status::Warning)
            .visible_when(field(Product::sale_price).gte(field(Product::price))),
    ))
}
```

If either value is missing, the comparison doesn't hold. This is why an empty sale price shows no warning.

### Checking text

You may check how a text begins using `starts_with`. Here only audio products, whose codes start with `AUD-`, have a manual:

```rs title="src/admin/resources/products.rs"
use halogen::form::{FileUpload, Form, TextInput, field};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sku).label("SKU"),
        FileUpload::new(Product::manual)
            .visible_when(field(Product::sku).starts_with("AUD-")),
    ))
}
```

To find the text anywhere in the value, use `contains`. Both methods tell capitals from small letters.

### Counting the items of a list

To check whether a list has more than one item, use `count_gt(1)`:

```rs title="src/admin/resources/customers.rs" preview="New arrivals and Offers checked, above a note that this customer gets several emails a week."
use halogen::form::{Callout, CheckboxList, Form, field};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        CheckboxList::new(Customer::newsletters).enum_options(),
        Callout::new("This customer gets several emails a week")
            .visible_when(field(Customer::newsletters).count_gt(1)),
    ))
}
```

### Combining conditions

Use `and` when two conditions must both hold. In this example, the home page only features active products that are in stock:

```rs title="src/admin/resources/products.rs" preview="An Active status and a Stock of 25 above the Featured switch, which is on."
use halogen::form::*;

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        TextInput::new(Product::stock).min_value(0),
        Toggle::new(Product::featured).visible_when(
            field(Product::status)
                .eq("active")
                .and(field(Product::stock).gt(0)),
        ),
    ))
}
```

Use `or` when one of them is enough, and `not` to turn a condition around. Here the form asks for notes on a parcel that leaves the country, and on every gift:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput, Textarea, Toggle, field};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        TextInput::new(Order::shipping_country),
        Toggle::new(Order::gift_wrap),
        Textarea::new(Order::notes).visible_when(
            field(Order::shipping_country)
                .eq("United States")
                .not()
                .or(field(Order::gift_wrap).is_true()),
        ),
    ))
}
```

You may also write `!` before a condition instead of calling `not`.

### Reading the form around an item

In the items of a [repeater](repeater.md) or a [builder](builder.md), a condition reads the fields of the same item. To read a field of the form around the item, start the condition with `outer_field` instead of `field`. In this example, a customer in the United States needs a postal code in each address:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, Repeater, Select, TextInput, outer_field};

use crate::models::{Address, Customer};

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        Select::new(Customer::country)
            .options([("Canada", "Canada"), ("United States", "United States")]),
        Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::street),
                TextInput::new(Address::postal_code).required_when(
                    outer_field(Customer::country).eq("United States"),
                ),
            ))
        }),
    ))
}
```

When someone changes the country, every address follows. A field of a [related record](sections.md#edit-one-related-record) may read the form around it in the same way.

If the item is inside another item, `outer_field` reads the form of the outer item. Call `outer` on it for each form further out, as in `outer_field(Customer::country).outer()`.

The form around must have the field, or the panel doesn't start. The same happens if the condition reads the list that holds the item.

## Showing or hiding a field

The `visible_when` method shows a field while its condition holds. The `hidden_when` method hides it instead. In this example, the end of the sale is hidden until the sale has a price:

```rs title="src/admin/resources/products.rs"
use halogen::form::{DateTimePicker, Form, TextInput, field};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sale_price).prefix("$"),
        DateTimePicker::new(Product::sale_ends_at)
            .hidden_when(field(Product::sale_price).blank()),
    ))
}
```

If you call one of these methods twice on a field, the last call replaces the first. To check several things, [combine the conditions](#combining-conditions) in one call.

:::warning
A condition can't show, hide or disable the field it reads. Two fields can't depend on each other either. In both cases, the panel doesn't start.
:::

### Showing several fields together

You don't need to repeat a condition on each field. Put the fields in a [group](layout.md#grouping-fields) and give the group the condition. A [callout](layout.md#showing-a-callout) and the other layouts take conditions too:

```rs title="src/admin/resources/products.rs" preview="An Active product with a Stock of 4 and Featured on, above a Running low warning."
use halogen::Status;
use halogen::form::{Callout, Form, Group, Select, TextInput, Toggle, field};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        Group::new()
            .visible_when(field(Product::status).eq("active"))
            .schema((
                TextInput::new(Product::stock).min_value(0),
                Toggle::new(Product::featured),
            )),
        Callout::new("Running low")
            .description("Reorder before the last units are sold.")
            .status(Status::Warning)
            .visible_when(field(Product::stock).lt(10)),
    ))
}
```

While the group is hidden, its fields are neither validated nor saved, except those that [keep their value](#keeping-the-value-of-a-hidden-field).

### Combining a page and a condition

You may limit a field to certain pages and give it a condition as well. The field then appears only if both allow it. In this example, the shipping date never appears on the create page:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{DateTimePicker, Form, Operation, Select, field};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .hidden_on(Operation::Create)
            .visible_when(field(Order::status).eq("shipped")),
    ))
}
```

For `hidden_on` and `visible_on`, see the [fields page](fields.md#showing-a-field-on-particular-pages).

### Keeping the value of a hidden field

By default, a hidden field isn't saved, and other conditions read it as empty. The same is true of a disabled field. To validate and save a hidden field anyway, use `dehydrated_when_hidden`:

```rs title="src/admin/resources/products.rs"
use halogen::form::*;

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        Toggle::new(Product::featured)
            .visible_when(field(Product::status).eq("active"))
            .dehydrated_when_hidden(),
    ))
}
```

This only applies to a field that a condition hides. If the page or a policy hides the field, or if it's disabled, its value still isn't saved.

## Requiring or disabling a field

You may require a value while a condition holds using `required_when`. In this example, your team must say why an order was cancelled:

```rs title="src/admin/resources/orders.rs" preview="A Cancelled status above a required Notes textarea saying the customer ordered it twice."
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        Textarea::new(Order::notes)
            .rows(3)
            .required_when(field(Order::status).eq("cancelled"))
            .helper_text("Why the order was cancelled."),
    ))
}
```

If the condition only compares one field with one value, `required_if` is shorter. You may read about it and similar rules on the [validation](validation.md#validation-rules) page.

If you use both on one field, call `required_when` first. It replaces the conditions set before it, while the shorter methods add to them.

To keep a value as it is, use `disabled_when`. Here the shipping method can't change once the parcel has left:

```rs title="src/admin/resources/orders.rs" preview="A Shipped status above a disabled Shipping method holding Express."
use halogen::form::{Form, Select, field};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        Select::new(Order::shipping_method)
            .enum_options()
            .disabled_when(field(Order::status).is_in(["shipped", "delivered"])),
    ))
}
```

The server ignores a value sent for a disabled field, so the record keeps its own. On the create page, the column uses its default. If the column needs a value and has no default, set it in a [hook](../resources/lifecycle-hooks.md).

A condition follows the values in the form, so someone who may change the status can open the field again. To keep a field from some users, [decide who may change it](fields.md#deciding-who-may-see-or-change-a-field) instead.

### Locking the whole form

You may also call `disabled_when` on the form. In this example, nobody can edit an order that was delivered or cancelled:

```rs title="src/admin/resources/orders.rs"
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.disabled_when(field(Order::status).is_in(["delivered", "cancelled"]))
        .components((
            Select::new(Order::status).enum_options(),
            TextInput::new(Order::number).required(),
        ))
}
```

This condition reads the saved record, not what someone types, and only on the edit page. While it holds, the page has no Save button and the server refuses an update. To tell your team why, [lock the form from the resource](../resources/editing-records.md#locking-the-form) instead.

## Options that depend on another field

A select may load its options from the value of another field, using `options_with` as shown on the [select page](select.md#options-that-depend-on-another-field). If the options are records, your function may query them. This one returns the categories under another category:

```rs title="src/admin/resources/categories.rs"
use crate::models::Category;

/// The categories under `parent`, by name.
async fn subcategories(parent: i64) -> laravel::Result<Vec<(i64, String)>> {
    let categories = Category::query()
        .filter(Category::parent_id.eq(parent))
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(categories
        .into_iter()
        .map(|category| (category.id, category.name))
        .collect())
}
```

When the other field changes, Halogen loads the options again and clears a choice that isn't among them. While the other field is empty, your function isn't called and there are no options. When the form is saved, the server checks the choice again.

In an item of a repeater, the options may depend on a field of the [form around it](select.md#depending-on-the-form-around-an-item).

You may depend on several fields. Pass a tuple of up to four columns, and your function receives a tuple of their values.

## Asking the server for a value

A condition can't look something up in your database. For that, pass a function to `after_state_updated`. It runs on the server each time someone changes the field. In this example, choosing a customer fills in the country they live in:

```rs title="src/admin/resources/orders.rs" preview="Ethan Carter chosen as the Customer, with United States filled in below as the Shipping country."
use halogen::form::{Form, FormState, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .max_length(20),
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .searchable()
                .required()
                .after_state_updated(fill_shipping_country),
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}

/// An order ships to where its customer lives, which the team can change for a gift.
async fn fill_shipping_country(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(customer) = state.get(Order::customer_id)
        && let Some(customer) = Customer::find(customer).await?
    {
        state.set(Order::shipping_country, customer.country);
    }
    Ok(())
}
```

Your function receives the form as it is on the screen. Read a field with `get` and change one with `set`. Nothing is saved until someone submits the form, and they may still change what you filled in.

A function only runs when someone changes its own field. If your code sets a field that has a function too, that function doesn't run.

Your function can only read the fields that the user may see, and only change those they may edit. It may also fill in a `read_only` field, which shows the value and isn't saved. If someone changes the field again before the answer arrives, Halogen ignores the first answer.

### Choosing when the request is sent

By default, the form sends a request at each change. For a text input, this means one for every character. You may wait until someone stops typing using `live_debounced`:

```rs title="src/admin/resources/orders.rs"
use std::time::Duration;

use halogen::form::{Form, FormState, TextInput};

use crate::models::{Order, User};

async fn normalize_number(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(number) = state.get(Order::number) {
        state.set(Order::number, number.trim().to_owned());
    }
    Ok(())
}

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([TextInput::new(Order::number)
        .live_debounced(Duration::from_millis(500))
        .after_state_updated(normalize_number)])
}
```

To send the request when they leave the field, use `live_on_blur`, as in the next example.

### Changing how a field appears

Your function may also change other fields on the page. In this example, a parcel that leaves the country has fewer options:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{
    Form, FormState, Select, TextInput, Textarea, TimePicker, Toggle,
};

use crate::models::{Order, User};

const METHODS: [(&str, &str); 3] = [
    ("standard", "Standard"),
    ("express", "Express"),
    ("pickup", "Pickup"),
];

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        TextInput::new(Order::shipping_country)
            .live_on_blur()
            .after_state_updated(limit_shipping),
        Select::new(Order::shipping_method).options(METHODS),
        TimePicker::new(Order::deliver_after),
        Toggle::new(Order::gift_wrap),
        Textarea::new(Order::notes),
    ))
}

/// Offers less for a parcel that leaves the country.
async fn limit_shipping(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    let abroad = state
        .get(Order::shipping_country)
        .is_some_and(|country| !country.is_empty() && country != "United States");
    let methods = if abroad { &METHODS[..1] } else { &METHODS[..] };
    state.set_options(Order::shipping_method, methods.iter().copied())?;
    state.set_hidden(Order::deliver_after, abroad);
    state.set_disabled(Order::gift_wrap, abroad);
    state.set_required(Order::notes, abroad);
    Ok(())
}
```

There are four methods for this:

- `set_options` replaces the options that a select shows.
- `set_hidden` hides a field.
- `set_disabled` disables a field.
- `set_required` adds the asterisk.

Pass `false` to the last three to undo an earlier call. A field's own conditions still apply, so you can't show a field that `visible_when` hides.

If the create and edit pages should behave differently, call `operation` to find out which one is open.

:::warning
These four methods only change the page. When the form is saved, Halogen checks the field's own options, rules and conditions. To refuse a value, also give the field a condition or a [rule](validation.md).
:::

### Filling a field in a repeater

Inside a [repeater](repeater.md), your function receives the item that changed. Here each line of an order starts at the price of its product:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, FormState, Repeater, Select, TextInput};

use crate::models::{Order, OrderItem, Product, User};

/// A line starts at its product's price, which the team can lower for a discount.
async fn fill_unit_price(
    state: &mut FormState<OrderItem>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(product) = state.get(OrderItem::product_id)
        && let Some(product) = Product::find(product).await?
    {
        state.set(OrderItem::unit_price, product.price);
    }
    Ok(())
}
fn form(form: Form<Order>) -> Form<Order> {
    form.components([Repeater::has_many(Order::items).schema(
        |item: Form<OrderItem>| {
            item.components((
                Select::relationship(OrderItem::product_id, Product::name)
                    .required()
                    .after_state_updated(fill_unit_price),
                TextInput::new(OrderItem::quantity).required().min_value(1),
                TextInput::new(OrderItem::unit_price).prefix("$").required(),
            ))
        },
    )])
}
```

### Adding up a repeater

You may give the repeater itself a function too. It runs when someone changes, adds or removes an item. Read the items with `items`, and set a field of the form:

```rs title="src/admin/resources/orders.rs" preview="Two items, headphones for 249.00 and earbuds for 129.00, above a read-only Total of 378.00."
use std::time::Duration;

use halogen::form::{Form, FormState, Repeater, Select, TableColumn, TextInput};
use laravel::numeric::Decimal;

use crate::models::{Order, OrderItem, Product, User};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Repeater::has_many(Order::items)
            .schema(|item: Form<OrderItem>| {
                item.components((
                    Select::relationship(OrderItem::product_id, Product::name)
                        .label("Product")
                        .required(),
                    TextInput::new(OrderItem::quantity).required().min_value(1),
                    TextInput::new(OrderItem::unit_price).prefix("$").required(),
                ))
            })
            .table([
                TableColumn::new("Product"),
                TableColumn::new("Quantity"),
                TableColumn::new("Unit price"),
            ])
            .live_debounced(Duration::from_millis(500))
            .after_state_updated(add_up),
        TextInput::new(Order::total)
            .prefix("$")
            .default(Decimal::from(0))
            .read_only(),
    ))
}

async fn add_up(state: &mut FormState<Order>, _user: &User) -> laravel::Result<()> {
    let items = state.items(Order::items);
    let total: Decimal = items
        .iter()
        .filter_map(|item| {
            let quantity = item.get(OrderItem::quantity)?;
            Some(item.get(OrderItem::unit_price)? * Decimal::from(quantity))
        })
        .sum();
    state.set(Order::total, total);
    Ok(())
}
```

Each item has the same `get` method as the form. It returns `None` for a field that is still empty.

If a field of the item has a function of its own, that one runs first. The total then counts the price that it filled in.

The total isn't saved with the form, since the field is read-only. Add up the stored items in the `after_create` and `after_save` [hooks](../resources/lifecycle-hooks.md) and save it there. If the column can't be empty, set it to zero in `mutate_before_create`.

The `items` method takes the relationship of the repeater, or the column if the items are [saved as JSON](repeater.md).

### Filling the items of a repeater

A function may also change the items, using `items_mut`. It works in a function of the repeater and in one of any other field of the form. In this example, the country of a customer fills the addresses that don't have one yet:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, FormState, Repeater, TextInput};

use crate::models::{Address, Customer, User};

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        TextInput::new(Customer::country)
            .required()
            .live_on_blur()
            .after_state_updated(fill_addresses),
        Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label).required(),
                TextInput::new(Address::street).required(),
                TextInput::new(Address::city).required(),
                TextInput::new(Address::country).required(),
            ))
        }),
    ))
}

async fn fill_addresses(
    state: &mut FormState<Customer>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(country) = state.get(Customer::country) {
        for address in state.items_mut(Customer::addresses).iter_mut() {
            if address.get(Address::country).is_none() {
                address.set(Address::country, country.clone());
            }
        }
    }
    Ok(())
}
```

Each item has the methods of the form, such as `get`, `set` and `set_disabled`. They take the columns of the item.

Only the fields that you set change. Everything else that your team typed stays as it is, even in the same item. If the user can't see or change a field of the items, setting it has no effect.

Setting a field of an item runs neither the function of that field nor the one of the repeater. To replace the whole list of a JSON column, use `set` with the column.

### Adding and removing the items of a repeater

Sometimes a choice decides which items belong in the list. In this example, choosing a customer starts the order at the products of their last one. The blank lines go first, and an order that has a product already stays as it is:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, FormState, Repeater, Select, TextInput};

use crate::models::{Customer, Order, OrderItem, Product, User};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::relationship(Order::customer_id, Customer::name)
            .required()
            .after_state_updated(repeat_last_order),
        Repeater::has_many(Order::items).schema(|item: Form<OrderItem>| {
            item.components((
                Select::relationship(OrderItem::product_id, Product::name).required(),
                TextInput::new(OrderItem::quantity).required().default(1),
                TextInput::new(OrderItem::unit_price).prefix("$").required(),
            ))
        }),
    ))
}

async fn repeat_last_order(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    let Some(customer) = state.get(Order::customer_id) else {
        return Ok(());
    };
    let last = Order::query()
        .filter(Order::customer_id.eq(customer))
        .latest(Order::placed_at)
        .first()
        .await?;
    let Some(last) = last else {
        return Ok(());
    };
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(last.id))
        .get()
        .await?;

    let mut lines = state.items_mut(Order::items);
    lines.retain(|line| line.get(OrderItem::product_id).is_some());
    if !lines.is_empty() {
        return Ok(());
    }
    for item in items {
        if let Some(line) = lines.add() {
            line.set(OrderItem::product_id, item.product_id);
            line.set(OrderItem::unit_price, item.unit_price);
        }
    }
    Ok(())
}
```

The `add` method puts an item at the end of the list and returns it. It returns `None` if the list already has its `max_items`. To remove items, pass `retain` a function that returns `true` for the ones to keep.

An item that you add starts at the defaults of its fields, like one that the user adds. That is why each line here has a quantity of 1. The items that stay keep what your team typed in them and any file that is still uploading. The cursor stays where it was, and a screen reader says how many items came and went.

If someone edits the list before the answer arrives, Halogen leaves their list as it is. Nothing is saved until they submit the form. The save then checks the `min_items` of the repeater and whether the user may create and delete the related records.

You can add and remove items even if the repeater uses `without_adding` or `without_deleting`, which only remove the buttons. A repeater that the user can't change keeps its items.

### Filling a field in an action

Live fields also work in the form of an [action](../actions/modals.md). In this example, choosing UPS starts the tracking number with `1Z`:

```rs title="src/admin/actions/ship_with_carrier.rs"
use halogen::form::{FormState, Select, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct ShipWithCarrier;

#[derive(Input, Serialize, Deserialize)]
pub struct ShipInput {
    pub carrier: String,
    pub tracking_number: String,
}

impl Action for ShipWithCarrier {
    type Model = Order;
    type User = User;
    type Input = ShipInput;

    fn definition(
        definition: ActionDefinition<Order, ShipInput>,
    ) -> ActionDefinition<Order, ShipInput> {
        definition.schema((
            Select::new(ShipInput::carrier)
                .options([("ups", "UPS"), ("fedex", "FedEx"), ("dhl", "DHL")])
                .required()
                .after_state_updated(tracking_prefix),
            TextInput::new(ShipInput::tracking_number)
                .required()
                .max_length(40),
        ))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: ShipInput,
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

/// UPS numbers start with "1Z", which the team then completes from the label.
async fn tracking_prefix(
    state: &mut FormState<ShipInput>,
    _user: &User,
) -> laravel::Result<()> {
    if state.get(ShipInput::carrier).as_deref() == Some("ups") {
        state.set(ShipInput::tracking_number, "1Z");
    }
    Ok(())
}
```

### Testing a live field

You may test the function without a browser. Set a value and check what the form fills in:

```rs title="tests/orders.rs"
use app::admin::resources::CustomerResource;
use app::models::{Customer, DatabaseNotification, Order, User};
use app::policies::AdminPolicy;
use forms::expressions::live_fields::run_hook_field_changes::OrderResource;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;

/// The shop's panel with the page's orders, whose customer fills the shipping
/// country.
/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_live_customer() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .resource::<OrderResource>()
        .resource::<CustomerResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_live_customer)]
async fn the_customer_fills_the_country(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;

    app.halogen()
        .form_state::<OrderResource>(FormData::new().set(Order::number, "10264"))
        .set(Order::customer_id, customer.id)
        .acting_as(&staff)
        .await
        .assert_set(Order::shipping_country, customer.country.clone());
    Ok(())
}
```

## Changing a value before or after the form

Sometimes the column should hold something else than what someone typed. For example, you may save an email address in lowercase or a weight in grams.

A few common changes have a method of their own. Halogen [trims text](text-input.md#cleaning-text-before-validation) by default, and a text input may also remove characters or [follow another field](text-input.md#filling-one-field-from-another). For anything else, use one of these methods.

### Before validation

Use `dehydrate_state_with` when the rules should check the changed value. This example puts the email address in lowercase before it checks whether another customer uses it:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::json::Value;

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([TextInput::new(Customer::email)
        .email()
        .required()
        .unique()
        .dehydrate_state_with(|email| match email {
            Value::String(email) => Value::String(email.to_lowercase()),
            other => other,
        })])
}
```

The value isn't validated yet when your function receives it as JSON, so return anything you don't recognize as it is.

### After validation

Use `mutate_dehydrated_state_with` to change a valid value just before it's saved. Your function receives the type of the column. Here a name keeps one space between its words:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([TextInput::new(Customer::name)
        .required()
        .max_length(255)
        .mutate_dehydrated_state_with(|name: String| {
            name.split_whitespace().collect::<Vec<_>>().join(" ")
        })])
}
```

### When the form opens

Use `after_state_hydrated` to change the saved value before the page shows it. Your function also receives the type of the column. It runs on the default of a create form too:

```rs title="src/admin/resources/products.rs" preview="A SKU input displaying AUD-1001 in capitals."
TextInput::new(Product::sku)
    .label("SKU")
    .after_state_hydrated(|sku: String| sku.to_uppercase()),
```

This function and the one of `mutate_dehydrated_state_with` must take and return the type of the column, or the panel doesn't start.

### Showing another unit

If the form shows a value in another unit, convert it both ways. The `format_state_with` method converts the saved value for the page, and `dehydrate_state_with` converts it back. This form shows kilograms and saves grams:

```rs title="src/admin/resources/parcels.rs"
use halogen::form::{Form, TextInput};
use halogen::json::Value;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ParcelInput {
    weight: f64,
}

pub fn form(form: Form<ParcelInput>) -> Form<ParcelInput> {
    form.components([TextInput::new(ParcelInput::weight)
        .suffix("kg")
        .format_state_with(|grams| {
            Value::from(grams.as_f64().map(|grams| grams / 1000.0))
        })
        .dehydrate_state_with(|kg| Value::from(kg.as_f64().map(|kg| kg * 1000.0)))])
}
```

If a field also uses `after_state_hydrated`, that function runs first. You may call each of these methods more than once, and the functions run in order.

## Available methods

These methods build a condition:

| Option | Method | Does |
|---|---|---|
| Field | `field` | Start a condition with a field. |
| Form around an item | `outer_field`, `outer` | Start a condition in an item with a field of the form around it. |
| Value | `eq`, `is_in`, `is_true` | Match a value, one of a list or a switch that is on. |
| Presence | `filled`, `blank` | Check that there is a value, or none. |
| Comparison | `gt`, `gte`, `lt`, `lte` | Compare with a value. |
| Two fields | The same, with `field` | Compare with another field. |
| Text | `starts_with`, `contains` | Find a text at the start or anywhere. |
| List | `count_gt` | Check that a list has more items than a number. |
| Logic | `and`, `or`, `not` | Combine conditions or turn one around. |

These methods use a condition or change a value:

| Option | Method | Does |
|---|---|---|
| Visibility | `visible_when`, `hidden_when` | Show or hide a field or a layout. |
| Hidden value | `dehydrated_when_hidden` | Save a field that a condition hides. |
| Required | `required_when` | Require a value. |
| Disabled | `disabled_when` | Disable a field or the whole form. |
| Before validation | `dehydrate_state_with` | Change what the rules check. |
| After validation | `mutate_dehydrated_state_with` | Change what is saved. |
| On opening | `after_state_hydrated` | Change the saved value first. |
| Display | `format_state_with` | Convert the saved value for the page. |

These methods belong to a live field and the form its function receives:

| Option | Method | Does |
|---|---|---|
| Function | `after_state_updated` | Run on the server when the field changes. |
| Timing | `live`, `live_on_blur`, `live_debounced` | Send at each change, on leaving or after a pause. |
| Values | `get`, `set` | Read or change a field. |
| Items | `items`, `items_mut` | Read or change the items of a repeater. |
| Number of items | `add`, `retain` | Add or remove items. |
| Appearance | `set_options`, `set_hidden`, `set_disabled`, `set_required` | Change a field on the page. |
| Page | `operation` | Tell the create page from the edit page. |
