# Halogen Barcodes for Laravel Go

Show, scan and print barcodes and QR codes in your [Halogen](https://halogenhq.dev) panel.

## Install

You need Halogen at the same version.

```shell
go get github.com/halogenhq/halogen-barcodes/go
```

Add the plugin to the panel, in `admin/panel.go`:

```go
import barcodes "github.com/halogenhq/halogen-barcodes/go"

halogen.NewPanel("admin", policies.ViewPanel).
	Resources(Products()).
	Plugins(barcodes.New[models.User]())
```

Keep the code in a column of text. A number would lose its first zeros:

```go
table.String("barcode").Nullable().Unique()
```

```go
type Product struct {
	ID      int64   `json:"id"`
	Name    string  `json:"name"`
	Barcode *string `json:"barcode"`
}
```

A model whose every record has a code needs no pointer.

## Use a code in a resource

Name the code once, then use it in the form, the table and the record page:

```go
var barcode = barcodes.NewBarcode(func(p *models.Product) **string { return &p.Barcode }).
	Format(barcodes.EAN13)

form.New(form.NewTextInput(&p.Name).Required(), barcode.Input(p).Unique())
table.New(table.NewTextColumn(&p.Name), barcode.Column("code"))
entries.New(barcode.Entry("code"))
```

| Method | What you get |
|---|---|
| `Input(p)` | A text input that checks the code. `p` is what the form's function receives. It takes every setter of a field, such as `Required()` and `Unique()` |
| `Column(name)` | The code as a picture in a list |
| `Entry(name)` | The code as a picture on the record's page |

| Setter | What it does |
|---|---|
| `Format(format)` | How the code is drawn. Code 128, unless set |
| `Label(label)` | Names the code. "Barcode", unless set |
| `WithoutText()` | Leaves out the characters under the bars |

A code that no field holds comes from a function, such as the address that a QR code opens:

```go
barcodes.NewComputedBarcode(func(p *models.Product) string { return "https://example.com/p/" + p.Slug }).
	Format(barcodes.QRCode).
	Label("Link").
	WithoutText().
	Entry("link")
```

### Formats

| Format | What it takes |
|---|---|
| `EAN13`, `UPCA` | 13 or 12 digits. The code on a product in a shop |
| `EAN8`, `UPCE` | 8 digits. The short ones, for a small package |
| `ITF14` | 14 digits. A box of products |
| `Code128` | Letters without accents, digits and signs. Your own numbers |
| `Code39` | Capital letters, digits, spaces and the signs `- . $ / + %` |
| `QRCode` | Any text, such as an address |
| `DataMatrix` | Any text, on a small label |

The input checks the characters and the check digit before it saves. `barcodes.ValidBarcode(barcodes.EAN13)` is the same check for a request of your own.

### Scan into a field

A hand scanner types the code and presses Enter. In the field, Enter goes on to the next input and never saves the form.

## Open a record by its code

```go
products, orders := Products(), Orders()

halogen.NewPanel("admin", policies.ViewPanel).
	Resources(products, orders).
	Plugins(barcodes.New[models.User]().
		Opens(products, func(p *models.Product) **string { return &p.Barcode }).
		Opens(orders, func(o *models.Order) *string { return &o.Number }))
```

The top bar gets a Scan button. Press it, scan, and the record opens. Several records with one code give a list to choose from.

- The search reads the whole code, so give the column an index.
- It finds the records of the resource that the user may view. Pass the value that `Resources` takes. A resource that is nested under another has no records here.
- A UPC-A and the EAN-13 that starts with its zero are one code.

`Ctrl+K` searches by name.

## Scan with the camera

The camera of a phone or a computer reads a code too:

```go
barcodes.New[models.User]().Camera()
```

The field gets a camera button, and the window of Scan gets "Use the camera". The field reads its own format, and Scan reads all nine. The code goes into the field, or opens the record.

- The panel needs HTTPS, or the browser gives it no camera.
- A server that answers `Permissions-Policy: camera=()` turns the camera off.
- The browser reads the pictures itself. The plugin keeps none and sends none.
- The reader is WebAssembly, so the plugin adds `'wasm-unsafe-eval'` to the `script-src` of the panel's Content Security Policy. Leave `Camera()` out and the policy stays as it is.

## Print labels

Add the action to the toolbar of the resource's table and say what a label holds:

```go
resource.ToolbarActions(
	barcodes.NewPrintLabels(policies.ViewProduct, barcodes.NewLabels(barcode).
		TextFunc(func(p *models.Product) string { return p.Name }).
		CopiesFunc(func(p *models.Product) int { return p.Stock })),
	action.NewDeleteBulkAction(),
)
```

It opens a page that previews the sheets, where the user chooses the paper, the copies and the first free label of a used sheet.

- In the print window, choose the same paper and keep the scale at 100%, or the labels miss the paper. Chrome chooses the paper itself.
- A record without a code that fits its format gets no label. The page says how many it left out.
- One run takes 1,000 records, and the page prints 2,000 labels.
- The page keeps the labels for an hour in the application's [cache](https://laravel.com/go/docs/0.x/cache), for that user alone.

| Method | What it does |
|---|---|
| `TextFunc(text)` | The line above the code |
| `CopiesFunc(copies)` | How many labels a record needs. One, unless set |
| `Sizes(sizes...)` | The papers to choose from |

A table that prints two kinds of labels has an action for each. Give the second a name and a text of its own:

```go
barcodes.NewLabels(shelfCode).Name("print-shelf-labels").Label("Print shelf labels")
```

### Paper

`barcodes.AveryL7160` and `barcodes.Avery5160` are there unless you name others. A roll has one label to a page:

```go
barcodes.NewLabels(barcode).Sizes(
	barcodes.Roll(62, 29),
	barcodes.LabelSize{Name: "Shelf labels", Columns: 2, Rows: 8, Width: 99.1, Height: 33.9, Top: 12.9, Left: 4.65, ColumnGap: 2.5},
)
```

Every size is in millimetres. A `LabelSize` is on A4, and `PaperWidth` and `PaperHeight` name another paper.

## Put a code on a document

The element draws a code outside the panel too, as in an HTML page that a browser turns into a PDF:

```html
<script type="module" src="https://example.com/vendor/barcodes-panel/barcodes-image.js"></script>
<style>
    barcodes-image svg { display: block; height: 25mm; }
</style>

<barcodes-image format="qr_code" value="{{.PaymentURL}}" without-text></barcodes-image>
```

The attribute `format` takes the values of `Format`, such as `ean_13`.

## Who may scan and print

Everyone in the panel sees the Scan button and may open the page of the labels. Name an ability to choose:

```go
barcodes.New[models.User]().VisibleFor(policies.UseBarcodes)
```

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

```json
{
    "Scan a code": "Escanear un código"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- The Scan button opens records. It doesn't count stock or change a record: write a [custom page](https://halogenhq.dev/go/docs/0.x/panels/custom-pages) for that.
- A label holds one line of text and one code.
- The browser prints, through the computer's own printer.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE). The codes are drawn by [bwip-js](https://github.com/metafloor/bwip-js), whose MIT license is in [`dist/licenses.md`](dist/licenses.md) with those of [barcode-detector](https://github.com/Sec-ant/barcode-detector) and [zxing-wasm](https://github.com/Sec-ant/zxing-wasm). [`dist/bwip-js-licenses.txt`](dist/bwip-js-licenses.txt) has those of the two works that bwip-js is made from. The camera is read with [zxing-cpp](https://github.com/zxing-cpp/zxing-cpp), under Apache 2.0, whose text is in [`dist/zxing-cpp-license.txt`](dist/zxing-cpp-license.txt).
