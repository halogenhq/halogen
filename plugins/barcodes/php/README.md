# Halogen Barcodes for Laravel PHP

Show, scan and print barcodes and QR codes in your [Halogen](https://halogenhq.dev) panel.

## Install

You need Halogen at the same version.

```shell
composer require halogen/barcodes
```

Add the plugin to the panel, in its provider:

```php
use Halogen\Barcodes\Barcodes;

return Panel::make('admin')
    ->resources([ProductResource::class])
    ->plugins([Barcodes::make()]);
```

Keep the code in a column of text. A number would lose its first zeros:

```php
$table->string('barcode')->nullable()->unique();
```

## Use a code in a resource

Name the code once, then use it in the form, the table and the record page:

```php
use Halogen\Barcodes\Barcode;
use Halogen\Barcodes\BarcodeFormat;

/** @param Columns<Product> $product */
private static function barcode(Columns $product): Barcode
{
    return Barcode::make($product->barcode)->format(BarcodeFormat::Ean13);
}

public function form(Columns $product): Form
{
    return Form::make([
        TextInput::make($product->name)->required(),
        self::barcode($product)->input()->unique(),
    ]);
}

public function table(Columns $product): Table
{
    return Table::make([TextColumn::make($product->name), self::barcode($product)->column('code')]);
}

public function infolist(Columns $product): Infolist
{
    return Infolist::make([self::barcode($product)->entry('code')]);
}
```

| Method | What you get |
|---|---|
| `input()` | A text input that checks the code. It takes every setter of a field, such as `required()` and `unique()` |
| `column($name)` | The code as a picture in a list |
| `entry($name)` | The code as a picture on the record's page |

| Setter | What it does |
|---|---|
| `format($format)` | How the code is drawn. Code 128, unless set |
| `label($label)` | Names the code. "Barcode", unless set |
| `withoutText()` | Leaves out the characters under the bars |

A code that no column holds comes from a closure, such as the address that a QR code opens:

```php
Barcode::computed(fn (Product $product): string => route('products.show', $product))
    ->format(BarcodeFormat::QrCode)
    ->label('Link')
    ->withoutText()
    ->entry('link')
```

### Formats

| Format | What it takes |
|---|---|
| `Ean13`, `UpcA` | 13 or 12 digits. The code on a product in a shop |
| `Ean8`, `UpcE` | 8 digits. The short ones, for a small package |
| `Itf14` | 14 digits. A box of products |
| `Code128` | Letters without accents, digits and signs. Your own numbers |
| `Code39` | Capital letters, digits, spaces and the signs `- . $ / + %` |
| `QrCode` | Any text, such as an address |
| `DataMatrix` | Any text, on a small label |

The input checks the characters and the check digit before it saves. `new ValidBarcode(BarcodeFormat::Ean13)` is the same check for a request or a column of your own.

### Scan into a field

A hand scanner types the code and presses Enter. In the field, Enter goes on to the next input and never saves the form.

## Open a record by its code

```php
Barcodes::make()
    ->opens((new Columns(Product::class))->barcode)
    ->opens((new Columns(Order::class))->number)
```

The top bar gets a Scan button. Press it, scan, and the record opens. Several records with one code give a list to choose from.

- The search reads the whole code, so give the column an index.
- It finds the records of the panel's resource of that model that the user may view.
- A UPC-A and the EAN-13 that starts with its zero are one code.

`Ctrl+K` searches by name.

## Scan with the camera

The camera of a phone or a computer reads a code too:

```php
Barcodes::make()->camera()
```

The field gets a camera button, and the window of Scan gets "Use the camera". The field reads its own format, and Scan reads all nine. The code goes into the field, or opens the record.

- The panel needs HTTPS, or the browser gives it no camera.
- A server that answers `Permissions-Policy: camera=()` turns the camera off.
- The browser reads the pictures itself. The plugin keeps none and sends none.
- The reader is WebAssembly, so the plugin adds `'wasm-unsafe-eval'` to the `script-src` of the panel's Content Security Policy. Leave `camera()` out and the policy stays as it is.

## Print labels

Write a bulk action that says what a label holds:

```php
use Halogen\Barcodes\Labels;
use Halogen\Barcodes\PrintLabels;

/** @extends PrintLabels<Product> */
final class PrintProductLabels extends PrintLabels
{
    public function ability(): string
    {
        return 'view';
    }

    public function labels(Columns $product): Labels
    {
        return Labels::make(Barcode::make($product->barcode)->format(BarcodeFormat::Ean13))
            ->textUsing(fn (Product $product): string => $product->name)
            ->copiesUsing(fn (Product $product): int => $product->stock);
    }
}
```

```php
Table::make([...])->toolbarActions([PrintProductLabels::class, DeleteBulkAction::make()])
```

It opens a page that previews the sheets, where the user chooses the paper, the copies and the first free label of a used sheet.

- In the print window, choose the same paper and keep the scale at 100%, or the labels miss the paper. Chrome chooses the paper itself.
- A record without a code that fits its format gets no label. The page says how many it left out.
- One run takes 1,000 records, and the page prints 2,000 labels.
- The page keeps the labels for an hour in the application's [cache](https://laravel.com/docs/cache), for that user alone.

| Method | What it does |
|---|---|
| `textUsing($text)` | The line above the code |
| `copiesUsing($copies)` | How many labels a record needs. One, unless set |
| `sizes($sizes)` | The papers to choose from |

A table that prints two kinds of labels has an action for each. Give the second a text of its own:

```php
public function definition(Definition $action): Definition
{
    return parent::definition($action)->label(__('Print shelf labels'));
}
```

### Paper

`LabelSize::averyL7160()` and `LabelSize::avery5160()` are there unless you name others. A roll has one label to a page:

```php
use Halogen\Barcodes\LabelSize;

->sizes([
    LabelSize::roll(62, 29),
    LabelSize::sheet('Shelf labels', columns: 2, rows: 8, width: 99.1, height: 33.9, top: 12.9, left: 4.65, columnGap: 2.5),
])
```

Every size is in millimetres. `sheet()` is on A4, and `paperWidth` and `paperHeight` name another paper.

## Put a code on a document

The element draws a code outside the panel too, as in an HTML page that a browser turns into a PDF:

```blade
<script type="module" src="{{ asset('vendor/barcodes-panel/barcodes-image.js') }}"></script>
<style>
    barcodes-image svg { display: block; height: 25mm; }
</style>

<barcodes-image format="qr_code" value="{{ $invoice->payment_url }}" without-text></barcodes-image>
```

The attribute `format` takes the values of `BarcodeFormat`, such as `ean_13`.

## Who may scan and print

The Scan button and the page of the labels ask the ability `useBarcodes`, which everyone in the panel has. Define it in a service provider to choose:

```php
Gate::define('useBarcodes', fn (User $user): bool => $user->isWarehouseStaff());
```

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

```json
{
    "Scan a code": "Escanear un código"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- The Scan button opens records. It doesn't count stock or change a record: write a [custom page](https://halogenhq.dev/php/docs/0.x/panels/custom-pages) for that.
- A label holds one line of text and one code.
- The browser prints, through the computer's own printer.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE). The codes are drawn by [bwip-js](https://github.com/metafloor/bwip-js), whose MIT license is in [`dist/licenses.md`](dist/licenses.md) with those of [barcode-detector](https://github.com/Sec-ant/barcode-detector) and [zxing-wasm](https://github.com/Sec-ant/zxing-wasm). [`dist/bwip-js-licenses.txt`](dist/bwip-js-licenses.txt) has those of the two works that bwip-js is made from. The camera is read with [zxing-cpp](https://github.com/zxing-cpp/zxing-cpp), under Apache 2.0, whose text is in [`dist/zxing-cpp-license.txt`](dist/zxing-cpp-license.txt).
