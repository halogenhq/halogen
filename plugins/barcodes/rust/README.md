# Halogen Barcodes for Laravel Rust

Show, scan and print barcodes and QR codes in your [Halogen](https://halogenhq.dev) panel.

## Install

You need Halogen at the same version.

```shell
cargo add halogen-barcodes
```

Add the plugin to the panel, in `src/admin/mod.rs`:

```rust
use halogen_barcodes::Barcodes;

Panel::new(AdminPolicy::view_panel)
    .resource::<ProductResource>()
    .plugin::<Barcodes>()
```

Keep the code in a column of text. A number would lose its first zeros:

```rust
table.string("barcode").nullable().unique();
```

```rust
#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub barcode: Option<String>,
}
```

A model whose every record has a code needs no `Option`.

## Use a code in a resource

Name the code in the form, the table and the record page:

```rust
use halogen_barcodes::{Barcode, BarcodeFormat};

fn barcode() -> Barcode<Product, Option<String>> {
    Barcode::new(Product::barcode).format(BarcodeFormat::Ean13)
}

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            Barcode::new(Product::barcode).format(BarcodeFormat::Ean13).input().unique(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name), barcode().column("code")))
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([barcode().entry("code")])
    }
}
```

Halogen saves the columns that `form()` itself names, so name the column there and not in a function that it calls.

| Method | What you get |
|---|---|
| `input()` | A text input that checks the code. It takes every setter of a field, such as `required()` and `unique()` |
| `column(name)` | The code as a picture in a list |
| `entry(name)` | The code as a picture on the record's page |

| Setter | What it does |
|---|---|
| `format(format)` | How the code is drawn. Code 128, unless set |
| `label(label)` | Names the code. "Barcode", unless set |
| `without_text()` | Leaves out the characters under the bars |

A code that no column holds comes from a closure, such as the address that a QR code opens:

```rust
Barcode::computed(|product: &Product| format!("https://example.com/p/{}", product.slug))
    .format(BarcodeFormat::QrCode)
    .label("Link")
    .without_text()
    .entry("link")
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

The input checks the characters and the check digit before it saves. `Rule::custom(ValidBarcode(BarcodeFormat::Ean13))` is the same check for an input of your own.

### Scan into a field

A hand scanner types the code and presses Enter. In the field, Enter goes on to the next input and never saves the form.

## Open a record by its code

```rust
Panel::new(AdminPolicy::view_panel)
    .resource::<ProductResource>()
    .resource::<OrderResource>()
    .plugin_with(
        Barcodes::default()
            .opens::<ProductResource>(Product::barcode)
            .opens::<OrderResource>(Order::number),
    )
```

The top bar gets a Scan button. Press it, scan, and the record opens. Several records with one code give a list to choose from.

- The search reads the whole code, so give the column an index.
- It finds the records of the resource that the user may view. A resource that is nested under another has no records here.
- A UPC-A and the EAN-13 that starts with its zero are one code.

`Ctrl+K` searches by name.

## Scan with the camera

The camera of a phone or a computer reads a code too:

```rust
Barcodes::default().camera()
```

The field gets a camera button, and the window of Scan gets "Use the camera". The field reads its own format, and Scan reads all nine. The code goes into the field, or opens the record.

- The panel needs HTTPS, or the browser gives it no camera.
- A server that answers `Permissions-Policy: camera=()` turns the camera off.
- The browser reads the pictures itself. The plugin keeps none and sends none.
- The reader is WebAssembly, so the plugin adds `'wasm-unsafe-eval'` to the `script-src` of the panel's Content Security Policy. Leave `camera()` out and the policy stays as it is.

## Print labels

Say what a label holds and who may print it, then add the action to the table:

```rust
use halogen_barcodes::{BarcodeLabels, Labels, PrintLabels};

#[derive(halogen::Action)]
pub struct PrintProductLabels;

impl BarcodeLabels for PrintProductLabels {
    type Model = Product;
    type User = User;

    fn labels() -> Labels<Product> {
        Labels::new(barcode())
            .text_with(|product| product.name.clone())
            .copies_with(|product| product.stock)
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ability::check(ProductPolicy::view, Some(user), product).await
    }
}

fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions
        .add_collection::<PrintLabels<PrintProductLabels>>()
        .add::<DeleteBulkAction>()
}
```

It opens a page that previews the sheets, where the user chooses the paper, the copies and the first free label of a used sheet.

- In the print window, choose the same paper and keep the scale at 100%, or the labels miss the paper. Chrome chooses the paper itself.
- A record without a code that fits its format gets no label. The page says how many it left out.
- One run takes 1,000 records, and the page prints 2,000 labels.
- The page keeps the labels for an hour in the application's [cache](https://laravel.com/rust/docs/0.x/cache), for that user alone.

| Method | What it does |
|---|---|
| `text_with(text)` | The line above the code |
| `copies_with(copies)` | How many labels a record needs. One, unless set |
| `sizes(sizes)` | The papers to choose from |

A table that prints two kinds of labels has an action for each. Give the second a text of its own, in its `BarcodeLabels`:

```rust
fn label() -> Label {
    "Print shelf labels".into()
}
```

### Paper

`LabelSize::avery_l7160()` and `LabelSize::avery_5160()` are there unless you name others. A roll has one label to a page:

```rust
Labels::new(barcode()).sizes([
    LabelSize::roll(62, 29),
    LabelSize {
        name: "Shelf labels".into(),
        columns: 2,
        rows: 8,
        width: 99.1,
        height: 33.9,
        top: 12.9,
        left: 4.65,
        column_gap: 2.5,
        ..LabelSize::default()
    },
])
```

Every size is in millimetres. A `LabelSize` is on A4, and `paper_width` and `paper_height` name another paper.

## Put a code on a document

The element draws a code outside the panel too, as in an HTML page that a browser turns into a PDF:

```html
<script type="module" src="https://example.com/vendor/barcodes-panel/barcodes-image.js"></script>
<style>
    barcodes-image svg { display: block; height: 25mm; }
</style>

<barcodes-image format="qr_code" value="{{ payment_url }}" without-text></barcodes-image>
```

The attribute `format` takes the name of a format as it serializes, such as `ean_13`.

## Who may scan and print

Everyone in the panel sees the Scan button and may open the page of the labels. Name an ability to choose:

```rust
Barcodes::default().visible_for(ability!(AdminPolicy::use_barcodes))
```

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/rust/docs/0.x/localization):

```json
{
    "Scan a code": "Escanear un código"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- The Scan button opens records. It doesn't count stock or change a record: write a [custom page](https://halogenhq.dev/rust/docs/0.x/panels/custom-pages) for that.
- A label holds one line of text and one code.
- The browser prints, through the computer's own printer.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](LICENSE). The codes are drawn by [bwip-js](https://github.com/metafloor/bwip-js), whose MIT license is in [`dist/licenses.md`](dist/licenses.md) with those of [barcode-detector](https://github.com/Sec-ant/barcode-detector) and [zxing-wasm](https://github.com/Sec-ant/zxing-wasm). [`dist/bwip-js-licenses.txt`](dist/bwip-js-licenses.txt) has those of the two works that bwip-js is made from. The camera is read with [zxing-cpp](https://github.com/zxing-cpp/zxing-cpp), under Apache 2.0, whose text is in [`dist/zxing-cpp-license.txt`](dist/zxing-cpp-license.txt).
