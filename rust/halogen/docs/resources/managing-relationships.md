# Managing Relationships

List, create, attach and associate related records on the pages of the record that owns them.

## Introduction

A relation manager is a table of related records on the Edit and View pages of their owner. Your team opens a customer and finds that customer's orders below the form. They can add, edit and delete orders there without leaving the page.

If you need something smaller or larger, use another tool:

- To choose one related record in a form, use a [relationship select](../forms/relationship-select.md).
- To edit a few short rows with their owner, use a [repeater](../forms/repeater.md).
- To give each related record its own pages, use a [nested resource](nested-resources.md).

## Creating a relation manager

The `make:halogen-relation-manager` command writes a manager for a relationship. Give it the owner's model and the relationship's name:

```sh
laravel make:halogen-relation-manager Customer orders
```

The command reads the related model and its table, and fills in the form and the columns. Run your migrations first.

A manager has its own `form` and `table`, which work like those of a resource. Add the manager to its owner by calling `add` in `relation_managers`:

```rs title="src/admin/relation_managers/orders.rs" preview="The orders of a customer with their number, status, total and date, under a New order button."
use halogen::Icon;
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy, Order};

#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number,
    icon = Icon::ShoppingCart
)]
impl halogen::RelationManagerHooks for OrdersRelationManager {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .max_length(20)
                .unique(),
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
        table.columns((
            TextColumn::new(Order::number).prefix("#").searchable(),
            TextColumn::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors(),
            TextColumn::new(Order::total).money("USD"),
            TextColumn::new(Order::placed_at).date_time().sortable(),
        ))
    }
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required().max_length(255)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).searchable()])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<OrdersRelationManager>()
    }
}
```

The `relationship` argument names the relationship on the owner's model. It may be `has_many`, `has_one`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` or `morphed_by_many`.

By default, the header has a create button, and each row has **Edit** and **Delete**. The forms open over the page. Clicking a row opens the same form as its **Edit** button, or as its **View** button if there's no **Edit**. Without either, it does nothing. An order created here belongs to the customer, so the form needs no customer field.

**View** shows the related record as its own View page does, so an order opens with the [infolist](../infolists/index.md) of the orders' resource. If that resource has no infolist, **View** shows the manager's form with every field read-only. A form that also writes [a join row](#show-the-join-rows-columns) always shows, since the infolist can't hold those fields.

You must also register a resource for the related model in the panel. The manager uses that resource's scope and policy, so your team sees the same orders here as on the Orders list. It doesn't run that resource's lifecycle hooks. It has [its own](#running-code-around-a-write).

### Changing the names and inputs

The attribute also accepts `user`, `input`, `version`, `database_transactions`, `without_version_check` and `without_projection`. They do the same as [on a resource](index.md). To rename the related records in buttons and messages, call `model_label` and `plural_model_label` on the manager's table.

A relationship select in the form may [create and edit its options](../forms/relationship-select.md#creating-a-record-from-the-select), and [choose from a table](../forms/relationship-select.md#choosing-a-record-from-a-table).

### Taking files

The form may take [files](../forms/file-upload.md). The manager keeps and deletes them the way the resource's own form does:

```rs title="src/admin/relation_managers/products.rs" preview="The form of a product under its supplier, with the name Aria Wireless Headphones and a manual, aria-manual.pdf."
fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required().max_length(255),
        FileUpload::new(Product::manual)
            .disk("public")
            .directory("manuals")
            .accepted_file_types(["application/pdf"]),
    ))
}
```

Put the file field in the related resource's form too, so its files are deleted when someone deletes the record on that resource's own page.

The modals of the manager's own actions take no file. If you need one there, use a nested resource and [show its list on the parent's page](nested-resources.md#list-the-records-in-a-relation-manager).

## Deciding who can use a manager

The manager only appears if the user may list the related records. The page then decides what they can do:

- On Edit, they may use every button that the policy of the related model allows.
- On View, they may look at a record, export, and run your own actions. The built-in buttons that write, such as create, edit, delete and attach, are left out.

The user also needs access to the owner: `update` on the customer for Edit, and `view` for View.

Your own actions show on View because each one checks its own permission. For example, a support agent who may not edit a customer can still open them and mark one of their orders as shipped, if the policy of the order allows it. To keep an action off View, refuse it in its policy.

### Writing from the View page

If your team should also create, edit and delete from View, use `without_read_only`:

```rs title="src/admin/resources/customers.rs"
fn relation_managers(
    managers: RelationManagers<CustomerResource>,
) -> RelationManagers<CustomerResource> {
    managers.add_with::<Orders>(|orders| orders.without_read_only())
}
```

The policy of the related model still decides each write. A user who may only view the customer can then change the orders that the policy allows.

## Changing the title and icon

By default, the title comes from the relationship's name. You may change it using `title`, and add an icon using `icon`:

```rs title="src/admin/relation_managers/orders.rs"
#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number,
    title = "Purchases",
    icon = Icon::ShoppingBag
)]
```

## Showing several managers

A single manager appears as a section below the form. Several managers appear as tabs, in the order you add them:

```rs title="src/admin/resources/customers.rs"
fn relation_managers(
    managers: RelationManagers<CustomerResource>,
) -> RelationManagers<CustomerResource> {
    managers.add::<Orders>().add::<ItemsRelationManager>()
}
```

To link to a tab, add its relationship to the address, such as `?relation=orders`.

### Loading a table with the page

A manager loads its table when the user first scrolls to it or opens its tab. To send the orders with the page, use `eager`. The page then waits for that query.

You may also leave a manager out of one page using `hidden_on`. Pass both to `add_with`, which configures a manager as you add it. Here, the items only appear on View:

```rs title="src/admin/resources/customers.rs"
fn relation_managers(
    managers: RelationManagers<CustomerResource>,
) -> RelationManagers<CustomerResource> {
    managers
        .add_with::<Orders>(|orders| orders.eager())
        .add_with::<ItemsRelationManager>(|items| {
            items.hidden_on(Operation::Edit)
        })
}
```

Managers never appear on Create, because the owner doesn't exist yet.

### Grouping managers in one tab

You may put several managers under one tab using `RelationGroup::new` and `group`. It may have an `icon` too:

```rs title="src/admin/resources/customers.rs"
fn relation_managers(
    managers: RelationManagers<CustomerResource>,
) -> RelationManagers<CustomerResource> {
    managers.group(
        RelationGroup::new("Sales")
            .icon(Icon::ShoppingCart)
            .add::<Orders>()
            .add_with::<ItemsRelationManager>(|items| items.eager()),
    )
}
```

### Placing the form in a tab

If the form is long, your team has to scroll past it to reach the orders. You may make the form the first tab instead using `combine_with_form_tabs`:

```rs title="src/admin/resources/customers.rs"
fn relation_managers(
    managers: RelationManagers<CustomerResource>,
) -> RelationManagers<CustomerResource> {
    managers.combine_with_form_tabs().add::<Orders>()
}
```

### Counting records on the tab

You may show a count beside the title using `badge`. This example shows no badge for a customer without orders:

```rs title="src/admin/relation_managers/orders.rs"
async fn badge(customer: &Customer) -> laravel::Result<Option<Badge>> {
    let orders = customer.orders().count().await?;
    Ok((orders > 0).then(|| Badge::new(orders)))
}
```

Halogen doesn't apply the related resource's scope to this query. If the scope hides some orders from the user, add the same condition to the count. If the query fails, the tab shows no badge and Laravel reports the error.

### Hiding a manager for some owners

To show a manager for only some owners, return a boolean from `is_visible`. It receives the owner:

```rs title="src/admin/relation_managers/orders.rs"
fn is_visible(customer: &Customer) -> bool {
    customer.deleted_at.is_none()
}
```

A hidden manager also refuses requests sent to it directly.

## Attaching existing records

In a many-to-many relationship, both records already exist and a join table links them. For example, a supplier sells many products, and a product may come from several suppliers:

```rs title="src/models/supplier.rs"
use laravel::model::{BelongsToMany, join_row, model};
use laravel::time::Timestamp;

use crate::models::Product;

/// A company the shop buys stock from.
#[model]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub products: BelongsToMany<Product, Supply>,
}

/// The row of `product_supplier` that links a supplier to a product it delivers.
#[join_row(table = "product_supplier")]
pub struct Supply {
    /// Whether the shop orders the product from this supplier first.
    #[default]
    pub preferred: bool,
    /// How many days the supplier's deliveries take.
    pub lead_time_days: Option<i32>,
}
```

`AttachAction` adds a button above the table, so your team can choose a product to link. `DetachAction` removes one link, and `DetachBulkAction` removes the selected ones:

```rs title="src/admin/relation_managers/products.rs" preview="The Attach dialog over the products of a supplier, with a select to choose a product."
use halogen::action::{
    Actions, AttachAction, BulkActions, DetachAction, DetachBulkAction,
};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};

use crate::models::Product;

#[halogen::relation_manager(
    relationship = Supplier::products,
    record_title_attribute = Product::name
)]
impl halogen::RelationManagerHooks for ProductsRelationManager {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextColumn::new(Product::stock).numeric(0),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
    }
}
```

The select shows each product by its `record_title_attribute`, so you need one to attach records.

Detaching asks for confirmation. It removes the link and keeps the product. To attach or detach a product, the user needs permission to update it.

The same actions work with a polymorphic join table, where each link also holds the owner's type.

### Searching other columns

By default, the select searches the record's title and loads its options as the user types. You may choose other columns using `search_columns`, and load the first options when the dialog opens using `preload`:

```rs title="src/admin/relation_managers/products.rs"
fn header_actions(
    actions: HeaderActions<ProductsRelationManager>,
) -> HeaderActions<ProductsRelationManager> {
    actions.add_with::<AttachAction>(|attach| {
        attach
            .preload()
            .search_columns([Product::sku, Product::name])
    })
}
```

### Limiting the choices

You may narrow the options using `scope`. The server checks this too, so nobody can attach a record that the query doesn't find:

```rs title="src/admin/relation_managers/products.rs"
fn header_actions(
    actions: HeaderActions<ProductsRelationManager>,
) -> HeaderActions<ProductsRelationManager> {
    actions.add_with::<AttachAction>(|attach| {
        attach.scope(|products: Builder<Product>| {
            products.filter(Product::status.eq(ProductStatus::Active))
        })
    })
}
```

### Choosing from a table

If a name isn't enough to choose the right product, you may show the related resource's table in the dialog using `pick_from_table`. Your team can then search, sort and filter it. A table needs more room, so make the dialog wider using `modal_width`:

```rs title="src/admin/relation_managers/products.rs"
fn header_actions(
    actions: HeaderActions<ProductsRelationManager>,
) -> HeaderActions<ProductsRelationManager> {
    actions.add_with::<AttachAction>(|attach| {
        attach.pick_from_table().modal_width(Width::FourExtraLarge)
    })
}
```

### Attaching a record twice

By default, the select leaves out records that are already attached. If two links to one record mean something in your application, offer them all using `allow_duplicates`:

```rs title="src/admin/relation_managers/products.rs"
fn header_actions(
    actions: HeaderActions<ProductsRelationManager>,
) -> HeaderActions<ProductsRelationManager> {
    actions.add_with::<AttachAction>(|attach| attach.allow_duplicates())
}
```

The join table must allow this too. If it has a unique index on the two keys, the database refuses the second link.

### Storing details about the link

A join table may hold more than two keys. In this store, each link also has the supplier's lead time and whether the store orders from it first.

You may ask for those values when your team attaches a product, using `join_row_form`. Show them in the table using `TextColumn::join_row` and `IconColumn::join_row`. The edit action lets your team change them later:

```rs title="src/admin/relation_managers/products.rs" preview="The Attach dialog with a product select, a Preferred toggle and a lead time in days."
fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name).searchable(),
        IconColumn::join_row(Supply::preferred).boolean(),
        TextColumn::join_row(Supply::lead_time_days).suffix(" days"),
    ))
}

fn join_row_form(form: Form<Supply>) -> Form<Supply> {
    form.components((
        Toggle::new(Supply::preferred),
        TextInput::new(Supply::lead_time_days)
            .min_value(0)
            .suffix("days"),
    ))
}

fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add::<AttachAction>()
}

fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::name).required().max_length(255)])
}

fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.add::<EditAction>().add::<DetachAction>()
}
```

The same fields appear in the edit form, below those of the product. Both parts are saved together, and the [check for stale saves](editing-records.md#stale-saves) covers both.

There are a few limits:

- The header needs the attach action, since that's where the values are first asked for.
- The product's own form can't have a field named `join_row`.
- Your team can't sort or search the table by a column of the link.
- The link's form can't have file uploads, relationship selects, unique rules or fields that call the server while your team types.

If each pair may exist only once, add a unique index to the join table.

## Associating existing records

In a one-to-many relationship, the related record holds the owner's key. `AssociateAction` lets your team give an existing record to this owner. In this example, an order moves to the teammate who took it by phone:

```rs title="src/admin/relation_managers/phone_orders.rs"
use halogen::action::{
    Actions, AssociateAction, BulkActions, DissociateAction, DissociateBulkAction,
};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};

use crate::models::Order;

/// A member of the team, with the orders they took by phone.
#[model(table = "users")]
pub struct Teammate {
    pub id: i64,
    pub name: String,

    #[has_many(foreign_key = "user_id")]
    pub phone_orders: HasMany<Order>,
}

#[halogen::relation_manager(
    relationship = Teammate::phone_orders,
    foreign_key = Order::user_id,
    record_title_attribute = Order::number
)]
impl halogen::RelationManagerHooks for PhoneOrdersRelationManager {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).searchable(),
            TextColumn::new(Order::total).money("USD"),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AssociateAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DissociateAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DissociateBulkAction>()
    }
}
```

`DissociateAction` and `DissociateBulkAction` clear the key and keep the order, so the column must accept null. To keep some records with their owner, [show the action on the others only](../actions/built-in-actions.md#showing-it-on-some-records).

Set `foreign_key` to `Order::user_id`, the column that stores the teammate's key. The record's title is required here too.

The dialog has the same options as the attach dialog, except `allow_duplicates`.

Your team needs permission to update each record they associate or dissociate. If the form of the related resource has a field for the owner's key, they must be allowed to change that field too.

### Associating through a polymorphic relationship

A polymorphic relationship stores the owner's type beside its key. For example, a note may belong to a supplier or to another kind of record:

```rs title="src/models/note.rs"
use laravel::model::{MorphMany, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;

/// What the team keeps notes on.
#[morph]
pub enum Notable {
    Supplier(Supplier),
}

/// A note of the team's, on a supplier, or on nothing until someone files it.
#[model]
pub struct Note {
    pub id: i64,
    pub body: String,
    pub notable_type: Option<MorphType<Notable>>,
    pub notable_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub notable: MorphTo<Option<Notable>>,
}

#[model]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Note::notable)]
    pub notes: MorphMany<Note>,
}
```

The same actions write both columns, and dissociating clears both. Name the relationship in `morph_to` in place of `foreign_key`:

```rs title="src/admin/relation_managers/notes.rs"
use halogen::action::{
    Actions, AssociateAction, CreateAction, DissociateAction, EditAction,
};
use halogen::form::{Form, Textarea};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};

#[halogen::relation_manager(
    relationship = Supplier::notes,
    morph_to = Note::notable,
    record_title_attribute = Note::body
)]
impl halogen::RelationManagerHooks for NotesRelationManager {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components([Textarea::new(Note::body).required().max_length(2000)])
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((
            TextColumn::new(Note::body).limit(80).searchable(),
            TextColumn::new(Note::created_at).date_time().sortable(),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>().add::<AssociateAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DissociateAction>()
    }
}
```

## Listing records through another relationship

A customer has no direct link to the items they bought, because the items belong to orders. A `has_many_through` relationship reaches them, and a manager can list them:

```rs title="src/admin/relation_managers/items.rs" preview="Everything a customer bought, with the product, the order, the quantity and the price."
use halogen::action::{Actions, ViewAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderItem, Product};

#[halogen::relation_manager(relationship = Customer::items)]
impl halogen::RelationManagerHooks for ItemsRelationManager {
    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components([TextInput::new(OrderItem::quantity).required().min_value(1)])
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::product, Product::name)
                .label("Product")
                .searchable(),
            TextColumn::relationship(OrderItem::order, Order::number)
                .label("Order")
                .prefix("#"),
            TextColumn::new(OrderItem::quantity).numeric(0),
            TextColumn::new(OrderItem::unit_price).money("USD"),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>()
    }
}
```

This manager has no create button by default, because Halogen can't tell which order should receive the item.

To offer one, ask for the order in the form. Then add `CreateAction` and write the item yourself in `create_record`:

```rs title="src/admin/relation_managers/items.rs"
fn form(form: Form<OrderItem>) -> Form<OrderItem> {
    form.components((
        Select::relationship(OrderItem::order_id, Order::number).required(),
        Select::relationship(OrderItem::product_id, Product::name).required(),
        TextInput::new(OrderItem::quantity).required().min_value(1),
        TextInput::new(OrderItem::unit_price).required(),
    ))
}

fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add::<CreateAction>()
}

async fn create_record(
    data: FormData<OrderItem>,
    _input: &(),
    _user: &User,
) -> laravel::Result<OrderItem> {
    create!(OrderItem {
        order_id: data.get(OrderItem::order_id).unwrap_or_default(),
        product_id: data.get(OrderItem::product_id).unwrap_or_default(),
        quantity: data.get(OrderItem::quantity).unwrap_or_default(),
        unit_price: data.get(OrderItem::unit_price).unwrap_or_default(),
    })
    .await
}
```

You may also replace the write of one button using `create_with` on the create action.

## Choosing the buttons

You may choose a manager's buttons in three places:

- `header_actions` sets the buttons above the table.
- `record_actions` sets the buttons on each row.
- `toolbar_actions` sets the buttons for selected rows. There are none by default.

Your list replaces the default buttons, so name each one you want to keep. This manager adds **Mark as shipped** before **Edit** and **Delete**:

```rs title="src/admin/relation_managers/orders.rs"
use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::actions::MarkAsShipped;
use crate::models::{Customer, Order};

#[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
impl halogen::RelationManagerHooks for OrdersRelationManager {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<MarkAsShipped>()
            .add::<EditAction>()
            .add::<DeleteAction>()
    }
}
```

The action is the one from the order's own list, because it names the model and not a table. An action on a row can't download a file here.

### Linking a row to its page

If the related records have pages of their own, you may send a click on a row there. Use `record_url_with` on the manager's table, as [on a list](../tables/layout.md#choosing-what-a-click-does).

### Opening the form in a slide-over

The create, edit, attach and associate dialogs open in the middle of the page. You may open one from the side using `slide_over`, and set its width using `modal_width`:

```rs title="src/admin/relation_managers/orders.rs" preview="The form to create an order, in a panel at the side of the page."
fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add_with::<CreateAction>(|create| {
        create.slide_over().modal_width(Width::Large)
    })
}
```

### Exporting and importing

A manager has its own `export` and `import`. A file then only has this owner's records. See [exporting](exporting.md) and [importing](importing.md) for their options.

The default header includes the two buttons. If you set `header_actions`, add `add_export` and `add_import` to it.

## Running code around a write

A manager has the same [lifecycle hooks](lifecycle-hooks.md) as a resource. They only run for writes made here. For example, you may record who added an order and change the message they see:

```rs title="src/admin/relation_managers/orders.rs"
async fn mutate_before_create(
    data: &mut FormData<Order>,
    _input: &(),
    user: &User,
) -> laravel::Result<()> {
    data.insert(Order::user_id, user.id);
    Ok(())
}

fn created_notification(order: &Order) -> Option<Notification> {
    Some(
        Notification::new(format!("Order {} added", order.number))
            .status(Status::Success),
    )
}
```

You may also replace a write. The update goes through `save_record`, and the delete through `delete_record`. To change the message after a write, use `created_notification` and `saved_notification`.

### Adding validation rules

Rules on a field work as usual. If a rule depends on the user or the record, return it from `rules`:

```rs title="src/admin/relation_managers/orders.rs"
fn rules(_user: &User, _order: Option<&Order>) -> Rules<Order> {
    Rules::new().field(Order::number, [Rule::not_one_of(["TEST"])])
}
```

### Locking a record's form

You may stop your team from editing some records using `form_locked`. Return the reason, which appears above the form. A locked record can't be associated or dissociated either:

```rs title="src/admin/relation_managers/orders.rs"
async fn form_locked(order: &Order, _user: &User) -> Option<String> {
    (order.status == OrderStatus::Delivered)
        .then(|| "This order was delivered, so it can't change.".to_owned())
}
```

## Available methods

These methods build a relation manager and place it on its owner's pages.

| Option | Method | Does |
|---|---|---|
| Relationship | `relationship` | Choose the related records. |
| Registration | `relation_managers`, `add`, `add_with` | Add managers in the order of their tabs. |
| Fields and columns | `form`, `table` | Build the manager's form and table. |
| Tab | `title`, `icon` | Change the title and icon. |
| Count | `badge` | Show a badge beside the title. |
| Visibility | `is_visible`, `hidden_on` | Hide the manager for some owners or on one page. |
| View page | `without_read_only` | Let your team create, edit and delete from the owner's View page. |
| Loading | `eager` | Send the table with the page. |
| Group | `group`, `RelationGroup` | Place several managers in one tab. |
| Form tab | `combine_with_form_tabs` | Make the form the first tab. |
| Record title | `record_title_attribute` | Name a related record in selects and messages. |
| Buttons | `header_actions`, `record_actions`, `toolbar_actions` | Choose the buttons in each place. |
| Attach | `AttachAction`, `DetachAction`, `DetachBulkAction` | Add and remove many-to-many links. |
| Associate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | Set and clear the owner's key. |
| Owner's key | `foreign_key`, `morph_to` | Name the columns that associating writes. |
| Choices | `preload`, `search_columns`, `scope`, `query_with`, `pick_from_table` | Change how your team finds a record. |
| Repeated links | `allow_duplicates` | Offer records that are already attached. |
| Dialog | `slide_over`, `modal_width` | Change the dialog's position and width. |
| Link form | `join_row_form` | Edit the columns of the join table. |
| Link columns | `TextColumn::join_row`, `IconColumn::join_row` | Show the columns of the join table. |
| Create | `create_with`, `create_record` | Replace the write that creates a record. |
| Save and delete | `save_record`, `delete_record` | Replace the write that updates or deletes a record. |
| Messages | `created_notification`, `saved_notification` | Change the message after a write. |
| Files | `export`, `import` | Export and import this owner's records. |
| Rules | `rules` | Add validation that depends on the user or the record. |
| Lock | `form_locked` | Make a record read-only with a reason. |
