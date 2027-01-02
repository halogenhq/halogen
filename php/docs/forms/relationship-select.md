# Relationship Select

Let your team choose related records, create one without leaving the form or pick one from a tree.

## Introduction

A relationship select lets your team choose a record of another model, such as the customer of an order. Go through the relationship to the column to show as the label, and pass it to `Select::relationship`:

```php title="app/Admin/OrderResource.php" preview="An open Customer select offering Ethan Carter, who is chosen, Hugo Fontaine and Poppy Turner."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            Select::relationship($order->customer->name)->label('Customer')->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
```

The relationship's method needs its return type, as in `customer(): BelongsTo`. Halogen reads it to tell a relationship from a column, and the models of an older application may not have it.

Your team sees the customers' names, and the key of the chosen one is saved in `customer_id`.

The options load when someone opens the list. As they type, Halogen searches the records on the server. The list loads 50 records at a time, and more as someone scrolls to its end.

By default, a search reads every related record. If there are many and your database is PostgreSQL, let the table of the related resource search the same column by [trigrams](../tables/searching.md#trigram), and create the trigram index of that column. The select then reads the same index.

For options that aren't records, use a plain [select](select.md). Both have the same methods for the [placeholder and messages](select.md#customizing-the-empty-state), the [search delay](select.md#changing-the-search-delay) and the [icons and text beside the field](select.md#adding-text-or-an-icon-beside-the-field).

### Which records appear

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start.

The select offers the records that this resource lets the user list. It follows the resource's query and its `viewAny` [policy](../users/policies.md). When the form is saved, the server checks that the chosen record is one of them. A record that was already chosen may stay, even if the user can't list it.

## Setting a default record

You may choose a record in advance on the create page by passing its key to the `default` method:

```php title="app/Admin/ProductResource.php" preview="A Category select on a create page, with Audio chosen in advance."
use Halogen\Form\Select;

Select::relationship($product->category->name)->label('Category')->required()->default(1),
```

If the default depends on who is creating the record, pass a function that returns the key to `defaultUsing`, as you would for any [select](select.md#setting-a-default-option).

## Many-to-many relationships

To choose several records through a join table, use `Select::belongsToMany`. In this example, a product has many tags:

```php title="app/Admin/ProductResource.php" preview="A Tags select holding Wireless, Noise cancelling, Bestseller and Travel, open on the list of six tags."
use Halogen\Form\Select;

Select::belongsToMany($product->tags->name),
```

When the form is saved, Halogen adds and removes rows in the join table to match the choice. It does this in the same transaction as the record, so a failure undoes both.

For a short list of records, you may show them all as a [checkbox list](checkbox-list.md#choosing-related-records) instead. To let your team fill in columns of each join row, use a [repeater](repeater.md#editing-a-join-table).

### Limiting the number of records

You may set how many records your team must choose using `minItems`, and how many they may choose using `maxItems`:

```php title="app/Admin/ProductResource.php"
Select::belongsToMany($product->tags->name)->minItems(1)->maxItems(10),
```

If nothing is chosen, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

By default, a request may hold 500 keys. You may [change this limit](select.md#limiting-the-size-of-a-request) as you would for any select.

### Saving values to the join table

Your join table may have columns of its own. If the form should always write the same values to them, use the `pivotData` method. Here, every tag that the form saves is marked as curated:

```php title="app/Admin/ProductResource.php"
Select::belongsToMany($product->tags->name)->preload()->pivotData(['curated' => true]),
```

Halogen writes these values to the rows it adds and to the rows it keeps.

## Limiting the records

You may offer only some of the records using the `queryUsing` method. Your function receives the query. In this example, staff who take phone orders can only choose customers in Canada:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Select;
use Illuminate\Database\Eloquent\Builder;

Select::relationship($order->customer->name)
    ->required()
    ->queryUsing(fn (Builder $query) => $query->where('country', 'Canada')),
```

The same query applies when the form is saved, so the server refuses any other record.

By default, the records are in the order of the label's column. If your query orders them, the list follows that order.

### Leaving out the record being edited

Some models relate to themselves, such as a category with a parent category. A record shouldn't be its own parent, so you may leave it out using the `ignoreRecord` method:

```php title="app/Admin/CategoryResource.php"
use Halogen\Form\TreeSelect;

TreeSelect::relationship($category->parent->name, $category->parent->parent_id)
    ->label('Parent')
    ->nullable()
    ->ignoreRecord(),
```

This example shows the categories as a [tree](#tree-selects). In a tree, the method also leaves out every record below the one being edited.

## Searching other columns

By default, the search looks in the column that you show as the label. You may search other columns using the `searchableColumns` method:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Select;

Select::relationship($order->customer->name)
    ->required()
    ->searchableColumns($order->customer->name, $order->customer->email),
```

These columns replace the label's, so add that one to the list if your team should still search by it.

## Customizing the options

### Changing the label

If one column can't tell two records apart, you may build the label yourself using the `optionLabelUsing` method:

```php title="app/Admin/OrderResource.php" preview="An open Customer select with each customer’s email in brackets after the name."
use App\Models\Customer;
use Halogen\Form\Select;

Select::relationship($order->customer->name)
    ->label('Customer')
    ->required()
    ->optionLabelUsing(fn (Customer $customer): string => "{$customer->name} ({$customer->email})"),
```

This only changes the label. The search and the order still use the column that you chose.

### Adding descriptions

You may show a line of text under each label using the `optionDescriptionUsing` method:

```php title="app/Admin/OrderResource.php" preview="An open Customer select with each customer’s email under the name."
Select::relationship($order->customer->name)
    ->label('Customer')
    ->required()
    ->optionDescriptionUsing(fn (Customer $customer): string => $customer->email),
```

Return `null` for a record that has nothing to show.

### Adding images

You may show an image before each label using the `optionImageUsing` method. Your function returns the URL of the image:

```php title="app/Admin/ProductResource.php" preview="An open Category select with a small round picture before each category."
use App\Models\Category;

Select::relationship($product->category->name)
    ->label('Category')
    ->required()
    ->optionImageUsing(
        fn (Category $category): ?string => $category->image === null ? null : "/storage/{$category->image}",
    ),
```

Return `null` for a record without an image.

## Loading the options

By default, the options load when someone opens the list. You may load them with the page instead using the `preload` method:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Select;

Select::relationship($order->customer->name)->required()->preload(),
```

The list then opens without a wait, but the page makes one more request each time someone opens it.

The list holds 50 records at a time. You may change this number using the `optionsLimit` method:

```php title="app/Admin/OrderResource.php"
Select::relationship($order->customer->name)->required()->optionsLimit(20),
```

## Creating a record from the select

Your team may need a record that doesn't exist yet. You may let them create it without leaving the form using the `createOptionForm` method:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\Select;

Select::belongsToMany($product->tags->name)->createOptionForm(),
```

When someone types a name in the list, the last option offers to create a record with it. A window opens with the form of the related resource, and the name is filled in already. Once the record is saved, the select chooses it.

The record is created as it would be on the related resource's own page, with the same policy, validation and [hooks](../resources/lifecycle-hooks.md). The option only appears for users who may list the related records and create one.

### Using a shorter form

The full form may be more than your team needs at that moment. You may ask for fewer fields using the `createOptionFormUsing` method:

```php title="app/Admin/OrderResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

Select::relationship($order->customer->name)
    ->required()
    ->createOptionFormUsing(fn (Columns $customer): Form => Form::make([
        TextInput::make($customer->name)->required()->maxLength(255),
        TextInput::make($customer->email)->email()->required()->unique(),
        TextInput::make($customer->country)->required()->maxLength(100),
    ])),
```

Each field must also be in the related resource's own form, or the panel doesn't start.

Include every field that a new record needs. If one is missing, the panel doesn't start.

### Editing the chosen record

You may also let your team correct the chosen record using the `editOptionForm` method. It adds a pencil button inside the field:

```php title="app/Admin/OrderResource.php" preview="An order’s Edit page with a pencil button inside the Customer select, where Ethan Carter is chosen."
Select::relationship($order->customer->name)
    ->label('Customer')
    ->required()
    ->createOptionForm()
    ->editOptionForm(),
```

The button opens the form of the related resource. Saving it works as it does on that resource's own edit page, with the same validation and hooks. The label in the select then changes to match.

The button appears for users who may list the related records. To open the form and save it, they must also be allowed to update the chosen record.

A select of several records can't have this button. If it does, the panel doesn't start.

### Where a select may open a form

A select may create and edit its options in:

- the form of a resource or a [relation manager](../resources/managing-relationships.md)
- an item of a [repeater](repeater.md) or a [builder](builder.md), and the fields of a [related record](sections.md#edit-one-related-record)
- the modal of a resource's or a relation manager's [action](../actions/modals.md#collecting-input)

The select that opened the window chooses the record, so a new speaker lands in the item that asked for one. In a modal, the user must be allowed to run the action too.

The panel doesn't start if you use these methods in a filter, a page or a dashboard, or in the options of an export or an import.

## Choosing a record from a table

A name isn't always enough to find the right record. You may let your team choose from the table of the related resource using the `tableSelect` method:

```php title="app/Admin/OrderResource.php" preview="An order’s Edit page with a table button inside the Customer select, where Ethan Carter is chosen."
use Halogen\Form\Select;

Select::relationship($order->customer->name)->label('Customer')->required()->tableSelect(),
```

The button opens the table in a window, with its columns, search, sorting, filters and tabs. The table only lists the records that the select offers, and it leaves out the resource's actions. The button only appears for users who may list those records.

Your team may still search in the select itself. The table works in the form of a resource or a [relation manager](../resources/managing-relationships.md). An item and a modal can't open one.

## Tree selects

If your records form a tree, such as categories within categories, you may show them that way. Pass the label's column and the column that holds the parent's key to `TreeSelect::relationship`:

```php title="app/Admin/ProductResource.php" preview="An open Category tree with Headphones chosen under Audio, and Kitchen closed."
use Halogen\Form\TreeSelect;

TreeSelect::relationship($product->category->name, $product->category->parent_id)
    ->label('Category')
    ->required(),
```

By default, the tree opens the branches that lead to the chosen record. You may open every branch using the `expanded` method:

```php title="app/Admin/ProductResource.php" preview="An open Category tree with the branches of Audio and Kitchen open."
TreeSelect::relationship($product->category->name, $product->category->parent_id)
    ->label('Category')
    ->required()
    ->expanded(),
```

A tree loads its records at once and has no search. By default, it takes the first 1,000, in the order of their labels. You may change this number using the `optionsLimit` method. For a long list, use a relationship select.

You may limit the records of a tree using `queryUsing`. If your query leaves out a record, the records below it don't appear either.

## Choosing between several models

A polymorphic relationship may point to records of more than one model. For example, a banner on the store's home page may open a product or a category:

```php title="app/Models/Banner.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/**
 * @property string $heading
 * @property string $target_type
 * @property int $target_id
 */
final class Banner extends Model
{
    /** @return MorphTo<Model, $this> */
    public function target(): MorphTo
    {
        return $this->morphTo();
    }
}
```

Give both models a short name with `Relation::morphMap` in a service provider, as in `['product' => Product::class]`. Without one, Laravel stores the full name of the class.

You may edit both columns of the relationship with one field. Your team chooses the type first, then a record of that type. Pass the relationship to `MorphToSelect::make` with a `MorphType` for each model:

```php title="app/Admin/BannerResource.php" preview="An Opens field with Product chosen as the type and Aria Wireless Headphones as the record."
use App\Models\Category;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;

MorphToSelect::make($banner->target, [
    MorphType::make(Product::class, fn (Columns $product) => $product->name),
    MorphType::make(Category::class, fn (Columns $category) => $category->name),
])->label('Opens')->required(),
```

Each type takes the column to show as the label of its records. When someone changes the type, the chosen record is cleared.

Each model needs a resource in the panel, and the field follows the [same rules](#which-records-appear) as any relationship select. You may add each model once.

By default, your team must choose a record. If both columns can be null, call `nullable`. Your team may then leave both empty, but not only one.

The field also has the methods from the [fields page](fields.md) that set its label and placeholder, require it, disable it, hide it or place it in the grid.

### Customizing each type

By default, the label of a type comes from the model's morph name, so `blog_post` becomes "Blog post". You may change it using the `label` method of the type. Each type also has its own query, search columns and options:

```php title="app/Admin/BannerResource.php" preview="A field with Catalog product chosen, open on three products with a product code under each name."
use App\Enums\ProductStatus;
use Illuminate\Database\Eloquent\Builder;

MorphType::make(Product::class, fn (Columns $product) => $product->name)
    ->label('Catalog product')
    ->queryUsing(fn (Builder $query) => $query->where('status', ProductStatus::Active))
    ->searchableColumns(new Columns(Product::class)->name, new Columns(Product::class)->sku)
    ->optionDescriptionUsing(fn (Product $product): string => $product->sku),
```

A type has the same methods as a relationship select for [labels, descriptions and images](#customizing-the-options) and for the [number of records](#loading-the-options) to load.

You may also let your team create, edit or choose the records of a type in a window:

```php title="app/Admin/BannerResource.php"
MorphType::make(Product::class, fn (Columns $product) => $product->name)->tableSelect(),
MorphType::make(Category::class, fn (Columns $category) => $category->name)->createOptionForm()->editOptionForm(),
```

### Using the field in a repeater

You may use the field in a [repeater](repeater.md) too. Its types can't open forms or tables there, so leave out those methods. The items must be related records whose model has the relationship:

```php title="app/Models/Slide.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** A slide of the home page's carousel, which opens a product or a category. */
final class Slide extends Model
{
    /** @return MorphTo<Model, $this> */
    public function target(): MorphTo
    {
        return $this->morphTo();
    }
}
```

```php title="app/Models/Carousel.php"
use Illuminate\Database\Eloquent\Relations\HasMany;

/** @return HasMany<Slide, $this> */
public function slides(): HasMany
{
    return $this->hasMany(Slide::class);
}
```

Then add the field to the form of the item:

```php title="app/Admin/CarouselResource.php"
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;

Repeater::hasMany($carousel->slides, fn (Columns $slide): array => [
    TextInput::make($slide->heading)->required()->maxLength(80),
    MorphToSelect::make($slide->target, [
        MorphType::make(Product::class, fn (Columns $product) => $product->name),
        MorphType::make(Category::class, fn (Columns $category) => $category->name),
    ])->required(),
]),
```

The items of a JSON column can't hold this field, since they have no relationship.

## Available methods

A relationship select also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| One record | `Select::relationship` | Save the key of the chosen record. |
| Several records | `Select::belongsToMany` | Save the selection through a join table. |
| Starting record | `default`, `defaultUsing` | Choose a record in advance on the create page. |
| Count | `minItems`, `maxItems` | Bound the number of selected records. |
| Join values | `pivotData` | Write fixed values to the join rows. |
| Records | `queryUsing` | Limit the records that can be found and saved. |
| Own record | `ignoreRecord` | Leave out the record being edited. |
| Search | `searchableColumns` | Search other columns than the label's. |
| Details | `optionLabelUsing`, `optionDescriptionUsing`, `optionImageUsing` | Build a label, a description or an image from each record. |
| Loading | `preload`, `optionsLimit` | Load the options with the page or change how many load at a time. |
| Create | `createOptionForm`, `createOptionFormUsing` | Create a record in a window, with its full form or a shorter one. |
| Edit | `editOptionForm` | Edit the chosen record in a window. |
| Table | `tableSelect` | Choose from the related resource's table. |
| Tree | `TreeSelect::relationship`, `expanded` | Show the records as a tree and open its branches. |
| Several models | `MorphToSelect::make`, `MorphType::make` | Choose a type, then one of its records. |
