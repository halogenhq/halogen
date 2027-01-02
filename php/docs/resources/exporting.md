# Exporting

Let your team download the records of a list as a CSV file, an Excel workbook or a format of your own.

## Introduction

An export downloads the records of a list as a file. It follows the search, filters and sort on the screen, so your team gets the records they see.

Use `export` on a resource to show an **Export** button above its list:

```php title="app/Admin/ProductResource.php" preview="The Export dialog over the products, with a checkbox for each column."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function export(Columns $product): Exporter
    {
        return Exporter::make();
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable()->description($product->sku),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->stock)->numeric(0)->sortable(),
        ]);
    }
}
```

By default, the file has the table's columns, except images. The dialog lets your team leave some out. A column with `toggleableHiddenByDefault` starts unchecked. If a user hides another column in the table, it stays checked in the dialog.

If you [choose the list's header buttons](listing-records.md) yourself, the export button comes after them. List `ExportAction::make()` to give it another place.

### Generating an export

The `make:halogen-exporter` command adds an export to the resource of a model:

```sh
php artisan make:halogen-exporter Product
```

The export has the table's columns. To add others, [write them yourself](#adding-and-changing-columns). Add `--xlsx` to offer an Excel workbook beside the CSV.

## Adding and changing columns

If the file needs more than the table shows, you may add columns using `Exporter::make`:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;

public function export(Columns $product): Exporter
{
    return Exporter::make([
        ExportColumn::make($product->sku)->label('SKU'),
        ExportColumn::relationship($product->category->name)->label('Category'),
        ExportColumn::make($product->price)->prefix('$'),
        ExportColumn::make($product->status)->formatUsing(
            fn (string $status): string => strtoupper(ProductStatus::from($status)->name),
        ),
        ExportColumn::sum($product->orderItems->quantity)->label('Units sold'),
        ExportColumn::make($product->description)->limit(200),
    ]);
}
```

The table's columns come first, and yours follow in this order. If yours has the same name as a table column, it replaces that one.

A column takes its value from the record or, with `ExportColumn::relationship`, from a related record. These methods change how the value looks:

- `label` sets the header.
- `prefix` and `suffix` add text around the value.
- `limit` shortens a long text and ends it with `...`.

If a table column is hidden from some users with `visibleFor`, those users can't export it either. A [translatable field](../panels/languages.md) becomes one column per language.

### Calculating a value

You may calculate a value that no column holds using `stateUsing`, which receives the record. If a value is a list, such as a product's tags, `separator` sets the text between its items:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;

public function export(Columns $product): Exporter
{
    return Exporter::make([
        ExportColumn::make($product->name),
        ExportColumn::make($product->stock)
            ->label('To order')
            ->stateUsing(fn (Product $product): int => max(0, 10 - $product->stock)),
        ExportColumn::relationship($product->tags->name)
            ->label('Tags')
            ->separator('; '),
    ]);
}
```

By default, the items are separated by a comma and a space. An item that contains the separator, or that starts with a quote, is written in quotes, as in `"Tea, coffee", Milk`. The pairs of a [key-value field](../forms/key-value.md) are written as JSON, which an [import](importing.md) reads.

If the value doesn't belong to any column of the model, use `ExportColumn::computed` to give it a name and a function.

To only change the text of a value, use `formatUsing`. It receives the value instead of the record, and runs once for each item of a list. An empty value stays empty.

### Counting and adding up related records

A column may also sum up a relationship. `ExportColumn::count` writes the number of related records. `ExportColumn::sum` and `ExportColumn::avg` write the total or the average of one of their columns. `ExportColumn::max` and `ExportColumn::min` write its largest and its smallest value:

```php title="app/Admin/CustomerResource.php"
public function export(Columns $customer): Exporter
{
    return Exporter::make([
        ExportColumn::make($customer->name),
        ExportColumn::count($customer->orders)->label('Orders'),
        ExportColumn::sum($customer->orders->total)->label('Spent'),
        ExportColumn::avg($customer->orders->total)->label('Average order'),
    ]);
}
```

### Starting with no columns checked

If there are many columns and your team usually needs only a few, you may start with none checked using `withoutDefaultSelection`:

```php title="app/Admin/ProductResource.php" preview="The Export dialog over the products, with every column unchecked."
public function export(Columns $product): Exporter
{
    return Exporter::make()->withoutDefaultSelection();
}
```

### Allowing formulas

A spreadsheet runs a cell that starts with `=`, `+`, `-` or `@` as a formula. A customer could type one into their name, and it would run on your team's computer. To prevent that, Halogen puts a single quote before such text in a CSV, and [an import](importing.md) takes it off again. It does the same for text that starts with a tab or a line break. A signed number such as `-5` stays as it is.

If a column only holds text that you control, you may turn this off using `withoutFormulaInjectionProtection`:

```php title="app/Admin/ProductResource.php"
public function export(Columns $product): Exporter
{
    return Exporter::make([
        ExportColumn::make($product->sku)
            ->label('SKU')
            ->withoutFormulaInjectionProtection(),
    ]);
}
```

:::warning
Keep the protection on every column that a customer or a member of your team can fill in.
:::

## Asking for options

You may ask a question in the dialog and use the answer in the file. For example, a wholesale price list takes a discount off each price.

Declare the answers as a class that implements `Input` and pass their fields to `options`. Then read them in `formatUsing` or `stateUsing`, which receive them as the second argument:

```php title="app/Admin/PriceListOptions.php"
use Halogen\Action\Input;

final readonly class PriceListOptions implements Input
{
    /** @param int $discount  The percent that the list takes off each price, for a wholesale customer. */
    public function __construct(public int $discount) {}
}
```

```php title="app/Admin/ProductResource.php" preview="The Export dialog with a Discount field under the columns."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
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

    public function export(Columns $product): Exporter
    {
        return Exporter::make([
            ExportColumn::make($product->price)->formatUsing(
                fn (string $price, PriceListOptions $options): string => number_format((float) $price * (100 - $options->discount) / 100, 2, '.', ''),
            ),
        ])->options(PriceListOptions::class, fn (Columns $options): array => [
            TextInput::make($options->discount)
                ->suffix('%')
                ->required()
                ->minValue(0)
                ->maxValue(50)
                ->default(0),
        ]);
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextColumn::make($product->price)->money('USD'),
        ]);
    }
}
```

The fields are validated before the export starts. They can't include a file upload or the user's current password.

## Choosing the format

By default, the file is a CSV that Excel can open. You may offer several formats using `formats`. The dialog then asks for one and starts with the first:

```php title="app/Admin/ProductResource.php" preview="The Export dialog with a choice between Excel and CSV."
use Halogen\Eloquent\Columns;
use Halogen\Export\Csv;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;

public function export(Columns $product): Exporter
{
    return Exporter::make()->formats(new Xlsx, new Csv);
}
```

A workbook keeps numbers as numbers, so your team can add them up without converting them. It runs [in the background](#exporting-in-the-background) if the panel has database notifications.

Workbooks need OpenSpout 5.21.0 or later, which you add to your application:

```sh
composer require openspout/openspout:^5.21
```

Halogen refuses an older version, because it has a [known security problem](https://github.com/openspout/openspout/security/advisories/GHSA-pq3h-25qj-3r5g). An export to Excel then fails until you update the package or take `Xlsx` off the `formats`.

If your application also has a Filament 5 panel, it uses OpenSpout 4. Offer CSV alone until Filament accepts OpenSpout 5.

### Writing your own format

If another system expects a format of its own, you may implement `Halogen\Export\Format`. This one writes a JSON object on each line:

```php title="app/Admin/Exports/JsonLines.php"
use Halogen\Export\Cell;
use Halogen\Export\ExportedColumn;
use Halogen\Export\Format;

/** One JSON object a line, which the warehouse's stock system reads. */
final readonly class JsonLines implements Format
{
    public function id(): string
    {
        return 'json-lines';
    }

    public function label(): string
    {
        return 'JSON Lines';
    }

    public function extension(): string
    {
        return 'jsonl';
    }

    public function contentType(): string
    {
        return 'application/jsonl';
    }

    public function isStreamed(): bool
    {
        return true;
    }

    public function write(mixed $to, array $columns, iterable $rows): void
    {
        $names = array_map(fn (ExportedColumn $column): string => $column->name, $columns);
        foreach ($rows as $cells) {
            $values = array_map(fn (Cell $cell): int|float|string => $cell->value(), $cells);
            fwrite($to, json_encode(array_combine($names, $values), JSON_THROW_ON_ERROR)."\n");
        }
    }
}
```

A format answers a few questions about its file:

- `id` identifies the format in the request. Write it in kebab case.
- `label` is the name that your team sees in the dialog.
- `extension` ends the file's name, without the dot.
- `contentType` tells the browser what kind of file it is.
- `isStreamed` says whether the file can download while it's written. Return `false` if it's only complete after the last record. The export then runs in the background if the panel has database notifications.
- `write` receives the chosen columns and the rows, and writes the file.

Each `ExportedColumn` has a `name` that stays the same and a `label` in the user's language. Use the name for keys that another system reads.

A row is a list of `Cell`. The `value` method returns a number for an amount and text for the rest. If a spreadsheet will open the file, write `safeText` instead, which adds the single quote where it's needed.

Then offer the format like any other:

```php title="app/Admin/ProductResource.php"
use App\Admin\Exports\JsonLines;

public function export(Columns $product): Exporter
{
    return Exporter::make()->formats(new Csv, new JsonLines);
}
```

## Exporting selected records

To let your team export only the rows they select, add `ExportBulkAction` to the toolbar:

```php title="app/Admin/ProductResource.php"
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ExportBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name)->searchable(),
    ])->toolbarActions([ExportBulkAction::make(), DeleteBulkAction::make()]);
}
```

It uses the same columns and formats, so the resource still needs its `export`.

## Exporting related records

A [relation manager](managing-relationships.md) has its own `export`. This one downloads the orders of the customer your team has open:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;

public function export(Columns $order): Exporter
{
    return Exporter::make([
        ExportColumn::make($order->placed_at),
        ExportColumn::make($order->total),
    ]);
}
```

## Deciding who can export

By default, everyone who can list the records can export them. A file is easier to take away than a screen, so you may want a stricter rule. Add `export` to the policy:

```php title="app/Policies/CustomerPolicy.php"
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function export(User $user): Response
{
    return $user->isAdmin()
        ? Response::allow()
        : Response::deny('Only an admin exports the customers.');
}
```

## Exporting in the background

A short CSV downloads at once. A larger export runs on your [queue](../production/queues-and-files.md). A toast says that it's running, and turns into the link when the file is ready. The bell keeps the link too.

This needs [database notifications](../panels/notifications.md) on the panel. Without them, your team has to narrow a long list until it fits the limit. A workbook then downloads directly too, within the same limit.

A background export runs as a [batch of jobs](https://laravel.com/docs/queues#job-batching). Laravel's own migration of the `jobs` table creates the `job_batches` table too. If your application doesn't have it, run `php artisan make:queue-batches-table` and migrate.

If a worker stops halfway, such as during a deployment, the queue runs its job again, three times at most. Your team always gets the file, or a message that the export failed.

### Changing the limits

By default, an export with more than 50,000 records moves to the background. You may change this number using `maxRows`.

A direct download stops after five minutes, and the browser marks it as failed. You may change this time, which is in seconds, using `timeout`:

```php title="app/Admin/ProductResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Export\Exporter;

public function export(Columns $product): Exporter
{
    return Exporter::make()->maxRows(10_000)->timeout(60);
}
```

The time also applies to each job of an export in the background. It has to be shorter than the `retry_after` of your queue connection, after which Laravel hands the job to another worker. Otherwise, the panel's test fails.

If you don't set a time, each job may run for five minutes, or until five seconds before `retry_after`. Laravel's default is 90 seconds, so raise it if your team exports several hundred thousand records.

### Always using the queue

You may send every export to the queue using `queued`. To store the finished files on another disk than the panel's, use `fileDisk`:

```php title="app/Admin/ProductResource.php"
public function export(Columns $product): Exporter
{
    return Exporter::make()->queued()->fileDisk('exports');
}
```

The panel must have database notifications for this. Halogen checks the user's permissions again before it writes the file, and only they can download it.

The export first notes which records the file will have, and in which order. It reads their values afterwards, so the file may include a change made in between.

:::warning
Use a private disk. On a public disk, anyone with the file's address can download it. An export fails if its disk is public, unless you call `allowPublicFilesDisk`.
:::

## Available methods

These methods choose what a file holds and how your team gets it.

| Option | Method | Does |
|---|---|---|
| Button | `export`, `Exporter::make` | Offer an export above the list. |
| Header button | `ExportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `Exporter::make`, `ExportColumn::make` | Add columns, or replace those of the table. |
| Related value | `ExportColumn::relationship` | Write a column of a related record. |
| Totals | `ExportColumn::count`, `sum`, `avg`, `max`, `min` | Count or add up related records, or write their largest or smallest value. |
| Header | `label` | Change the column's header. |
| Value | `stateUsing`, `ExportColumn::computed` | Calculate the value from the record. |
| Text | `formatUsing` | Change the text of the value. |
| Added text | `prefix`, `suffix` | Add text before or after the value. |
| Length | `limit` | Shorten a long text. |
| Lists | `separator` | Set the text between items. |
| Formulas | `withoutFormulaInjectionProtection` | Let a cell start a formula. |
| Checked columns | `withoutDefaultSelection` | Start with no columns checked. |
| Questions | `options` | Add fields to the dialog. |
| Formats | `formats`, `Csv`, `Xlsx` | Choose the formats to offer. |
| Own format | `Format` | Write another kind of file. |
| Selection | `ExportBulkAction` | Export the selected rows. |
| Limits | `maxRows`, `timeout` | Limit a direct download. |
| Queue | `queued` | Always export in the background. |
| Disk | `fileDisk` | Choose where finished files are stored. |
