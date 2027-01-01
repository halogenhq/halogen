# Halogen Documents for Laravel Rust

Give the records of your [Halogen](https://halogenhq.dev) panel a PDF, such as an order's invoice. You write the view, and Spatie's [laravel-pdf](https://github.com/spatie/laravel-pdf-rust) prints it.

## Install

You need Halogen at the same version, and Chromium on the server. On Debian or Ubuntu, also in a Dockerfile:

```shell
apt-get install -y chromium fonts-noto-core fonts-noto-cjk
```

The fonts are for languages that the image has no letters of. Ubuntu's own `chromium` is a snap, which a container can't run: install [Chrome](https://www.google.com/chrome/) there, and name it in `LARAVEL_PDF_CHROME_BINARY`.

Add the plugin:

```shell
cargo add halogen-documents
```

Say who may see the Documents page, and who may email and delete files there:

```rust
impl halogen_documents::DocumentsUser for User {
    fn can_view_documents(&self) -> bool {
        self.is_staff()
    }

    fn can_manage_documents(&self) -> bool {
        self.is_admin()
    }
}
```

The page lists the kept files of every record, so allow only your own staff.

Run `migrate`, which creates `halogen_documents` and `halogen_document_sends`.

## Write a document

A document is a type with a view, its data and who may open it:

```rust
use halogen_documents::{Document, DocumentDefinition};
use laravel::auth::Access;
use serde_json::{Value, json};

pub struct Invoice;

impl Document for Invoice {
    const ID: &'static str = "invoice";
    type Model = Order;
    type User = User;

    fn definition(document: DocumentDefinition<Order>) -> DocumentDefinition<Order> {
        document
            .label("Invoice")
            .plural_label("Invoices")
            .view("documents.invoice")
            .file_name_with(|order, _key| format!("Invoice {}", order.number))
            .kept()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::view(user, order))
    }

    async fn data(order: &Order, _key: &str) -> laravel::Result<Value> {
        Ok(json!({ "number": order.number, "customer": order.customer, "total": order.total }))
    }
}
```

The view is a template of yours, in `resources/views/documents/invoice.html`:

```html
<!doctype html>
<html>
    <body>
        <h1>Invoice {{ number }}</h1>
        <p>{{ customer }}</p>
    </body>
</html>
```

The template escapes each value. Never mark a value `safe` that a user wrote: the browser that prints the page would run it, inside your network.

Your application gives an invoice its number. The plugin counts only the versions of a file.

## Add the actions

Name the documents in the plugin, in `src/admin/mod.rs`:

```rust
use halogen_documents::Documents;

Panel::new(AdminPolicy::view_panel)
    .plugin_with(Documents::default().document::<Invoice>().navigation_group("Shop"))
```

Then add their actions to the resource:

```rust
use halogen_documents::{EmailDocument, OpenDocument, OpenDocuments, RemakeDocument};

fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions
        .add::<OpenDocument<Invoice>>()
        .add::<EmailDocument<Invoice>>()
        .add::<RemakeDocument<Invoice>>()
}

fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions.add_collection::<OpenDocuments<Invoice>>()
}
```

| Action | What it does |
|---|---|
| `OpenDocument` | Opens the record's document over the page |
| `OpenDocuments` | Opens the documents of a selection in one file, at most 50 at once |
| `EmailDocument` | Emails the record's document, to an address that the user can change |
| `EmailDocuments` | Emails each selected record's document to its own address |
| `RemakeDocument` | Makes the next version of a kept document |

## Options

| `DocumentDefinition` | What it does |
|---|---|
| `view("documents.invoice")` | Prints this view. Every document needs one |
| `label`, `plural_label`, `email_label`, `remake_label` | Name the buttons |
| `icon(Icon::Receipt)` | Sets the icon of the open buttons |
| `file_name_with(\|order, key\| ..)` | Names the file |
| `pdf_with(\|pdf, order\| ..)` | Sets the paper, the margins, the header, the footer and anything else of Spatie's builder |
| `locale_with(\|order\| ..)` | Writes the document and its email in the record's language |
| `keys_with("Month", \|\| ..)` | Lets the user choose which document, such as a month's |
| `kept()` | Keeps the file |
| `retention(365.days())` | Deletes kept files after this time |
| `recipient_with(\|order\| ..)` | Gives the address of the record |
| `mail_with(\|order, file\| ..)` | Writes the email |
| `queued()` | Works on a selection on the queue, with no limit of 50 |

Number the pages in a footer:

```rust
use halogen_documents::spatie_pdf::{Format, Unit};

.pdf_with(|pdf, _order| {
    pdf.format(Format::A4)
        .margins(20.0, 15.0, 20.0, 15.0, Unit::Millimeter)
        .footer_view("documents.footer", json!({}))
})
```

## Keep the files

Without `kept()`, each opening prints the record as it is at that moment.

With `kept()`, the first opening makes the file and the later ones open the same file. **Make again** makes the next version, and the older ones stay on the Documents page. Your own code can make one too, such as when an order is paid:

```rust
halogen_documents::keep::<Invoice>(&order, "").await?;
```

`kept` reads the newest file, and `remake` makes another version.

The files are on the disk that `DOCUMENTS_DISK` names, `local` by default. Use a private disk. A kept file holds the personal data of its record, also after you delete the record. `retention` has [`halogen:prune`](https://halogenhq.dev/rust/docs/0.x/production/queues-and-files) delete it in time.

Show the files on the record's own page:

```rust
use halogen::entries::FileEntry;
use halogen_documents::kept_files;

FileEntry::loaded("documents", |order: &Order| order.id, kept_files::<Order>)
    .disk("local")
    .visible_for(|user: &User| user.is_staff())
```

Whoever sees the entry can open the files.

## Send by email

An email carries the kept file, in words of yours:

```rust
use laravel::mail::Message;

.kept()
.recipient_with(|order| order.email.clone())
.mail_with(|order, invoice| {
    Ok(Message::new()
        .subject(format!("Invoice {}", order.number))
        .text("Your invoice is attached.")
        .attach(invoice))
})
```

The email goes through your queue. The Documents page shows who it was last sent to. The [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), if the panel has one, holds each address.

## Print elsewhere

| Variable | What it does |
|---|---|
| `LARAVEL_PDF_DRIVER` | Prints with another driver of Spatie's, such as `gotenberg` |
| `GOTENBERG_URL` | The address of [Gotenberg](https://gotenberg.dev) 8, which brings its own Chromium |
| `LARAVEL_PDF_CHROME_BINARY` | The browser, `chromium` by default |
| `LARAVEL_PDF_CHROME_NO_SANDBOX` | Set it to `true` in a container without user namespaces |

To print with a factory of your own, pass it to `Documents::pdf`.

Chrome takes some 200 MB of memory for each document. For large selections, call `queued()` and give the queue one worker. The panel then needs [`database_notifications`](https://halogenhq.dev/rust/docs/0.x/panels/notifications), where the user gets the file.

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel::authorize_with`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `DocumentsPolicy::view_any` | Opening the Documents page | `can_view_documents` |
| `DocumentsPolicy::delete` | Deleting a file there | `can_manage_documents` |
| `OpenKeptDocument::authorize` | Opening a file there | `can_view_documents` |
| `EmailKeptDocument::authorize` | Emailing a file from there | `can_manage_documents` |
| `OpenInvoice::authorize`, `OpenSelectedInvoice::authorize` | Opening a record's invoice | `Document::authorize` |
| `EmailInvoice::authorize`, `EmailSelectedInvoice::authorize`, `RemakeInvoice::authorize` | Emailing it and making it again | `Document::authorize_changes` |

`DocumentsPolicy::view`, `DocumentsPolicy::create` and `DocumentsPolicy::update` are in the list too, but nothing uses them.

In a panel with tenants, the page lists the files that were made in the open tenant.

## Test your documents

Spatie's fake records what would be printed, so a test needs no browser:

```rust
use halogen_documents::spatie_pdf::testing::{FakeDriver, PdfFake};
use halogen_documents::spatie_pdf::{PdfBuilder, PdfFactory};

let fake = PdfFake::default();
Documents::default()
    .document::<Invoice>()
    .pdf(PdfFactory::new(PdfBuilder::new(FakeDriver).fake(&fake)));

fake.assert_view_is("documents.invoice");
fake.assert_see(&["Invoice 1001", "Linh"]);
```

Check what the plugin kept, and the address that it went to:

```rust
use halogen_documents::testing::{assert_document_kept, assert_document_sent};

let invoice = assert_document_kept::<Invoice>(&order, "").await;
assert_eq!(invoice.version, 1);

assert_document_sent::<Invoice>(&order, "", "linh@example.com").await;
```

The empty text is the key, for a document without [`keys_with`](#options).

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/rust/docs/0.x/localization):

```json
{
    "Make again": "Generar de nuevo"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A file of several documents has no bookmarks and no tags for a screen reader. Each document alone keeps what Chrome writes.
- It joins only the files that it printed itself.
- It makes no signed PDF, no PDF/A and no electronic invoice.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](LICENSE)
