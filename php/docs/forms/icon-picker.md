# Icon Picker

Let your team search for an icon and save its name.

## Introduction

An icon picker lets your team choose an icon by looking at it. For example, each category of the shop may have an icon in the store's menu:

```php title="app/Admin/CategoryResource.php" preview="An open Icon picker with a search box above a grid of icons, where the headphones are chosen."
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\IconPicker;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            IconPicker::make($category->icon)->nullable()->helperText("The shelf's icon in the store's menu."),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
```

The picker offers every [Lucide](https://lucide.dev/icons/) icon. It doesn't offer the icons of an [icon set](../panels/appearance.md#icon-sets) that you added to the panel. Your team may search by the words of an icon's name, such as "shopping bag".

The name of the icon is saved in a text column, such as `headphones`. When the form is submitted, the server refuses a name that doesn't belong to an icon.

If you call the `nullable` method, the input also has a button to clear the icon.

Like every field, an icon picker has methods for its [label, help and required mark](fields.md).

## Showing the chosen icon

To draw the icon in a list, pass the same field to an [icon column](../tables/icon-column.md#showing-a-stored-icon). It finds the icon from the saved name:

```php title="app/Admin/CategoryResource.php" preview="Headphones, a speaker and a watch, each beside the name of its category."
use Halogen\Table\IconColumn;
use Halogen\Table\TextColumn;

IconColumn::make($category->icon),
TextColumn::make($category->name),
```

On the View page, an [icon entry](../infolists/icon-entry.md#showing-a-stored-icon) does the same.

## Limiting the icons

If your store only uses a few icons, pass them to the `only` method:

```php title="app/Admin/CategoryResource.php" preview="An open Icon picker offering headphones, a speaker, a watch and a camera."
use Halogen\Form\IconPicker;
use Halogen\Schema\Icon;

IconPicker::make($category->icon)->nullable()->only(Icon::Headphones, Icon::Speaker, Icon::Watch, Icon::Camera),
```

The picker shows them in this order, and the server refuses any other icon.

## Setting a default value

You may start the create page with an icon using the `default` method:

```php title="app/Admin/CategoryResource.php" preview="An Icon input holding a package on the create page."
use Halogen\Form\IconPicker;
use Halogen\Schema\Icon;

IconPicker::make($category->icon)->nullable()->default(Icon::Package),
```

If you limit the icons, the default must be one of them, or the panel doesn't start.

If the icon depends on who opens the form, pass a function to `defaultUsing`. A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

An icon picker also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Icon | `IconPicker::make` | Pick an icon and save its name. |
| Choices | `only` | Offer these icons in this order and reject any other. |
| Initial value | `default`, `defaultUsing` | Prefill the create page. |
