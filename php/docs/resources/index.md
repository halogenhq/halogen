# Resources

Give your team a table and a form for managing the records of a model.

A resource gives your team pages to list, create, edit and delete the records of a model. Your team can find them by name and check which country they live in.

The `table` method lists the columns your team sees. The `form` method lists the fields they fill in:

```php title="app/Admin/CustomerResource.php"
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
            TextColumn::make($customer->email)->searchable(),
            TextColumn::make($customer->country)->sortable(),
            TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable(),
        ]);
    }
}
```

The table shows when each customer joined. The form asks for a name, an email address, a phone number and a country.

A `CustomerResource` manages `App\Models\Customer`. If the names don't match, name the model in `$model`, as in `protected string $model = User::class;`. A plugin always does, since its models are its own. Laravel finds the [policy](../users/policies.md) of the model as it does in the rest of your application, so a `Customer` has an `App\Policies\CustomerPolicy`.

Your form and table methods receive the columns of the model. Take each one as a property, such as `$customer->email`. The `@extends` line tells PHPStan which model it is, so it can report a column that doesn't exist or a field that can't hold its type.

Halogen may call these methods once or many times in a request. Only describe the form or table in them, and don't write a record or send an email there.

The key of a model may be a number, a UUID, a ULID or text. [Model Keys and Connections](models.md) has the details, and covers database views too. If your records aren't in your database, you may use a [record store](custom-data-sources.md) instead of a model.

## Generating a resource

If you already have a model, Halogen can write its resource for you. Run your migrations, then run this command in your application directory:

```sh
php artisan make:halogen-resource Customer
```

Halogen reads the model and its database table to choose the fields, columns and filters. If it leaves a column out, it tells you why. It also writes [relation managers](managing-relationships.md) for the related records it can list.

The command writes tests too, so review them with the resource. The resource goes in `app/Admin`, for the `admin` panel. You may name another panel with `--panel`. Files that already exist are only overwritten if you pass `--force`.

To generate a resource for every model in `app/Models` that doesn't have one, leave out the name and pass `--all`. It leaves out the models in a subfolder, so name each of those, as in `Shop/Order`:

```sh
php artisan make:halogen-resource --all
```

If the table has a `name` or a `title` column, the resource uses it as the [title of each record](labels-and-urls.md#name-individual-records). To use another one, such as the email address, pass it with `--record-title-attribute`:

```sh
php artisan make:halogen-resource Customer --record-title-attribute email
```

Pass `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, pass `--simple` to open it [in a modal](listing-records.md#simple-resources).

If the model already has a policy without a `view` method, the command asks you to add one.

### Reviewing the policy

If the model has no policy, the command writes one and asks who may manage the records:

- **Nobody** is the default. The policy refuses everything, and nobody sees the resource until you decide [who may do what](../users/policies.md). With `--no-interaction`, the command writes this one without asking.
- **Everyone who may open the panel** lets your team start at once. Before you deploy, narrow it.

The generated tests need a user who may manage the records. If the policy refuses everyone, they start with `markTestSkipped`. Remove it once you have written the policy.

The policy has the methods of Laravel's own policies, but `view` only if you passed `--view`. Without it, whoever may update a record may view it. Add the optional ones you want, such as `replicate`.

### Reviewing the form and table

Check what the command chose. Remove any value that your team shouldn't see or change. Then compare the required fields, length limits and unique values with your own rules.

## Registering the resource

Your [panel](../panels/index.md#adding-pages-to-a-panel) finds every resource in `app/Admin` by itself. To add one from another directory, or to choose which come first in the sidebar, list them with the `resources` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CustomerResource;

->resources([CustomerResource::class]);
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

Return `false` from `hasCreatePage` and `hasEditPage` to leave out the two forms. If the list already shows everything, you may leave out the View page with `hasViewPage` too:

```php title="app/Admin/PhotoResource.php"
use App\Models\ProductPhoto;
use App\Stores\ProductPhotos;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<ProductPhoto> */
#[Navigation(icon: Icon::Images)]
#[Slug('photos')]
final class PhotoResource extends Resource
{
    protected string $model = ProductPhoto::class;

    protected ?string $recordStore = ProductPhotos::class;

    public function modelLabel(): string
    {
        return 'photo';
    }

    public function pluralModelLabel(): string
    {
        return 'photos';
    }

    public function navigationLabel(): string
    {
        return 'Photos';
    }

    public function recordTitle(Columns $photo): Column
    {
        return $photo->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    // The product's form changes the photos.
    public function form(Columns $photo): Form
    {
        return Form::make([]);
    }

    public function table(Columns $photo): Table
    {
        return Table::make([
            TextColumn::make($photo->name)->label('File name')->sortable()->searchable(),
            TextColumn::make($photo->size)->numeric(0)->suffix(' bytes')->sortable(),
        ])->defaultSort($photo->size, SortDirection::Descending)->paginated([25, 50]);
    }
}
```

This resource reads its photos from a [record store](custom-data-sources.md), but a resource with a model takes the same three methods.

Without an Edit page, choosing a row opens the View page. An [editable column](../tables/editable-columns.md) still saves. Without a View page, the policy's `view` ability still decides who may open a record's private files and its other pages.

If you list actions yourself, leave out those that open a missing page. The panel's test fails with one.

## Available methods

These methods define your first resource.

| Option | Method | Does |
|---|---|---|
| Model | `$model` | Choose the records to manage. |
| Access | The model's policy | Choose the policy and the panel's user type. |
| List | `table` | Define the table. |
| Fields | `form` | Define the form for creating and editing records. |
| Registration | `resources`, `discover` | Add the resource to a panel. |
| Pages | `hasCreatePage`, `hasEditPage`, `hasViewPage` | Leave out a page. |
