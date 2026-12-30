# Record Pages

Give a record its own pages for one task or for a table of related records, and link them in its sub-navigation.

## Introduction

A record has a View page and an Edit page. You may add more pages for it, each with its own address and permission. For example, a **Stock** page may let the whole team count a product's stock, although only an admin edits the product.

The links to a record's pages are its sub-navigation. You may add three kinds of link:

- a form for one task
- a table of related records
- the list of a [nested resource](nested-resources.md)

## Adding a page with a form

A record page has a form of its own. Describe the data of the form with a class, since it often differs from the model. Then name that class in `$data` and extend `RecordFormPage`:

```php title="app/Admin/StockLevel.php"
use Halogen\Action\Input;

final readonly class StockLevel implements Input
{
    public function __construct(public int $stock) {}
}
```

```php title="app/Admin/StockPage.php" preview="The form of the Stock page, with a field for the number of units."
use App\Models\Product;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\RecordFormPage;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

/** @extends RecordFormPage<Product, StockLevel> */
#[Navigation(icon: Icon::Warehouse)]
final class StockPage extends RecordFormPage
{
    protected string $data = StockLevel::class;

    public function ability(): string
    {
        return 'restock';
    }

    public function submitAbility(): string
    {
        return 'restock';
    }

    public function form(Columns $level): Form
    {
        return Form::make([
            TextInput::make($level->stock)
                ->required()
                ->minValue(0)
                ->suffix('units')
                ->helperText('Count the shelf, then save.'),
        ]);
    }

    public function mount(Product $product): StockLevel
    {
        return new StockLevel($product->stock);
    }

    public function submit(Product $product, StockLevel $level): Notification
    {
        $product->forceFill(['stock' => $level->stock])->save();

        return Notification::make("{$product->name} restocked.")->status(Status::Success);
    }
}
```

The page has three parts:

- `form` builds the form from the usual [fields](../forms/fields.md).
- `mount` reads the current values from the record when the page opens.
- `submit` receives the validated data, writes it and returns the message to show.

Name your own model and class as the types of the parameters, as above. If `submit` returns nothing, your team sees "Saved". For a read-only form, extend `RecordPage`, which has no `submit`.

The `submit` method runs in a transaction, with the record locked.

Like the Edit page, a record page refuses to save over [someone else's change](editing-records.md#stale-saves).

The page writes the record itself, so the resource's save hooks don't run. The change still dispatches [`RecordUpdated`](../reference/events.md) and appears in the [activity log](activity-log.md), unless the resource turns the log off.

### Adding the page to the sub-navigation

A page only opens once you add it to the resource. List the record's pages in the order you want using the `recordSubNavigation` method:

```php title="app/Admin/ProductResource.php"
use Halogen\Navigation\SubNavigationPage;

public function recordSubNavigation(): array
{
    return [
        SubNavigationPage::view(),
        SubNavigationPage::edit(),
        SubNavigationPage::page(StockPage::class),
    ];
}
```

`view` and `edit` are the two standard pages. `page` adds a page of your own, and `resource` adds the list of a [nested resource](nested-resources.md#linking-from-the-parents-pages). Users only see the links they may open.

### Deciding who can open and save a page

By default, a user who can view the record can open the page, and a user who can update the record can save it. You may ask for another ability. Here the policy has a `restock` ability, so your team can count stock without permission to update the product:

```php title="app/Policies/ProductPolicy.php"
use App\Models\User;

/** The whole team counts stock, though only an admin changes the catalog. */
public function restock(User $user, Product $product): bool
{
    return true;
}
```

`ability` names the ability that opens the page, and `submitAbility` names the one that saves it. To open the page, a user must also be able to view the product. If they may open it but not save it, the form is read-only.

### Changing the name, URL and width

By default, the URL and the title come from the name of the page's class, so `StockPage` is at `stock` and called Stock. The title is also the text of the link.

You may change each part, along with the icon and the width of the content:

```php title="app/Admin/SearchPage.php"
use Halogen\Schema\Width;

public function title(): string
{
    return 'Search engines';
}

public function slug(): string
{
    return 'seo';
}

public function navigationIcon(): Icon
{
    return Icon::Search;
}

public function subheading(): string
{
    return 'What people read about the product before they open it.';
}

public function maxContentWidth(): Width
{
    return Width::ThreeXl;
}
```

This page opens at `/admin/products/{slug}/seo`. The slug can't be one that the record already uses, such as `edit`.

To change the text of the save button, return it from `submitLabel`.

### Writing the heading

By default, the heading is the page's title. You may build one from the record and the form's data using the `heading` method:

```php title="app/Admin/SearchPage.php"
public function heading(Product $product, SearchText $text): string
{
    return "{$product->name} on search engines";
}
```

### Linking to the page

To link to the page from an action or a notification, pass the record to the page's Pass the record to the page's `url`:

```php title="app/Admin/StockLinks.php"
use App\Models\Product;

final class StockLinks
{
    public function to(Product $product): string
    {
        return StockPage::url($product);
    }
}
```

## Using selects, unique rules and uploads

A page's form may use relationship selects and file uploads. This **Shelf** page moves a product to another category and stores its manual:

```php title="app/Admin/Shelf.php"
use Halogen\Action\Input;

/** Where a product sits, and the manual that comes with it. */
final readonly class Shelf implements Input
{
    public function __construct(
        public string $sku,
        public int $category_id,
        public ?string $manual = null,
    ) {}
}
```

```php title="app/Admin/ShelfPage.php" preview="The form of the Shelf page, with the SKU of a product, its category and an upload for the manual."
use App\Models\Category;
use App\Models\Product;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RecordFormPage;
use Halogen\Schema\Icon;

/** @extends RecordFormPage<Product, Shelf> */
#[Navigation(icon: Icon::Warehouse)]
final class ShelfPage extends RecordFormPage
{
    protected string $data = Shelf::class;

    public function form(Columns $shelf): Form
    {
        return Form::make([
            TextInput::make($shelf->sku)
                ->label('SKU')
                ->required()
                ->maxLength(32)
                ->uniqueIn((new Columns(Product::class))->sku),
            Select::records($shelf->category_id, Category::class, fn (Columns $category) => $category->name)
                ->label('Category')
                ->required(),
            FileUpload::make($shelf->manual)
                ->disk('public')
                ->directory('manuals')
                ->acceptedFileTypes('application/pdf'),
        ]);
    }

    public function mount(Product $product): Shelf
    {
        return new Shelf($product->sku, $product->category_id, $product->manual);
    }

    public function submit(Product $product, Shelf $shelf): void
    {
        $product->forceFill([
            'sku' => $shelf->sku,
            'category_id' => $shelf->category_id,
            'manual' => $shelf->manual,
        ])->save();
    }
}
```

- **Unique values**: the form's data isn't a table, so name the column to check using the `uniqueIn` method. It ignores the product you're editing.
- **Uploads**: an uploaded file belongs to this page and this field. Another form can't save it.
- **Relationship selects**: register a resource for the related model in the panel. The options follow that resource's scope and policy.

The form can't call the server while your team types. If you use any of these, the panel's test fails:

- `afterStateUpdated` on a field
- `afterValidation` on a wizard step
- a server action inside the form
- a form that creates or edits a select's option

## Showing related records on their own page

A [relation manager](managing-relationships.md) usually sits below the record's form. If a customer has many orders, you may give the table a page of its own using the `relation` method:

```php title="app/Admin/CustomerResource.php"
use App\Admin\RelationManagers\CustomerOrders;
use Halogen\Navigation\SubNavigationPage;

public function recordSubNavigation(): array
{
    return [
        SubNavigationPage::view(),
        SubNavigationPage::edit(),
        SubNavigationPage::relation(CustomerOrders::class),
    ];
}
```

The orders of customer 12 are then at `/admin/customers/12/orders`. The last part is the relation's name with dashes, so `supportTickets` becomes `support-tickets`.

To open the page, a user needs permission to view the customer and to list orders. The orders' policy decides what they can change there. If the manager's `isVisible` hides it for a customer, the page has no link and its address answers `404`.

### Linking to the related records

To link to this page from an action or a notification, use the resource's `relationUrl` method. Pass the customer and the manager's class:

```php title="app/Admin/OrderLinks.php"
use App\Admin\RelationManagers\CustomerOrders;
use App\Models\Customer;

final class OrderLinks
{
    public function of(Customer $customer): string
    {
        return CustomerResource::relationUrl($customer, CustomerOrders::class);
    }
}
```

This links to the request's panel.

If the resource has no page for the manager, you get an exception.

## Moving the sub-navigation

By default, the links are in a column before the content. You may move them for every record in the panel using the `subNavigationPosition` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\SubNavigationPosition;

->subNavigationPosition(SubNavigationPosition::Top);
```

`Top` shows the links as tabs above the content, which suits a short list. `End` puts the column after the content.

## Available methods

These methods build a record's pages and arrange their links.

| Option | Method | Does |
|---|---|---|
| Sub-navigation | `recordSubNavigation`, `SubNavigationPage` | List the record's pages in order. |
| Standard pages | `view`, `edit` | Link to the View and Edit pages. |
| Form page | `page` | Add a page with a form. |
| Related records | `relation`, `resource` | Add a manager's page or a nested resource. |
| Position | `subNavigationPosition` | Move the links in the whole panel. |
| Page | `RecordPage`, `RecordFormPage` | Declare a page with its title. |
| Form | `form`, `mount` | Build the form and read its values. |
| Save | `submit` | Write the validated data. |
| Permission to open | `ability` | Check another ability than the resource's View. |
| Permission to save | `submitAbility` | Check another ability than the resource's Update. |
| URL | `#[Slug]`, `slug`, `url` | Change the path or link to the page. |
| Related records' URL | `relationUrl` | Link to a manager's page. |
| Link | `title`, `#[Navigation]`, `navigationIcon` | Change the link's text and icon. |
| Heading | `heading` | Write the heading from the record. |
| Width | `maxContentWidth` | Limit the width of the content. |
| Button | `submitLabel` | Change the text of the button. |
