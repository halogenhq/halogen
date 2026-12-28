# Record Pages

Give a record its own pages for one task or for a table of related records, and link them in its sub-navigation.

## Introduction

A record has a View page and an Edit page. You may add more pages for it, each with its own address and permission. For example, a **Stock** page may let the whole team count a product's stock, although only an admin edits the product.

The links to a record's pages are its sub-navigation. You may add three kinds of link:

- a form for one task
- a table of related records
- the list of a [nested resource](nested-resources.md)

## Adding a page with a form

A record page has a form of its own. Describe the data of the form with a struct, since it often differs from the model. Then name the resource and the title in `#[halogen::page]` and implement `RecordPage`:

```rs title="src/admin/pages/stock.rs" preview="The form of the Stock page, with a field for the number of units."
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Product, User};

#[derive(Input, Serialize, Deserialize)]
pub struct StockLevel {
    pub stock: i32,
}

#[halogen::page(
    resource = ProductResource,
    policy = StockPolicy::restock,
    title = "Stock",
    navigation_icon = Icon::Warehouse
)]
impl halogen::RecordPage for StockPage {
    fn components(form: Form<StockLevel>) -> Form<StockLevel> {
        form.components([TextInput::new(StockLevel::stock)
            .min_value(0)
            .suffix("units")
            .helper_text("Count the shelf, then save.")])
    }

    async fn mount(_user: &User, product: &Product) -> laravel::Result<StockLevel> {
        Ok(StockLevel {
            stock: product.stock,
        })
    }

    async fn submit(
        _user: &User,
        product: &Product,
        level: StockLevel,
    ) -> laravel::Result<ActionResult> {
        product.clone().update().stock(level.stock).await?;
        Ok(ActionResult::success(format!(
            "{} restocked.",
            product.name
        )))
    }
    async fn authorize_submit(
        user: &User,
        product: &Product,
    ) -> laravel::Result<Access> {
        Ok(StockPolicy::restock(user, product).into())
    }
}
```

The page has three parts:

- `components` builds the form from the usual [fields](../forms/fields.md).
- `mount` reads the current values from the record when the page opens.
- `submit` receives the validated data, writes it and returns the message to show.

If you leave out `submit`, the form is read-only.

Like the Edit page, a record page refuses to save over [someone else's change](editing-records.md#stale-saves).

The page writes the record itself, so the resource's save hooks don't run. The change still dispatches [`RecordUpdated`](../reference/events.md) and appears in the [activity log](activity-log.md), unless the resource turns the log off.

### Adding the page to the sub-navigation

A page only opens once you add it to the resource. List the record's pages in the order you want using the `record_sub_navigation` method:

```rs title="src/admin/resources/products.rs"
fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
    pages.view().edit().page::<StockPage>()
}
```

`view` and `edit` are the two standard pages. `page` adds a page of your own, and `resource` adds the list of a [nested resource](nested-resources.md#linking-from-the-parents-pages). Users only see the links they may open.

### Deciding who can open and save a page

By default, a user who can view the record can open the page, and a user who can update the record can save it. You may ask for another ability. Here the policy has a `restock` ability, so your team can count stock without permission to update the product:

```rs title="src/policies/stock_policy.rs"
use laravel::auth::policy;

pub struct StockPolicy;

#[policy]
impl StockPolicy {
    /// The whole team counts stock, though only an admin changes the catalog.
    pub fn restock(_user: &User, _product: &Product) -> bool {
        true
    }
}
```

`policy` names the ability that opens the page, and `authorize_submit` names the one that saves it. To open the page, a user must also be able to view the product. If they may open it but not save it, the form is read-only.

The `policy` argument writes the page's `authorize` function for you. If a policy isn't enough, leave it out and implement `authorize` yourself.

### Changing the name, URL and width

By default, the URL comes from the name of the page's type, so `StockPage` is at `stock`. The title is the text of the link.

You may change each part, along with the icon and the width of the content:

```rs title="src/admin/pages/search.rs"
#[halogen::page(
    resource = ProductResource,
    policy = ProductPolicy::view,
    title = "Search engines",
    slug = "seo",
    navigation_label = "SEO",
    navigation_icon = Icon::Search,
    max_content_width = Width::ThreeExtraLarge
)]
```

This page opens at `/admin/products/{slug}/seo`. The slug can't be one that the record already uses, such as `edit`.

To change the text of the save button, return it from `submit_label`, which receives the user, the record and the form's data.

### Writing the heading

By default, the heading is the page's title. You may build one from the record and the form's data using the `heading` method:

```rs title="src/admin/pages/search.rs"
fn heading(_user: &User, product: &Product, _data: &SearchText) -> String {
    format!("{} on search engines", product.name)
}
```

### Linking to the page

To link to the page from an action or a notification, pass the record to the page's Pass the record to the page's `url`:

```rs title="src/admin/links.rs"
use halogen::RecordPage;

pub fn stock_url(product: &Product) -> laravel::Result<String> {
    StockPage::url(product)
}
```

## Using selects, unique rules and uploads

A page's form may use relationship selects and file uploads. This **Shelf** page moves a product to another category and stores its manual:

```rs title="src/admin/pages/shelf.rs" preview="The form of the Shelf page, with the SKU of a product, its category and an upload for the manual."
use halogen::form::{FileUpload, Form, Select, TextInput};
use halogen::{ActionResult, Icon, Input};
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Category, Product, ProductPolicy, User};

/// Where a product sits, and the manual that comes with it.
#[derive(Input, Serialize, Deserialize)]
pub struct Shelf {
    pub sku: String,
    pub category_id: i64,
    #[serde(default)]
    pub manual: Option<String>,
}

#[halogen::page(
    resource = ProductResource,
    policy = ProductPolicy::view,
    navigation_icon = Icon::Warehouse
)]
impl halogen::RecordPage for ShelfPage {
    fn components(form: Form<Shelf>) -> Form<Shelf> {
        form.components((
            TextInput::new(Shelf::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique_in(Product::sku),
            Select::relationship(Shelf::category_id, Category::name)
                .label("Category")
                .required(),
            FileUpload::new(Shelf::manual)
                .disk("public")
                .directory("manuals")
                .accepted_file_types(["application/pdf"]),
        ))
    }

    async fn mount(_user: &User, product: &Product) -> laravel::Result<Shelf> {
        Ok(Shelf {
            sku: product.sku.clone(),
            category_id: product.category_id,
            manual: product.manual.clone(),
        })
    }

    async fn submit(
        _user: &User,
        product: &Product,
        shelf: Shelf,
    ) -> laravel::Result<ActionResult> {
        product
            .clone()
            .update()
            .sku(shelf.sku)
            .category_id(shelf.category_id)
            .manual(shelf.manual)
            .await?;
        Ok(ActionResult::none())
    }
}
```

- **Unique values**: the form's data isn't a table, so name the column to check using the `unique_in` method. It ignores the product you're editing.
- **Uploads**: an uploaded file belongs to this page and this field. Another form can't save it.
- **Relationship selects**: register a resource for the related model in the panel. The options follow that resource's scope and policy.

The form can't call the server while your team types. If you use any of these, the panel doesn't start:

- `after_state_updated` on a field
- `after_validation` on a wizard step
- a server action inside the form
- a form that creates or edits a select's option

## Showing related records on their own page

A [relation manager](managing-relationships.md) usually sits below the record's form. If a customer has many orders, you may give the table a page of its own using the `relation` method:

```rs title="src/admin/resources/customers.rs"
fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
    pages.view().edit().relation::<OrdersRelationManager>()
}
```

The orders of customer 12 are then at `/admin/customers/12/orders`. The last part is the relation's name with dashes, so `support_tickets` becomes `support-tickets`.

To open the page, a user needs permission to view the customer and to list orders. The orders' policy decides what they can change there. If the manager's `is_visible` hides it for a customer, the page has no link and its address answers `404`.

### Linking to the related records

To link to this page from an action or a notification, use the resource's `relation_url` method. Pass the manager as a type and the customer's route key:

```rs title="src/admin/links.rs"
pub fn orders_url(customer: &Customer) -> laravel::Result<String> {
    CustomerResource::relation_url::<OrdersRelationManager>(&customer.id)
}
```

This links to the `Admin` panel. Use `relation_url_in::<Support, OrdersRelationManager>` to choose another one.

## Moving the sub-navigation

By default, the links are in a column before the content. You may move them for every record in the panel using the `sub_navigation_position` method:

```rs title="src/admin/mod.rs"
.sub_navigation_position(SubNavigationPosition::Top)
```

`Top` shows the links as tabs above the content, which suits a short list. `End` puts the column after the content.

## Available methods

These methods build a record's pages and arrange their links.

| Option | Method | Does |
|---|---|---|
| Sub-navigation | `record_sub_navigation`, `SubNavigation` | List the record's pages in order. |
| Standard pages | `view`, `edit` | Link to the View and Edit pages. |
| Form page | `page` | Add a page with a form. |
| Related records | `relation`, `resource` | Add a manager's page or a nested resource. |
| Position | `sub_navigation_position` | Move the links in the whole panel. |
| Page | `#[halogen::page]`, `RecordPage` | Declare a page with its title. |
| Form | `components`, `mount` | Build the form and read its values. |
| Save | `submit` | Write the validated data. |
| Permission to open | `policy`, `authorize` | Check another ability than the resource's View. |
| Permission to save | `authorize_submit` | Check another ability than the resource's Update. |
| URL | `slug`, `url` | Change the path or link to the page. |
| Related records' URL | `relation_url`, `relation_url_in` | Link to a manager's page. |
| Link | `navigation_label`, `navigation_icon` | Change the link's text and icon. |
| Heading | `heading` | Write the heading from the record. |
| Width | `max_content_width` | Limit the width of the content. |
| Button | `submit_label` | Change the text of the button. |
