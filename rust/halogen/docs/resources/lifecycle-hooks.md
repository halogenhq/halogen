# Lifecycle Hooks

Change form values, stop a write or replace the way a resource creates, saves and deletes records.

## Introduction

A lifecycle hook runs your code before or after Halogen changes a record. For example, your team may delete customers, but not while a customer still has orders to ship.

The `before_delete` hook can check this. If you return an error, Halogen stops before moving the customer to the trash:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name,
    soft_deletes = Customer::deleted_at
)]
impl halogen::ResourceHooks for CustomerResource {
    /// A customer whose order hasn't shipped yet stays, so the order keeps its
    /// address.
    async fn before_delete(customer: &Customer, _user: &User) -> laravel::Result<()> {
        let open = Order::query()
            .filter(Order::customer_id.eq(customer.id))
            .filter(
                Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]),
            )
            .count()
            .await?;
        if open > 0 {
            return Err(laravel::abort_with(
                409,
                format!(
                    "{} has {open} orders to ship. Ship or cancel them first.",
                    customer.name
                ),
            ));
        }
        Ok(())
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required().max_length(255)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).sortable().searchable()])
    }
}
```

The [policy](../users/policies.md) decides who may delete a customer at all. The hook then decides whether this customer can go. It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good.

## Changing the values a form shows

You may change the values that a form starts with using the `mutate_before_fill` hook. For example, if an order has shipped but has no shipping time, you may suggest the time the customer placed it:

```rs title="src/admin/resources/orders.rs" preview="Order 10263 with the time it was placed filled in under Shipped at."
use halogen::form::{DateTimePicker, Form, FormData, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    async fn mutate_before_fill(
        data: &mut FormData<Order>,
        order: &Order,
        _user: &User,
    ) -> laravel::Result<()> {
        let left =
            matches!(order.status, OrderStatus::Shipped | OrderStatus::Delivered);
        if left && order.shipped_at.is_none() {
            data.insert(Order::shipped_at, Some(order.placed_at));
        }
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            DateTimePicker::new(Order::shipped_at),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

The user can correct the suggestion before saving. Nothing is written until they save.

## Changing validated values

To change what Halogen writes, use `mutate_before_create` when creating a record and `mutate_before_save` when editing one. Both run after validation.

For example, someone marks an order as shipped but leaves the shipping time blank. You may fill in the current time for them. Read the status with `FormData::get` and set the time with `insert`:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{
    DateTimePicker, Form, FormData, Select, TextInput, ToggleButtons,
};
use halogen::table::{Table, TextColumn};
use laravel::time::Timestamp;

use crate::models::{Customer, Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    async fn mutate_before_create(
        data: &mut FormData<Order>,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        stamp_shipment(data);
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<Order>,
        _order: &Order,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        stamp_shipment(data);
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            Select::relationship(Order::customer_id, Customer::name)
                .searchable()
                .required(),
            TextInput::new(Order::total).required().min_value(0.0),
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            ToggleButtons::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}

/// Dates an order that the form ships without a time.
fn stamp_shipment(data: &mut FormData<Order>) {
    if data.get(Order::status) == Some(OrderStatus::Shipped)
        && data.get(Order::shipped_at) == Some(None)
    {
        data.insert(Order::shipped_at, Some(Timestamp::now()));
    }
}
```

The example leaves the order alone if the form has no such field. For a nullable column, `None` means that the form has no value for the field, and `Some(None)` means that the value is empty.

### Reading extra input

Sometimes a form asks for something that you don't store, such as whether to email the customer a confirmation. This is called [extra input](../forms/fields.md).

Declare it with `input`. The create and save hooks receive it before the user, and so do the methods that [replace a write](#replacing-writes). Without extra input, they receive `&()`:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{DateTimePicker, Form, Operation, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Order, OrderPolicy, User};

/// What the order form asks besides the order's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct OrderInput {
    /// Whether the customer gets an email that confirms the order.
    #[serde(default)]
    pub send_confirmation: bool,
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    input = OrderInput,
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
                .searchable()
                .required(),
            TextInput::new(Order::total)
                .prefix("$")
                .required()
                .min_value(0.0),
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            Toggle::new(OrderInput::send_confirmation)
                .label("Email the customer a confirmation")
                .default(true)
                .visible_on(Operation::Create),
        ))
    }

    /// Mails the customer their order's confirmation, unless the team turned it off.
    async fn after_create(
        order: &Order,
        input: &OrderInput,
        _user: &User,
    ) -> laravel::Result<()> {
        if !input.send_confirmation {
            return Ok(());
        }
        let Some(customer) = Customer::find(order.customer_id).await? else {
            return Ok(());
        };
        let message = Message::new()
            .subject(format!("Your order #{}", order.number))
            .text(format!("Hi {},\n\nThanks for your order.", customer.name));
        mail::to(&customer.email).queue(message).await
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

If you only need to supply a value when creating the record, use `Hidden::fill_on_create` on a [hidden field](../forms/hidden.md). Here Halogen records the ID of the user entering the order:

```rs title="src/admin/resources/orders.rs"
Hidden::fill_on_create(Order::user_id, |user: &User| user.id),
```

## Running checks before a write

Suppose the store publishes its category menu in the background. While it does, your team shouldn't change the categories. You may write the check once and share it across several hooks:

```rs title="src/admin/resources/menu.rs"
impl CategoryResource {
    async fn check_menu() -> laravel::Result<()> {
        if cache::has("storefront.publishing").await? {
            return Err(laravel::abort_with(
                409,
                "Wait for the menu to finish publishing.",
            ));
        }
        Ok(())
    }
}
```

`before_create` runs before a record is created, and `before_save` before it's updated. `before_save` receives the stored record before Halogen applies the changes.

For a [reorderable table](../tables/reordering.md), `before_reorder` receives the categories in the requested order, before Halogen writes their positions:

```rs title="src/admin/resources/menu.rs"
async fn before_create(_input: &(), _user: &User) -> laravel::Result<()> {
    Self::check_menu().await
}

async fn before_save(
    _category: &Category,
    _input: &(),
    _user: &User,
) -> laravel::Result<()> {
    Self::check_menu().await
}

async fn before_reorder(
    _categories: &[Category],
    _user: &User,
) -> laravel::Result<()> {
    Self::check_menu().await
}
```

## Working with the saved record

`after_create` and `after_save` receive the saved record. Its related records, such as the items of a [repeater](../forms/repeater.md), are stored by then, so you may add them up here. After a reorder, `after_reorder` receives the categories with their saved positions.

An after hook may run before the transaction commits. If you send mail, dispatch a job or call another service, use `db::after_commit` to wait until the change is certain. For example, you may clear the cached menu:

```rs title="src/admin/resources/menu.rs"
impl CategoryResource {
    async fn refresh_menu() -> laravel::Result<()> {
        db::after_commit(async || {
            cache::forget("storefront.menu").await?;
            Ok(())
        })
        .await
    }
}
```

Then call this function from each hook:

```rs title="src/admin/resources/menu.rs"
async fn after_create(
    _category: &Category,
    _input: &(),
    _user: &User,
) -> laravel::Result<()> {
    Self::refresh_menu().await
}

async fn after_save(
    _category: &Category,
    _input: &(),
    _user: &User,
) -> laravel::Result<()> {
    Self::refresh_menu().await
}

async fn after_reorder(
    _categories: &[Category],
    _user: &User,
) -> laravel::Result<()> {
    Self::refresh_menu().await
}
```

### After deletion

The `after_delete` hook receives the deleted record as it was before the deletion. For example, you may clear the cached catalog when an admin removes a product:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::{cache, db};

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    async fn after_delete(_product: &Product, _user: &User) -> laravel::Result<()> {
        db::after_commit(async || {
            cache::forget("storefront.catalog").await?;
            Ok(())
        })
        .await
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).sortable().searchable()])
    }
}
```

## Rolling back a failed write

When the user submits a form, Halogen works in this order:

1. It checks permission. For an update, it also checks the [form lock](editing-records.md#locking-the-form) and any [submitted version](#stale-saves).
2. It validates the fields and calls the hook that changes the validated values.
3. It runs the before hook, writes the record and saves its related values. A record that this one belongs to is saved first.
4. It runs the after hook. An edit that changes the record dispatches [`RecordUpdated`](../reference/events.md).

An error stops the operation. If the write runs in a transaction, even an error in an after hook undoes it. Outside a transaction, an error can't undo a write that already succeeded.

By default, Halogen only opens a transaction for operations that need one, such as an update with a version. To use one for every create, save and delete in the panel, call `database_transactions`:

```rs title="src/admin/mod.rs"
.database_transactions()
.resource_create_page_redirect(RedirectPage::Index)
.resource_edit_page_redirect(RedirectPage::Index)
```

You may leave a resource out using `database_transactions = false`. If the panel doesn't use them, `database_transactions = true` turns them on for one resource. Operations that need a transaction still use one:

```rs title="src/admin/resources/tags.rs"
#[halogen::resource(model = Tag, policy = TagPolicy, database_transactions = false)]
```

## Replacing a write

If changing a few values isn't enough, you may write to the database yourself. Halogen still checks permission, validates the form, runs the hooks around your write and records the change.

### Creating a record

The `create_record` method replaces the insert. It receives the validated `FormData`, the form's [extra input](#reading-extra-input) and the user. Return the record you created so Halogen can open its page. In this example, the store assigns the next order number on the server:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{DateTimePicker, Form, FormData, Select, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::create;
use laravel::time::Timestamp;

use crate::models::{Customer, Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    /// An order entered by the team takes the next number, as the store's own orders
    /// do.
    async fn create_record(
        data: FormData<Order>,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<Order> {
        create!(Order {
            customer_id: data.get(Order::customer_id).unwrap_or_default(),
            number: next_number().await?,
            total: data.get(Order::total).unwrap_or_default(),
            shipping_country: data.get(Order::shipping_country).unwrap_or_default(),
            placed_at: data.get(Order::placed_at).unwrap_or_else(Timestamp::now),
        })
        .await
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total)
                .prefix("$")
                .required()
                .min_value(0.0),
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}

/// The number after the last order's.
async fn next_number() -> laravel::Result<String> {
    let last = Order::query().order_by(Order::id.desc()).first().await?;
    let last = last
        .and_then(|order| order.number.parse::<u64>().ok())
        .unwrap_or(10_000);
    Ok((last + 1).to_string())
}
```

:::warning
Two people who place orders at the same time can read the same last number. If this can happen in your store, take the number from a database sequence or a locked counter, and add a unique index.
:::

### Updating a record

The `save_record` method replaces the update. Here the form only edits a tag's name, and the store updates the slug when the name changes:

```rs title="src/admin/resources/tags.rs"
async fn save_record(
    mut tag: Tag,
    data: FormData<Tag>,
    _input: &(),
    _user: &User,
) -> laravel::Result<Tag> {
    if let Some(name) = data.get(Tag::name) {
        tag.update().slug(name.slug()).name(name).await?;
    }
    Ok(tag)
}
```

The method takes the stored record, the validated `FormData`, the extra input and the user. Return the saved record.

### Deleting a record

The `delete_record` method replaces the delete. For example, your orders may have to keep pointing to the customer's row. Instead of deleting it, the store may erase the customer's personal data:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::update;

use crate::models::{Customer, CustomerPolicy, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    /// Erases the customer's personal data and keeps the row that their orders point
    /// to.
    async fn delete_record(
        mut customer: Customer,
        _user: &User,
    ) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer {
            name: "Erased customer".to_owned(),
            email,
            phone: None
        })
        .await
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required().max_length(255)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).sortable().searchable()])
    }
}
```

Even on a resource with soft deletes, the customer stays out of the trash unless your code sets the deletion time.

### Changing one action

You may also replace the write of a single button. In a [relation manager](managing-relationships.md), use `CreateAction::create_with` for the create button and `EditAction::save_with` for the Edit modal. The function takes what `create_record` or `save_record` takes, the extra input included.

Here the manager makes a slug when your team adds a tag to a product. Renaming the tag from the product keeps its slug:

```rs title="src/admin/resources/tags.rs"
#[halogen::relation_manager(relationship = Product::tags, record_title_attribute = Tag::name)]
impl halogen::RelationManagerHooks for TagsRelationManager {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components([TextInput::new(Tag::name).required()])
    }
    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns([TextColumn::new(Tag::name)])
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
            .add_with::<CreateAction>(CreateAction::create_with(Self::create_tag))
            .add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add_with::<EditAction>(EditAction::save_with(Self::rename_tag))
            .add::<DetachAction>()
    }
}

impl TagsRelationManager {
    async fn create_tag(
        data: FormData<Tag>,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<Tag> {
        let name = data.get(Tag::name).unwrap_or_default();
        let slug = name.slug();
        create!(Tag { name, slug }).await
    }

    async fn rename_tag(
        mut tag: Tag,
        data: FormData<Tag>,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<Tag> {
        if let Some(name) = data.get(Tag::name) {
            tag.update().name(name).await?;
        }
        Ok(tag)
    }
}
```

Replacing the Edit button's save also works on a [simple resource](listing-records.md#simple-resources). If Edit opens a separate page, use `save_record` on the resource instead.

For the Delete button of a record, use `DeleteAction::delete_with`. A record may have this button on its row and in the header of its pages. Here both erase the customer's contact details. Deleting a selection still removes the customers:

```rs title="src/admin/resources/customers.rs"
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::update;

use crate::models::{Customer, CustomerPolicy, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase)),
        )
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<ViewAction>()
            .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase))
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required().max_length(255)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).sortable().searchable()])
    }
}

impl CustomerResource {
    async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer {
            name: "Erased customer".to_owned(),
            email,
            phone: None
        })
        .await
    }
}
```

All of a record's Delete buttons send the same request, so they must all delete in the same way. Otherwise, the panel doesn't start. Remember the Edit page: its header has a Delete button until you declare `edit_header_actions`.

Give each button the same function. Halogen can't compare two function pointers or two closures that capture values, so it refuses them. If no button should delete the usual way, use `delete_record` on the resource.

## Checking for concurrent edits

If two people edit the same record, Halogen notices before it runs the save hooks. See [handling conflicting edits](editing-records.md#stale-saves) to use a save counter, check an action's version and test what happens to the second save.

## Available methods

Choose the hook for the operation and the values you need.

| Option | Method | Does |
|---|---|---|
| Fill | `mutate_before_fill` | Change the starting values without saving them. |
| Validated input | `mutate_before_create`, `mutate_before_save` | Change the values before a write. |
| Values | `FormData::get`, `insert` | Read and change submitted fields. |
| Extra input | `input` | Read form values outside the model. |
| Hidden value | `Hidden::fill_on_create` | Supply a value on creation. |
| Create | `before_create`, `after_create` | Check creation or use the created record. |
| Save | `before_save`, `after_save` | Work with the stored or saved record. |
| Delete | `before_delete`, `after_delete` | Run before or after deletion. |
| Order | `before_reorder`, `after_reorder` | Check the requested order or read saved positions. |
| Transactions | `database_transactions` | Set the panel default or opt out. |
| Commit | `db::after_commit` | Wait for a successful commit. |
| Resource | `create_record`, `save_record`, `delete_record` | Replace a model operation. |
| One action | `create_with`, `save_with`, `delete_with` | Replace a manager's creation, a modal save or what the Delete buttons do. |
