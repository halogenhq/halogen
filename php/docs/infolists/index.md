# Infolists

Choose what your team reads on a record's View page, in a confirmation or beside the fields of a form.

## Introduction

An infolist shows one record for your team to read. Every value has a label, and nobody can edit it. Each of these values is called an entry.

By default, a resource's [View page](../resources/viewing-records.md) shows the form with its fields locked. If reading a record calls for other values or another layout, you may give the page an infolist.

For example, someone checks a product before the shop publishes it. They need its photos, status, category, price and stock on one page:

```php title="app/Admin/ProductResource.php" preview="Two overlapping photos of headphones above a green Active badge, the category Headphones, a price of $249.00 and 25 units in stock."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            ImageEntry::make($product->images)
                ->alt('Photo of the product')
                ->disk('public')
                ->stacked()
                ->columnSpanFull(),
            TextEntry::enum($product->status)
                ->badge(),
            TextEntry::relationship($product->category->name)->label('Category'),
            TextEntry::make($product->price)->money('USD'),
            TextEntry::make($product->stock)->numeric(0)->suffix(' units'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }
}
```

The infolist changes the View page only. The form and the table hold just the product's name here, because that's all the team edits and searches for.

## Defining an infolist

Your resource's `infolist` method receives the columns of the model and returns an `Infolist`. Pass the entries to `Infolist::make` in the order you want them to appear.

Each entry takes the column it reads, such as `$product->price`. When the panel starts, Halogen checks that the column exists and that the entry can show it. For example, it accepts a [color entry](color-and-progress-entries.md) on a text and rejects it on a number.

You may arrange the entries in [sections and tabs](../forms/sections.md) or in [grids and groups](../forms/layout.md), as in a form. To change the number of columns, see [entries](entries.md#arranging-entries-in-columns).

## How an entry differs from a field

The browser sends a field's value back when your team saves the form. It never sends back the value of an entry. This means you may show a calculated margin without accepting one from the user.

An entry can also read other records, such as the customer of an order. If the panel has a resource for them, Halogen checks its `viewAny` ability and applies its query scope. A user who can't list the customers receives none of them.

:::warning
If you don't register a resource for the related model, there is nothing to check. Halogen then loads the relationship as it is.
:::

## Where you may use an infolist

- **The View page.** The infolist fills the page, as in the example above.
- **A confirmation.** Pass a function that returns an infolist to the `content` method of a [record action](../actions/modals.md#showing-the-record). The modal shows it above the action's own fields. It can only read the record itself, so leave out relationships and sections that load later.
- **A table row.** Pass an infolist to the table's `expand` method, and each row [opens to show it](../tables/layout.md#expanding-a-row).
- **A form.** You may place a [single entry between the fields](entries.md#using-an-entry-in-a-form), such as the date an order was placed.

## Choosing an entry

Every entry has the same [methods for labels, links and access](entries.md). Choose the entry by the value you want to show:

- For text, dates, amounts and lists, use a [text entry](text-entry.md). It can also show a related or calculated value.
- For a status or a yes or no answer, use an [icon entry](icon-entry.md).
- For photos, use an [image entry](image-entry.md).
- For PDFs, recordings and other files, use a [file entry](file-entry.md).
- For a color or a number with a target, use a [color or progress entry](color-and-progress-entries.md).
- For numbers over time, such as orders per month, use a [sparkline entry](sparkline-entry.md).
- For JSON or a table of specifications, use a [code or key-value entry](code-and-key-value-entries.md).
- For a customer's orders or addresses, use a [repeatable entry](repeatable-entry.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Infolist | `infolist` on the resource | Give the View page its own layout. |
| Entries | `Infolist::make`, `components` | Start an infolist and add the entries in order. |
| Columns | `columns` | Set how many columns the entries share. |
