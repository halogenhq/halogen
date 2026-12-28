# Resources

Give your team a table and a form for managing the records of a model.

A resource gives your team pages to list, create, edit and delete the records of a model. Your team can find them by name and check how many orders they've placed.

The `table` method lists the columns your team sees. The `form` method lists the fields they fill in:

```rs title="src/admin/resources/customers.rs" preview="A Customers list with a search box and sortable Name, Country and Orders columns."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::country).sortable(),
            TextColumn::count(Customer::orders)
                .label("Orders")
                .sortable(),
        ))
    }
}
```

The table shows how many orders each customer has. The form asks for a name, an email address and a country.

Pass your model and its [policy](../users/policies.md) to the `#[halogen::resource]` attribute, which declares `CustomerResource` for you. If your panel's users aren't `crate::models::User`, pass their type as `user`. Methods that Halogen calls go in `ResourceHooks`. Put your own methods in a separate `impl`.

Each field takes a column, such as `Customer::email`. The compiler checks that the field can hold the column's type.

The key of a model may be a number, a UUID, a ULID or text. [Model Keys and Connections](models.md) has the details, and covers database views too. If your records aren't in your database, you may use a [record store](custom-data-sources.md) instead of a model.

## Generating a resource

If you already have a model, Halogen can write its resource for you. Run your migrations, then run this command in your application directory:

```sh
laravel make:halogen-resource Customer
```

Halogen reads the model and its database table to choose the fields, columns and filters. It also writes [relation managers](managing-relationships.md) for the related records it can list. If the database can't be reached, it uses the model alone and tells you what is missing, such as the length of a text.

Halogen looks for your model in the modules of `src/lib.rs`. If it lives elsewhere, pass its file with `--path`. You may also give the model's name with `--model`, or answer the prompt.

The command writes tests too, so review them with the resource. The resource goes in `src/admin`, for the admin panel. You may name another panel with `--panel`, as in `--panel Wholesale`. Files that already exist are only overwritten if you pass `--force` (`-F`).

To generate a resource for every model that doesn't have one, leave out the name and pass `--all`:

```sh
laravel make:halogen-resource --all
```

Halogen names each record by its `name` or `title` column. To use another one, such as the email address, pass it with `--record-title-attribute`:

```sh
laravel make:halogen-resource Customer --record-title-attribute email
```

Pass `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, pass `--simple` to open it [in a modal](listing-records.md#simple-resources).

If the model already has a policy without a `view` method, the command prints one for you to add.

### Reviewing the policy

If the model has no policy, the command writes one and asks who may manage the records:

- **Nobody** is the default. The policy refuses everything, and nobody sees the resource until you decide [who may do what](../users/policies.md). In a script, where nobody can answer, the command writes this one.
- **Everyone who may open the panel** lets your team start at once. Before you deploy, narrow it.

The generated tests need a user who may manage the records. If the policy refuses everyone, they have an `#[ignore]` line. Remove it once you have written the policy.

The policy only has the abilities that every resource needs, plus `view` if you passed `--view`. Add the optional ones you want, such as `replicate`.

### Reviewing the form and table

Check what the command chose. Remove any value that your team shouldn't see or change. Then compare the required fields, length limits and unique values with your own rules.

A generated customer resource may look like this:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{CheckboxList, DateTimePicker, Form, TagsInput, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};

use crate::admin::relation_managers::OrdersRelationManager;
use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email)
                .email()
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(Customer::phone).max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
            TextInput::new(Customer::region).max_length(100),
            DateTimePicker::new(Customer::birthday),
            CheckboxList::new(Customer::newsletters).enum_options(),
            TextInput::new(Customer::discount),
            TagsInput::new(Customer::tags),
            CheckboxList::new(Customer::contact_channels).enum_options(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::id).label("ID").sortable(),
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::email).sortable().searchable(),
            TextColumn::new(Customer::phone).sortable().searchable(),
            TextColumn::new(Customer::country).sortable().searchable(),
            TextColumn::new(Customer::region).sortable().searchable(),
            TextColumn::new(Customer::created_at)
                .date_time()
                .sortable()
                .toggleable(),
            TextColumn::new(Customer::updated_at)
                .date_time()
                .sortable()
                .toggleable(),
            TextColumn::new(Customer::birthday).date().sortable(),
            TextColumn::new(Customer::discount).numeric(0).sortable(),
            TextColumn::new(Customer::tags).badge(),
        ))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<OrdersRelationManager>()
    }
}
```

## Registering the resource

Use the `resource` method to add the resource to your [panel](../panels/index.md):

```rs title="src/admin/mod.rs"
.resource::<CustomerResource>()
```

Sign in as someone who may list customers and open `/admin/customers`. The policy decides what each user may do with a customer. To limit which customers they can reach at all, change the [resource query](../users/authorization.md).

## Choosing what each page shows

You declare the form and the table once, and each page uses them:

- On the [list](listing-records.md), your team can search, sort and act on several records together.
- [Create](creating-records.md) and [Edit](editing-records.md) share the form. [View](viewing-records.md) shows it read-only, unless you give it an infolist.
- You may check a change with a [lifecycle hook](lifecycle-hooks.md), [restore a deleted record](deleting-records.md) or see who changed it in the [activity log](activity-log.md).

To help your team find a record in other ways, add [global search](global-search.md) or a [lens](lenses.md). You may also give a task its own [record page](record-pages.md), or [export](exporting.md) and [import](importing.md) records.

### Leaving out pages

Sometimes a resource doesn't need every page. For example, your team adds photos on the product form, so a list of photos only needs to show the files and let an admin delete them.

Use `without_create_page` and `without_edit_page` to leave out the two forms. If the list already shows everything, you may leave out the View page with `without_view_page` too:

```rs title="src/admin/resources/photos.rs"
use halogen::Icon;
use halogen::table::{SortDirection, Table, TextColumn};
use laravel::auth::{Access, policy};

use crate::admin::Department;
use crate::models::{Product, User};
use crate::stores::{ProductPhoto, ProductPhotos};

/// The photos that the product form uploads, which arrive and change through that
/// form.
#[halogen::resource(
    store = ProductPhotos,
    policy = ProductPhotoPolicy,
    slug = "photos",
    model_label = "photo",
    navigation_icon = Icon::Images,
    navigation_group = Department::Catalog,
    navigation_sort = 3,
    record_title_attribute = ProductPhoto::name,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl halogen::StoreHooks for ProductPhotoResource {
    fn table(table: Table<ProductPhoto>) -> Table<ProductPhoto> {
        table
            .columns((
                TextColumn::new(ProductPhoto::name)
                    .label("File name")
                    .sortable()
                    .searchable(),
                TextColumn::new(ProductPhoto::size)
                    .numeric(0)
                    .suffix(" bytes")
                    .sortable(),
            ))
            .default_sort(ProductPhoto::size, SortDirection::Desc)
            .paginated([25, 50])
    }
}

/// The whole team browses the photos, and an admin deletes those that no product
/// shows.
pub struct ProductPhotoPolicy;

#[policy]
impl ProductPhotoPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> Access {
        Access::deny("Add a photo from its product's form.")
    }

    pub fn update(_user: &User, _photo: &ProductPhoto) -> Access {
        Access::deny("Change a photo from its product's form.")
    }

    pub async fn delete(
        user: &User,
        photo: &ProductPhoto,
    ) -> laravel::Result<Access> {
        if !user.is_admin() {
            return Ok(Access::deny("Only an admin deletes a photo."));
        }
        let path = format!("products/{}", photo.name);
        let shown = Product::query()
            .filter(Product::images.json_contains(path.as_str()))
            .exists()
            .await?;
        Ok(if shown {
            Access::deny(
                "A product shows this photo: remove it from the product first.",
            )
        } else {
            Access::allow()
        })
    }
}
```

This resource reads its photos from a [record store](custom-data-sources.md), but a resource with a model takes the same three options.

Without an Edit page, choosing a row opens the View page. An [editable column](../tables/editable-columns.md) still saves. Without a View page, the policy's `view` ability still decides who may open a record's private files and its other pages.

If you list actions yourself, leave out those that open a missing page. The panel doesn't start with one.

## Available methods

These methods define your first resource. See [resource methods](../reference/resource-methods.md) for the full list of settings.

| Option | Method | Does |
|---|---|---|
| Model | `#[halogen::resource(model = …)]` | Choose the records to manage. |
| Access | `policy`, `user` | Choose the policy and the panel's user type. |
| List | `table` | Define the table. |
| Fields | `form` | Define the form for creating and editing records. |
| Registration | `resource` | Add the resource to a panel. |
| Pages | `without_create_page`, `without_edit_page`, `without_view_page` | Leave out a page. |
