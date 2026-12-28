# Hidden

Carry a value through a form without showing a control, or let the server set it when creating the record.

## Introduction

A hidden field holds a value without showing an input. In this example, customers collect the orders that the shop takes at the counter. Each order starts with that shipping method, which you set using `default`:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, Hidden};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, ShippingMethod};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            Hidden::new(Order::shipping_method).default(ShippingMethod::Pickup)
        ])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

If a request leaves out the field when it creates an order, Halogen uses the default. On the edit page, the field holds the shipping method of the order.

:::warning
The browser sends a hidden field like any other, so the user may change its value. If only some users may change it, use [field authorization](../users/authorization.md). If nobody may, [set the value on the server](#setting-a-value-on-the-server).
:::

## Keeping a value for another field

Sometimes another field fills in the value. For example, a [file upload](file-upload.md#keeping-file-names) may keep the original name of a file in a second column. That column needs a field in the form, and your team doesn't need to see it:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::manual)
    .accepted_file_types(["application/pdf"])
    .store_file_names_in(Product::manual_name),
Hidden::new(Product::manual_name),
```

## Setting a value on the server

Suppose you want to record who took an order by phone. Pass a function that returns the signed-in user's ID to `Hidden::fill_on_create`:

```rs title="src/admin/resources/orders.rs"
Hidden::fill_on_create(Order::user_id, |user: &User| user.id),
```

This field isn't part of the page. When someone creates an order, Halogen saves the value that your function returns, whatever the request sends. An edit doesn't change it.

## Calculating a default

If you only need a starting value, you may calculate a [default](fields.md#setting-a-default) using `default_with`. In this example, the notes of a phone order start with the name of the person who takes the call:

```rs title="src/admin/resources/orders.rs"
Hidden::new(Order::notes)
    .default_with(async |user: &User| Ok(format!("Taken by {}", user.name))),
```

A field may have a default or a value that the server sets, but not both.

## Available methods

A hidden field also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Field | `Hidden::new` | Carry a column's value without showing an input. |
| Suggested value | `default`, `default_with` | Start with a fixed or calculated value on creation. |
| Server value | `Hidden::fill_on_create` | Set the value on the server once, when creating the record. |
