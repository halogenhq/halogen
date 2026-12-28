# Authorization

Decide what each user may do, which records they may reach, and which fields they may see or change.

## Introduction

Once a user is in your panel, you decide what they may do there. Each resource has a policy, with one method for each operation. In this example, everyone may list the products, and only an admin may change them:

```rs title="src/models/product.rs"
use laravel::auth::{Access, policy};

use crate::models::{Product, User};

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
}

/// Whether the user may change the catalog, which only admins do.
fn keeps_catalog(user: &User) -> Access {
    if user.is_admin() {
        Access::allow()
    } else {
        Access::deny("Only an admin changes the catalog.")
    }
}
```

You pass the policy to the resource, with `policy = ProductPolicy`. Halogen then hides the buttons that a user may not press. It asks the policy again on the server, so sending the request by hand is refused too.

The answer may change while a user is working. If they lose the right to edit while a form is open, the save fails.

A policy is one of three tools, and you may use them together:

- A **policy** decides what a user may do with a record.
- A **scope** decides which records exist for them at all.
- A **field rule** decides which values they see, and which they may change.

To choose who may open the panel in the first place, read about [panel access](index.md). For every question that a policy may answer, read the [policies page](policies.md).

## Writing a policy

### Checking the record

Some answers depend on the record. For example, an order may only ship while it is still open. The policy receives the order, so you may look at it:

```rs title="src/models/order.rs"
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes an order.")
        }
    }

    /// Hands an order to the carrier, once it has been paid for or packed.
    pub fn ship(_user: &User, order: &Order) -> Access {
        if order.status.is_open() {
            Access::allow()
        } else {
            Access::deny("Only a pending or processing order ships.")
        }
    }
}
```

The last method, `ship`, isn't one that Halogen knows. You call it from the `authorize` method of the [action](../actions/index.md) that ships the order.

When a user selects several records, such as ten orders to delete, Halogen checks each one. If your policy queries the database, it does so once for each record.

### Explaining a refusal

You may answer with a plain yes or no. To tell the user why, answer with `Access::deny` and a sentence, as in the examples above. The user reads it when they try.

How the answer looks depends on the request:

| The user | Gets |
|---|---|
| Opens a page | An error page with your sentence and the status `403`. |
| Saves a create or an edit form | A redirect back to the form, with your sentence in a toast. They keep what they typed. |
| Runs an action, such as **Delete** | An error page with your sentence and the status `403`. If the action [changes the row right away](../actions/results-and-undo.md#optimistic), the page stays open, the row goes back and a toast shows your sentence. |
| Sends a request to the [HTTP API](../ai-and-api/http-api.md) | A `403` with your sentence in `detail`. |

So a test of a refused save checks for a redirect, and that nothing changed in the database. To get the error page for a save too, [turn the toasts off](../panels/index.md#errors).

If the user shouldn't know that the record exists, use `Access::deny_as_not_found`. A `404` then takes the place of the `403`, and a refused save says that the record is gone. Nobody reads your sentence.

While `APP_DEBUG` is on, the error page of a resource also names the method to check, such as `OrderPolicy::view_any`. A rule of the whole panel may have refused before the method ran. With `APP_DEBUG=false`, the browser gets no name.

A policy method may be async, and it may return a `bool`, an `Access`, or a `Result` of either.

## Limiting the records a user reaches

### Changing the query

Sometimes a user shouldn't see a record at all. You may narrow the resource's query using the `query` method. In this example, archived products only exist for the admins:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    /// Archived products are the admins' to see: to the staff they don't exist.
    fn query(
        query: Builder<Product>,
        user: Option<&User>,
        _: &(),
    ) -> Builder<Product> {
        let Some(user) = user else {
            return halogen::reaches_nothing(query);
        };
        query.when(!user.is_admin(), |query| {
            query.filter(Product::status.ne(ProductStatus::Archived))
        })
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

The list, the search, every page of a record and every save start from this query. If a user opens the address of a record outside it, they get a `404`.

A filter or a tab isn't a scope. It only helps a user find records, and they may remove it.

The scope also applies to selects. If another form picks a product, it only offers the products that the user may reach. Halogen checks this again on save, so sending the ID of another product is refused. For this to work, register the product resource in the same panel.

### Using the scope in your own code

If you count or report on records yourself, start from the resource's `scoped_query` method. A query on the model would also count the records that the user can't see:

```rs title="src/admin/stock.rs"
use crate::admin::resources::ProductResource;
use crate::models::{Product, User};

/// The products the user sees that are running out.
pub async fn running_out(user: &User) -> laravel::Result<u64> {
    ProductResource::scoped_query(user)?
        .filter(Product::stock.lt(10))
        .count()
        .await
}
```

Some functions receive no user, such as the one that searches a select on the server. In a request of the panel, `halogen::user::<User>().await?` returns the user who made it.

If your code is generic and knows the model alone, call `scoped_query::<Product>(&user)?` on the panel that `halogen::panel` returns.

If the resource belongs to a [tenant](tenancy.md), call this method inside the tenant's pages. It then only returns that tenant's records.

This query ignores what the user searched or filtered on the list. In a widget, you may use `Context::scope` for the scope and `table_query` for the list's filters, as the [widgets page](../widgets/index.md) shows.

## Limiting the fields

### Hiding a field

A user may read a customer without seeing their phone number. You may hide a field from some users using the `visible_for` method:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use laravel::auth::policy;

use crate::models::{Customer, User};

pub struct ContactDetailsPolicy;

#[policy]
impl ContactDetailsPolicy {
    /// The staff ship to a customer's address; only an admin calls them.
    pub fn view_phone(user: &User) -> bool {
        user.is_admin()
    }
}

fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        TextInput::new(Customer::name).required().max_length(255),
        TextInput::new(Customer::phone)
            .tel()
            .max_length(32)
            .visible_for(ContactDetailsPolicy::view_phone),
    ))
}
```

The value never leaves the server, so the user can't find it in the page's source either. If the phone number is also a column of the table or an entry of the View page, call the same method there.

:::warning
Other ways of hiding a field only change how the page looks. A column that disappears on a phone, or a field that depends on [another field](../forms/conditional-fields.md), still sends its value.
:::

### Making a field read-only

If a user may see a value but not change it, use the `editable_for` method. In this example, the staff see the status, and don't see the shipping date:

```rs title="src/admin/resources/orders.rs" preview="An order form as the staff see it: a Number field, a locked Status field, and no shipping date."
use halogen::form::{DateTimePicker, Form, Select, TextInput};

use crate::models::{Order, User};

fn sets_status(user: &User) -> bool {
    user.is_admin()
}

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        TextInput::new(Order::number).required().max_length(20),
        Select::new(Order::status)
            .enum_options()
            .editable_for(sets_status),
        DateTimePicker::new(Order::shipped_at).visible_for(sets_status),
    ))
}
```

If a request changes a field that the user may not change, Halogen ignores that value. It isn't validated or saved, and on the Create page the field's default isn't saved either. This stays so if you call `dehydrated_when_hidden` on the field.

### Hiding several fields

You may put the fields in a section, and call `visible_for` once on the section:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{DateTimePicker, Form, Section, Select};

use crate::models::{Order, User};

fn sets_status(user: &User) -> bool {
    user.is_admin()
}

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Section::new("Shipment").visible_for(sets_status).schema((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at),
    ))])
}
```

### Setting a value on the server

Some values shouldn't come from the browser, such as the time an order was placed. The `Hidden::fill_on_create` method sets the value as the record is created:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, Hidden};

use crate::models::{Order, User};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Hidden::fill_on_create(Order::placed_at, |_: &User| {
        laravel::now().timestamp()
    })])
}
```

### Locking a whole form or table

To stop edits to some records, such as delivered orders, use the resource's `form_locked` method. It returns the reason, or `None` to leave the form open. The page on [editing records](../resources/editing-records.md) shows an example. Saving a locked record gets a `409`. Your policy still decides who may delete it or run its actions.

To let some users read a table without its actions, use the table's `read_only_for` method. The rows then have no checkboxes or buttons, and running one of the actions gets a `403`. An action that the View or Edit page also offers still runs. The [table layout page](../tables/layout.md) shows an example.

## Validating by user

A user may be allowed to edit an order, but not to choose every status. You may add rules that depend on the user with the resource's `rules` method. In this example, only an admin may cancel an order:

```rs title="src/admin/resources/orders.rs" preview="A Status select with Cancelled chosen, and an error below it saying that the selected status is invalid."
use halogen::form::{Form, Rule, Rules, Select};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([Select::new(Order::status).enum_options().required()])
    }

    fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
        if user.is_admin() {
            Rules::new()
        } else {
            Rules::new()
                .field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])])
        }
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

These rules run after the field's own rules. The method also receives the saved order, or `None` on the Create page. If a rule names a field that isn't in the form, the panel fails to boot.

## Reading and granting abilities

You may let an admin choose what each role may do, instead of writing it in the code. For this, each check has a name, such as `ProductPolicy::update`. You save the names that a role has, and answer from them.

### Naming a check

The checks of a policy already have names. A check of your own needs one too, such as who may see a cost. Name it with the `ability!` macro:

```rs title="src/admin/resources/products.rs"
use halogen::ability;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::cost)
                .prefix("$")
                .min_value(0.0)
                .visible_for(ability!(ProductPolicy::view_cost)),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

A name has two parts, `Owner::method`. The owner starts with a letter and has only letters, digits and underscores. The method is in snake case. If a name breaks these rules, the panel fails to boot.

The macro takes the last two parts of the path. A function or a closure that you pass without it has no name, so a role can't grant it. The `policy` of a page gets its name from its path too, so write both parts, as in `StorePolicy::create`. On a custom page, its handlers and a dashboard, set the `OWNER` constant. An action already has a name, such as `MarkAsShipped::authorize`.

Two different checks can't share a name. If they do, the panel fails to boot. The message says which ones.

### Listing the names

To build the page where an admin edits a role, you need every name. The panel's `abilities` method lists them, and `allows` says what a user may do. This example writes one line for each:

```rs title="src/admin/access.rs"
use halogen::Panel;

use crate::models::User;

/// One line for each ability that the panel checks, with what it allows `member`.
pub async fn access_report(member: &User) -> laravel::Result<Vec<String>> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    let mut lines = Vec::new();
    for ability in panel.abilities() {
        let answer = match panel.allows(member, &ability).await? {
            Some(true) => "allowed",
            Some(false) => "denied",
            None => "depends on the record",
        };
        lines.push(format!(
            "{}: {} {answer}",
            ability.label(),
            ability.ability().name()
        ));
    }
    Ok(lines)
}
```

If a check needs a record, `allows` can't answer it and returns `None`. It does the same for a check that this panel doesn't know.

Each item also says where it belongs: the panel, a resource or a page. Use `subject()` to find what it protects, and `label()` to show its translated label. The `ability()` method returns the check itself, with its `name()`, `owner()` and `method()`. Its `takes_record()` says whether the check needs a record.

Save the name, not the label. A label changes with the user's language.

### Answering before the policies

To answer from the roles that you saved, use the panel's `authorize_with` method. Your function runs before the policy. In this example, a user with an unverified email address may not change the products:

```rs title="src/admin/mod.rs"
use halogen::{Panel, PolicyAbility};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .authorize_with(verified_catalog)
        .resource::<ProductResource>()
}

/// Keeps a team member whose email address isn't verified from changing the products.
async fn verified_catalog(
    user: &User,
    ability: PolicyAbility,
) -> laravel::Result<Option<bool>> {
    let changes_products = ability.owner() == "ProductPolicy"
        && matches!(ability.method(), "create" | "update" | "delete");
    Ok((changes_products && user.email_verified_at.is_none()).then_some(false))
}
```

Return `Some(true)` to allow, `Some(false)` to refuse, and `None` to leave the answer to the policy. You may add several functions. They run in order, and the first one that answers wins.

To look for one check, you may also compare it with `PolicyAbility::new("ProductPolicy", "create")`. Use `PolicyAbility::of_record` for a check that takes a record, such as `update`.

:::warning
Your function doesn't receive the record. If you allow an operation here, the policy can't refuse it for one record. Leave the answer to the policy when the record matters.
:::

Your function doesn't run everywhere:

- It doesn't change which records a user reaches.
- It doesn't run for guests, for a table's `read_only_for`, or for [required second factors](multi-factor-authentication.md).
- In a panel with tenants, it may run before a tenant is chosen, so check `tenancy::id()` first.

If you write this as a plugin, you may add a button that edits a user's role to the application's users resource, using `resources_with`. It runs for every resource, so find the right one by its `slug()`, or by comparing its `model()` with `TypeId::of::<User>()`. The [plugins page](../plugins/build-a-plugin.md) shows how.

## Using Spatie's roles and permissions

The [Permissions plugin](https://halogenhq.dev/plugins/permissions) saves roles in the tables of Spatie's laravel-permission. It adds a page where an admin chooses the abilities of each role, and gives a user their roles on your users resource.

## Opening pages to guests

By default, a visitor has to log in. You may let anyone read some resources using the panel's `guest_access` method:

```rs title="src/admin/mod.rs"
.guest_access()
.resource::<CatalogResource>()
```

This opens nothing yet. Each resource stays closed until its policy accepts a user who may be missing:

```rs title="src/admin/resources/catalog.rs"
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;
use laravel::db::Builder;

use crate::models::{Category, Product, ProductStatus, User};

/// What anyone may read of the catalog: the active products, logged in or not.
pub struct CatalogPolicy;

#[policy]
impl CatalogPolicy {
    pub fn view_any(_user: Option<&User>) -> bool {
        true
    }

    pub fn view(user: Option<&User>, product: &Product) -> bool {
        user.is_some_and(User::is_admin) || product.status == ProductStatus::Active
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }
}

#[halogen::resource(
    model = Product,
    policy = CatalogPolicy,
    slug = "catalog",
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for CatalogResource {
    /// Guests and the staff read the active products; admins see every product.
    fn query(
        query: Builder<Product>,
        user: Option<&User>,
        _: &(),
    ) -> Builder<Product> {
        query.when(!user.is_some_and(User::is_admin), |query| {
            query.filter(Product::status.eq(ProductStatus::Active))
        })
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            TextEntry::relationship(Product::category, Category::name)
                .label("Category"),
            TextEntry::new(Product::price).money("USD"),
            TextEntry::new(Product::description).html(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable().sortable(),
            TextColumn::relationship(Product::category, Category::name)
                .label("Category"),
            TextColumn::new(Product::price).money("USD").sortable(),
        ))
    }
}
```

Take `Option<&User>` in `view_any` and `view`. A method that takes `&User` refuses a guest. The `query` method also receives `None` for a guest, and `halogen::reaches_nothing(query)` returns a query without records.

A guest may only open the list and the View page. If the resource has no infolist, the View page shows its form, so check every field in it. Guests don't get actions, saved views, widgets, or filters on a relationship. The dashboard and every change still need a login.

A `query_with` on a tab, a filter or a select needs a user, so it leaves a guest no records. A select then shows a guest no label for the chosen record. Use `scope` for what everyone may see.

A panel with [tenants](tenancy.md) can't have guests, as a guest belongs to no tenant.

Test what a guest may open, and that the other pages stay closed:

```rs title="tests/catalog.rs"
use app::admin::resources::OrderResource;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

fn with_guests() -> Application {
    app::testing::create_with(
        app::admin::panel()
            .guest_access()
            .resource::<CatalogResource>(),
    )
}

#[laravel::test(app = with_guests)]
async fn guests_read_the_catalog_alone(app: Application) -> laravel::Result<()> {
    app.halogen().index::<CatalogResource>().await.assert_ok();
    app.halogen()
        .index::<OrderResource>()
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
```

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Answer first | `authorize_with` | Answer before the policies, such as from roles. |
| Names | `ability!` | Name a check of your own. |
| List | `abilities`, `allows` | List the checks, and ask one for a user. |
| Guests | `guest_access` | Let resources open to people without an account. |

These belong to a resource:

| Option | Method | Does |
|---|---|---|
| Policy | `policy` | Decide what each user may do. |
| Records | `query` | Choose the records that a user reaches. |
| Your own query | `scoped_query` | Start a query from the records that a user reaches. |
| Rules | `rules` | Add validation that depends on the user. |
| Lock | `form_locked` | Stop changes to some records. |

These belong to fields, columns, entries and tables:

| Option | Method | Does |
|---|---|---|
| Hidden | `visible_for` | Leave the value out for some users. |
| Read-only | `editable_for` | Show a field that some users can't change. |
| Set on the server | `Hidden::fill_on_create` | Set a value as the record is created. |
| Read-only table | `read_only_for` | Remove a table's actions for some users. |
