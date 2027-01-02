# Importing

Let your team add and update records from a CSV file or an Excel workbook, with the same rules as the form.

## Introduction

An import reads a spreadsheet and writes each of its rows as a record. Your team uploads the file, checks which column goes to which field and starts the import. It runs in the background. A toast [shows the progress](../actions/queued-actions.md#following-and-cancelling-a-run), and a notification tells them how it ended.

Each row follows the same validation as a record that your team types into the form. The policy and the [lifecycle hooks](lifecycle-hooks.md) apply too.

## Preparing the application

An import runs on your queue. It needs a table of its own, so publish the migration and run it:

```sh
php artisan vendor:publish --tag=halogen-migrations
php artisan migrate
```

The table keeps what happened to each row until the import ends. Halogen writes a record and its row together, so the model must use your default database connection.

The import also needs the `job_batches` table, which Laravel's own migration of the `jobs` table creates. If your application doesn't have it, run `php artisan make:queue-batches-table` and migrate.

You also need a running [queue worker](../production/queues-and-files.md) and [database notifications](../panels/notifications.md) on the panel.

## Adding an import

The `make:halogen-importer` command writes an import from the fields of the resource's form:

```sh
php artisan make:halogen-importer Customer
```

An import lists the columns it can read. Add it to the resource using `import`:

```php title="app/Admin/CustomerResource.php" preview="The Import dialog over the customers, with a field to choose a file."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function import(Columns $customer): Importer
    {
        return Importer::make([
            ImportColumn::make($customer->name)
                ->requiredMapping()
                ->example('Olivia Martin'),
            ImportColumn::make($customer->email)
                ->requiredMapping()
                ->guess('E-mail', 'Email address')
                ->example('olivia@example.com'),
            ImportColumn::make($customer->phone)
                ->sensitive()
                ->ignoreBlankState(),
            ImportColumn::make($customer->country)
                ->requiredMapping()
                ->example('Canada'),
        ])->resolveRecord($customer->email);
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable(),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
            TextColumn::make($customer->email),
        ]);
    }
}
```

An **Import** button appears above the list. If you [choose the header buttons](listing-records.md) yourself, it comes after them. List `ImportAction::make()` to give it another place.

Every column needs a field in the resource's form, because the form validates the value.

A CSV file may separate its values with commas, semicolons, tabs or bars. If a quoted value never closes, or text follows its closing quote, Halogen refuses the file before it writes a record. A quote inside a value without quotes is plain text, as in `5" pipe`.

Halogen reads a CSV file as UTF-8, or as UTF-16 if it starts with a byte order mark. If the file is neither, Halogen reads it as Windows-1252, which Excel saves in Western Europe. If your files come from a program that uses another encoding, name it using `csvEncoding`:

```php title="app/Admin/CustomerResource.php"
public function import(Columns $customer): Importer
{
    return Importer::make([
        ImportColumn::make($customer->name)->requiredMapping(),
        ImportColumn::make($customer->email)->requiredMapping(),
    ])->csvEncoding('windows-1250');
}
```

Use a name from the [WHATWG Encoding Standard](https://encoding.spec.whatwg.org/#names-and-labels), such as `windows-1250` for Polish, `windows-1258` for Vietnamese or `shift_jis` for Japanese. UTF-8 files still work, so one import can take both. If a file has a byte that the encoding doesn't know, Halogen refuses it. This needs PHP's `iconv` extension.

### Reading Excel workbooks

Your team may also upload an Excel workbook. Halogen reads its first sheet.

This needs OpenSpout 5.21.0 or later, which you add to your application:

```sh
composer require openspout/openspout:^5.21
```

Without it, the import takes CSV files, and tells the user why it refuses a workbook. Halogen also refuses workbooks with an older version, because it has a [known security problem](https://github.com/openspout/openspout/security/advisories/GHSA-pq3h-25qj-3r5g). This includes an application with a Filament 5 panel, which uses OpenSpout 4.

## Matching the file's headers

Halogen compares each header with the field's label and name, and fills in the matches it finds. Your team can correct them before the import starts. If the file has a header twice, an import that reads it asks your team to rename one. These methods help with that step:

- `requiredMapping` refuses to start until your team matches this field to one of the file's columns.
- `guess` lists other headers that mean the same, such as "E-mail".
- `label` changes the name that your team sees.
- `example` puts a value in the example file that the dialog offers.

A [translatable field](../panels/languages.md) becomes one column per language, such as `name_en`. Only the first language keeps the required match and the example. None of them uses the other headers you listed.

If the file starts with a title or a note, skip those rows using `headerOffset`. Blank rows don't count.

## Updating existing records

By default, each row creates a record. To update the records you have, name a column that identifies them using `resolveRecord`. In the first example, a row with a known email updates that customer, and any other row creates one. If several records have the same value, the row fails.

:::warning
Add a unique index to that column. Without it, two rows that run at the same time could create the same customer twice if your cache store has no locks.
:::

Some files should only update. For example, a supplier's price list should never add a product. To refuse the rows that match nothing, add `updateOnly`:

```php title="app/Admin/ProductResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

/** The supplier's price list, which writes `1.299,50` for 1,299.50. */
public function import(Columns $product): Importer
{
    return Importer::make([
        ImportColumn::make($product->sku)
            ->label('SKU')
            ->requiredMapping()
            ->guess('Item number'),
        ImportColumn::make($product->price)
            ->castUsing(fn (string $cell): string => strtr($cell, ['.' => '', ',' => '.'])),
        ImportColumn::make($product->stock)
            ->guess('Available', 'Qty')
            ->ignoreBlankState(),
    ])
        ->resolveRecord($product->sku)
        ->updateOnly()
        ->headerOffset(2);
}
```

By default, a blank cell clears the field, or leaves it at the default of the form when the row creates a record. Here, `ignoreBlankState` keeps the stock that the store already has.

## Converting a cell

Halogen reads a cell the way your team writes it in the form:

- A toggle or a checkbox takes `yes`, `on`, `true` or `1`, and `no`, `off`, `false` or `0`, in any case.
- A field with options takes the value that you save or the label that your team sees, in any case. If two options have that label, the row fails. A select that loads its options as your team types, or that lists [countries, currencies, languages or time zones](../forms/select.md#countries-currencies-languages-and-time-zones), takes the value alone.
- A field that [saves its amount in cents](../forms/text-input.md#saving-amounts-in-cents) takes the amount itself. For $19.99, the file has `19.99`. An amount with too many decimals, such as `19.999`, fails its row.
- A date and time, such as `2026-12-07 16:05`, is in the time zone of the person who imports the file, or in [the field's own](../forms/date-time-picker.md#timezone). A time with an offset, such as `2026-12-07T16:05:00+07:00`, keeps it.
- A [key-value field](../forms/key-value.md) takes its pairs as JSON, such as `{"Color": "Red", "Size": "M"}`. Pairs in an order are a list, such as `[["Color", "Red"], ["Size", "M"]]`.

If a file writes a value in another way, you may convert the text of a cell using `castUsing`. In the previous example, it turns `1.299,50` into `1299.50` before the form validates it. Return an empty string to treat the cell as blank.

If a field takes a list, one cell holds all its items. Halogen splits the cell at each comma if the model casts the column to an array. You may set another separator using `separator`. If an item contains the separator, put it in quotes, as in `"Tea, coffee", Milk`. An [export](exporting.md#calculating-a-value) writes such an item the same way.

### Finding a related record

A spreadsheet has the name of a category, but the product stores its key. `ImportColumn::relationship` looks up the category by its name:

```php title="app/Admin/ProductResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

public function import(Columns $product): Importer
{
    return Importer::make([
        ImportColumn::make($product->name)->requiredMapping(),
        ImportColumn::relationship($product->category->name)
            ->label('Category')
            ->fallback('Uncategorized'),
        ImportColumn::belongsToMany($product->tags->name),
    ]);
}
```

The form needs a [relationship select](../forms/relationship-select.md) for the category. If no category has that name, or several do, the row fails. In this example, `fallback` uses the "Uncategorized" category when none has it.

A product may also have several tags. `ImportColumn::belongsToMany` reads their names from one cell, as in `Kitchen, Gifts`, and finds each of them the same way. The form needs a [select of several related records](../forms/relationship-select.md#many-to-many-relationships) for the tags. The product ends up with exactly the tags in the cell, and a blank cell removes them all unless you add `ignoreBlankState`.

### Filling a field that stores its own value

A plugin's field may keep its value outside the model, using a `RelatedValue`. An import can fill it if the value knows how to read a cell.

Implement the `ImportsValue` interface on the value. Its `import` method turns the text into a value. Then name the field with `input`, as in `ImportColumn::make($product->input('tag_slugs'))`.

## Filling in values the file doesn't have

If the file leaves out a field that your table needs, you may give each created record a value using `fillOnCreate`. It doesn't change a record that already exists:

```php title="app/Admin/CustomerResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

public function import(Columns $customer): Importer
{
    return Importer::make([
        ImportColumn::make($customer->name)->requiredMapping(),
        ImportColumn::make($customer->email)->requiredMapping(),
    ])
        ->resolveRecord($customer->email)
        ->fillOnCreate($customer->country, 'Canada');
}
```

### Asking for the value

If the value differs from file to file, ask your team for it in the dialog. Declare the answers as a class that implements `Input` and pass their fields to `options`. Then use an answer in `fillOnCreateUsing`:

```php title="app/Admin/CustomerImportOptions.php"
use Halogen\Action\Input;

final readonly class CustomerImportOptions implements Input
{
    /** @param int $discount  The percent off every order of the customers that the file adds. */
    public function __construct(public int $discount = 0) {}
}
```

```php title="app/Admin/CustomerResource.php" preview="The Import dialog with a Discount slider under the file field."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Slider;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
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

    public function import(Columns $customer): Importer
    {
        return Importer::make([
            ImportColumn::make($customer->name)->requiredMapping(),
            ImportColumn::make($customer->email)->requiredMapping(),
            ImportColumn::make($customer->country)->requiredMapping(),
        ])
            ->resolveRecord($customer->email)
            ->fillOnCreateUsing(
                $customer->discount,
                fn (CustomerImportOptions $options): int => $options->discount,
            )
            ->options(CustomerImportOptions::class, fn (Columns $options): array => [
                Slider::make($options->discount)
                    ->maxValue(30)
                    ->step(5)
                    ->helperText('Percent off every order of the customers that the file adds.'),
            ]);
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->country)->required()->maxLength(100),
            Slider::make($customer->discount)->maxValue(30)->step(5),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }
}
```

An answer may also decide how to read a cell. The function of `castUsing` receives the answers as its second argument:

```php title="app/Admin/PriceImportOptions.php"
use Halogen\Action\Input;

final readonly class PriceImportOptions implements Input
{
    /** @param bool $decimal_comma  Whether the file writes 1.299,50 for 1,299.50. */
    public function __construct(public bool $decimal_comma) {}
}
```

```php title="app/Admin/ProductResource.php"
use Halogen\Form\Toggle;

public function import(Columns $product): Importer
{
    return Importer::make([
        ImportColumn::make($product->sku)->requiredMapping(),
        ImportColumn::make($product->price)->castUsing(
            fn (string $cell, PriceImportOptions $options): string => $options->decimal_comma
                ? strtr($cell, ['.' => '', ',' => '.'])
                : str_replace(',', '', $cell),
        ),
    ])
        ->resolveRecord($product->sku)
        ->options(PriceImportOptions::class, fn (Columns $options): array => [
            Toggle::make($options->decimal_comma),
        ]);
}
```

The fields can't include a file upload or the user's current password.

## Importing related records

A [relation manager](managing-relationships.md) has its own `import`. The rows belong to the owner your team has open, so the file needs no customer column:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

public function import(Columns $order): Importer
{
    return Importer::make([
        ImportColumn::make($order->number)->requiredMapping(),
        ImportColumn::make($order->total)->requiredMapping(),
        ImportColumn::make($order->shipping_country)->requiredMapping(),
        ImportColumn::make($order->placed_at)->requiredMapping(),
    ]);
}
```

An import that creates records needs the manager to offer **Create**. If you set its `headerActions`, keep `CreateAction` in the list, or add `updateOnly` to the import. Each job looks the owner up again before it writes. If the person who started the import can't reach that customer by then, the job writes nothing.

## Deciding who can import

By default, a user who can create records can import them. An import that only updates asks for permission to list the records instead. To decide separately, add `import` to the policy.

Halogen still checks each row. The user needs permission to create the record, or to update the one it matches.

## Understanding failed rows

A row that fails doesn't stop the others. The notification offers a CSV of the failed rows, with the reason beside each one. Your team can correct that file and import it. A single quote before a value such as `=1+1` keeps the spreadsheet from running it as a formula, and the import takes the quote off again.

If your database refuses a row or a hook fails on it, the file only says that something went wrong with it. The error goes to your log.

That file repeats the cells of the row, and a reason may quote one. If a column holds private data, leave it out of both using `sensitive`, as the first example does for the phone number. If the import requires that column, your team adds it to the file again.

If a job stops halfway, the queue runs it again, three times at most. Each attempt skips the rows that are already written, so none is written twice. If the last attempt fails too, the import stops and a notification says so. The written rows stay, and **Try again** in the notification goes on from there.

## Limiting the file

By default, a file may be 20 MiB and have 10,000 rows, and each job writes 100 rows. You may change these limits:

- `maxBytes` sets the size of the file in bytes.
- `maxRows` sets the number of rows, at least one.
- `chunkSize` sets the rows that each job writes, at least one. Use fewer if each row takes long to write.
- `fileDisk` chooses the disk that holds the uploaded file. It must be private, since the files may hold personal data.

Here is an import with all four:

```php title="app/Admin/CustomerResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

public function import(Columns $customer): Importer
{
    return Importer::make([ImportColumn::make($customer->email)->requiredMapping()])
        ->maxBytes(5 * 1024 * 1024)
        ->maxRows(2_000)
        ->chunkSize(50)
        ->fileDisk('imports');
}
```

PHP has limits of its own for an upload, `upload_max_filesize` and `post_max_size`. Raise both in `php.ini` if a file is larger than they allow. 

Two other limits are fixed. A row may have 200 columns. A workbook may grow to ten times the file limit once it's unpacked.

## Available methods

These methods map a file to your records and control how it's written.

| Option | Method | Does |
|---|---|---|
| Button | `import`, `Importer::make` | Offer an import above the list. |
| Header button | `ImportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `Importer::make`, `ImportColumn::make` | Choose the fields a file can fill. |
| Workbooks | `openspout/openspout` | Accept Excel files. |
| Name | `label` | Change the name your team sees. |
| Other headers | `guess` | List headers that mean the same. |
| Required column | `requiredMapping` | Refuse to start until this field has a column. |
| Example | `example` | Add a value to the example file. |
| Encoding | `csvEncoding` | Name the encoding of CSV files that aren't UTF-8. |
| Skipped rows | `headerOffset` | Skip rows before the header. |
| Match | `resolveRecord` | Find the record that a row updates. |
| Updates only | `updateOnly` | Refuse rows that match nothing. |
| Conversion | `castUsing` | Convert the text of a cell. |
| Lists | `separator` | Split a cell into items. |
| Blank cells | `ignoreBlankState` | Keep the stored value. |
| Related record | `ImportColumn::relationship`, `fallback` | Find a related record by its title. |
| Several related records | `ImportColumn::belongsToMany` | Find related records by their titles. |
| Plugin's field | `ImportsValue`, `input` | Fill a field that has its own `RelatedValue`. |
| Fixed value | `fillOnCreate`, `fillOnCreateUsing` | Set a field on created records. |
| Questions | `options` | Add fields to the dialog. |
| Private column | `sensitive` | Leave a column out of the file of failed rows. |
| Limits | `maxBytes`, `maxRows`, `chunkSize` | Limit the file and the size of each job. |
| Disk | `fileDisk` | Choose where files are stored. |
