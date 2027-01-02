# Halogen Documents for Laravel PHP

Give the records of your [Halogen](https://halogenhq.dev) panel a PDF, such as an order's invoice. You write the Blade view, and Spatie's [laravel-pdf](https://spatie.be/docs/laravel-pdf) prints it.

## Install

You need Halogen at the same version, and Chromium on the server. On Debian or Ubuntu, also in a Dockerfile:

```shell
apt-get install -y chromium fonts-noto-core fonts-noto-cjk
```

The fonts are for languages that the image has no letters of. Ubuntu's own `chromium` is a snap, which a container can't run: install [Chrome](https://www.google.com/chrome/) there, and name it in `LARAVEL_PDF_CHROME_BINARY`.

Get the plugin, and the package that speaks to Chromium:

```shell
composer require halogen/documents chrome-php/chrome
```

Choose it in `.env`, since Spatie's own default runs Node:

```ini
LARAVEL_PDF_DRIVER=chrome
```

Say who may see the Documents page, and who may email and delete files there, in a service provider:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('viewDocuments', fn (User $user): bool => $user->isStaff());
    Gate::define('manageDocuments', fn (User $user): bool => $user->isAdmin());
}
```

Nobody sees the page until you define them. It lists the kept files of every record, so allow only your own staff.

Create `halogen_documents` and `halogen_document_sends`:

```shell
php artisan vendor:publish --tag=halogen-documents-migrations
php artisan migrate
```

## Write a document

A document is a class with a view, its data and who may open it:

```php
namespace App\Documents;

use App\Models\Order;
use Halogen\Documents\Document;
use Halogen\Documents\DocumentDefinition;

/** @extends Document<Order> */
final class Invoice extends Document
{
    public function definition(DocumentDefinition $document): DocumentDefinition
    {
        return $document->label('Invoice')
            ->pluralLabel('Invoices')
            ->view('documents.invoice')
            ->dataUsing(fn (Order $order): array => ['order' => $order])
            ->fileNameUsing(fn (Order $order): string => "Invoice {$order->number}")
            ->kept();
    }

    /** A method of the order's policy. */
    public function ability(): string
    {
        return 'view';
    }
}
```

The view is a Blade file of yours, in `resources/views/documents/invoice.blade.php`:

```blade
<!doctype html>
<html>
    <body>
        <h1>Invoice {{ $order->number }}</h1>
        <p>{{ $order->customer }}</p>
    </body>
</html>
```

`{{ }}` escapes each value. Never print what a user wrote with `{!! !!}`: the browser that prints the page would run it, inside your network.

Your application gives an invoice its number. The plugin counts only the versions of a file.

## Add the actions

Name the documents in the plugin, in the panel's provider:

```php
use Halogen\Documents\Documents;

return Panel::make('admin')
    ->plugins([Documents::make()->documents([Invoice::class])->navigationGroup('Shop')]);
```

Write a class for each action that you need:

```php
use Halogen\Documents\OpenDocument;

/** @extends OpenDocument<Order> */
final class OpenInvoice extends OpenDocument
{
    protected string $document = Invoice::class;
}
```

Then add them to the resource's table:

```php
->recordActions([OpenInvoice::class, EmailInvoice::class, RemakeInvoice::class])
->toolbarActions([OpenInvoices::class])
```

| Extend | What it does |
|---|---|
| `OpenDocument` | Opens the record's document over the page |
| `OpenDocuments` | Opens the documents of a selection in one file, at most 50 at once |
| `EmailDocument` | Emails the record's document, to an address that the user can change |
| `EmailDocuments` | Emails each selected record's document to its own address |
| `RemakeDocument` | Makes the next version of a kept document |

To let fewer users email a document and make it again, name another method of the policy in `changesAbility()`.

## Options

| Setter | What it does |
|---|---|
| `view('documents.invoice')` | Prints this view. Every document needs one |
| `dataUsing(fn (Order $order) => [...])` | Gives the view its data |
| `label()`, `pluralLabel()`, `emailLabel()`, `remakeLabel()` | Name the buttons |
| `icon(Icon::Receipt)` | Sets the icon of the open buttons |
| `fileNameUsing()` | Names the file |
| `pdfUsing()` | Sets the paper, the margins, the header, the footer and anything else of Spatie's builder |
| `localeUsing()` | Writes the document and its email in the record's language |
| `keysUsing('Month', ..)` | Lets the user choose which document, such as a month's |
| `kept()` | Keeps the file |
| `retention(365)` | Deletes kept files after this many days |
| `recipientUsing()` | Gives the address of the record |
| `mailUsing()` | Writes the email |
| `queued()` | Works on a selection on the queue, with no limit of 50 |

Number the pages in a footer:

```php
use Spatie\LaravelPdf\Enums\Format;
use Spatie\LaravelPdf\PdfBuilder;

->pdfUsing(fn (PdfBuilder $pdf) => $pdf->format(Format::A4)->margins(20, 15, 20, 15)->footerView('documents.footer'))
```

## Keep the files

Without `kept()`, each opening prints the record as it is at that moment.

With `kept()`, the first opening makes the file and the later ones open the same file. **Make again** makes the next version, and the older ones stay on the Documents page. Your own code can make one too, such as when an order is paid:

```php
use Halogen\Documents\KeptDocuments;

app(KeptDocuments::class)->keep(Invoice::class, $order);
```

`newest` reads the newest file, and `remake` makes another version.

The files are on the disk that `DOCUMENTS_DISK` names, `local` by default. Use a private disk. A kept file holds the personal data of its record, also after you delete the record. `retention()` has [`halogen:prune`](https://halogenhq.dev/php/docs/0.x/production/queues-and-files) delete it in time.

Show the files on the record's own page:

```php
use Halogen\Documents\KeptDocuments;
use Halogen\Entries\FileEntry;

FileEntry::loaded('documents', app(KeptDocuments::class)->files(...))
    ->disk('local')
    ->visibleFor('viewDocuments')
```

Whoever sees the entry can open the files.

## Send by email

An email carries the kept file, in words of yours:

```php
->kept()
->recipientUsing(fn (Order $order): string => $order->email)
->mailUsing(fn (Order $order, KeptDocument $invoice): InvoiceMail => new InvoiceMail($order, $invoice))
```

The file attaches itself in the `attachments` method of your mailable:

```php
final class InvoiceMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public Order $order, public KeptDocument $invoice) {}

    public function content(): Content
    {
        return new Content(markdown: 'mail.invoice');
    }

    public function attachments(): array
    {
        return [$this->invoice];
    }
}
```

The email goes through your queue. The Documents page shows who it was last sent to. The [activity log](https://halogenhq.dev/php/docs/0.x/resources/activity-log), if the panel has one, holds each address.

## Print elsewhere

| Variable | What it does |
|---|---|
| `LARAVEL_PDF_DRIVER` | Prints with one of Spatie's [drivers](https://spatie.be/docs/laravel-pdf), such as `gotenberg` |
| `GOTENBERG_URL` | The address of [Gotenberg](https://gotenberg.dev) 8, which brings its own Chromium |
| `LARAVEL_PDF_CHROME_BINARY` | The browser. Without it, the one that `chrome-php/chrome` finds |
| `LARAVEL_PDF_CHROME_NO_SANDBOX` | Set it to `true` in a container without user namespaces |

Chrome takes some 200 MB of memory for each document. For large selections, call `queued()` and give the queue one worker. The panel then needs [`databaseNotifications()`](https://halogenhq.dev/php/docs/0.x/panels/notifications), where the user gets the file.

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `authorizeUsing()`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `DocumentsPolicy::view_any` | Opening the Documents page | `viewDocuments` |
| `DocumentsPolicy::view` | Opening a file there | `viewDocuments` |
| `DocumentsPolicy::email` | Emailing a file from there | `manageDocuments` |
| `DocumentsPolicy::delete` | Deleting a file there | `manageDocuments` |

A record's actions ask for the method that the document names, such as `OrderPolicy::view`. Name one of the document's own, such as `openInvoice`, to let a role have the invoice alone.

In a panel with tenants, the page lists the files that were made in the open tenant.

## Test your documents

Spatie's fake records what would be printed, so a test needs no browser:

```php
use Spatie\LaravelPdf\Facades\Pdf;

Pdf::fake();

$this->panel()->resource(OrderResource::class)->callAction(OpenInvoice::class, $order);

Pdf::assertViewIs('documents.invoice');
Pdf::assertSee('Invoice 1001');
```

Use `InteractsWithDocuments` in your test case to check what the plugin kept, and the address that it went to:

```php
use Halogen\Documents\Testing\InteractsWithDocuments;

$invoice = $this->assertDocumentKept(Invoice::class, $order);
$this->assertDocumentSent(Invoice::class, $order, 'linh@example.com');
```

Both take a key as their last argument, for a document with [`keysUsing`](#options).

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization):

```json
{
    "Make again": "Generar de nuevo"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A file of several documents has no bookmarks and no tags for a screen reader. Each document alone keeps what Chrome writes.
- It joins only the files that it printed itself. It can't join those of Spatie's `weasyprint` driver, which are compressed in a way that it doesn't read.
- It makes no signed PDF, no PDF/A and no electronic invoice.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
