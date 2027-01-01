# Halogen Documents for Laravel Go

Give the records of your [Halogen](https://halogenhq.dev) panel a PDF, such as an order's invoice. You write the view, and Spatie's [laravel-pdf](https://github.com/spatie/laravel-pdf-go) prints it.

## Install

You need Halogen at the same version, and Chromium on the server. On Debian or Ubuntu, also in a Dockerfile:

```shell
apt-get install -y chromium fonts-noto-core fonts-noto-cjk
```

The fonts are for languages that the image has no letters of. Ubuntu's own `chromium` is a snap, which a container can't run: install [Chrome](https://www.google.com/chrome/) there, and name it in `LARAVEL_PDF_CHROME_BINARY`.

Get the plugin:

```shell
go get github.com/halogenhq/halogen-documents/go
```

Say who may see the Documents page, and who may email and delete files there:

```go
func (u User) CanViewDocuments() bool { return u.IsStaff() }

func (u User) CanManageDocuments() bool { return u.IsAdmin() }
```

The page lists the kept files of every record, so allow only your own staff.

Run `migrate`, which creates `halogen_documents` and `halogen_document_sends`.

## Write a document

A document is a type with a view, its data and who may open it:

```go
import documents "github.com/halogenhq/halogen-documents/go"

type Invoice struct{}

func (Invoice) ID() string { return "invoice" }

func (Invoice) Definition(d *documents.Definition[models.Order]) *documents.Definition[models.Order] {
	return d.Label("Invoice").
		PluralLabel("Invoices").
		View("documents.invoice").
		FileNameFunc(func(_ context.Context, order *models.Order, _ string) string { return "Invoice " + order.Number }).
		Kept()
}

func (Invoice) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ViewOrder(order)(ctx, user)
}

func (Invoice) Data(_ context.Context, order *models.Order, _ string) (any, error) {
	return map[string]any{"Number": order.Number, "Customer": order.Customer}, nil
}
```

The view is a template of yours, in `resources/views/documents/invoice.html`:

```html
<!doctype html>
<html>
    <body>
        <h1>Invoice {{ .Number }}</h1>
        <p>{{ .Customer }}</p>
    </body>
</html>
```

The template escapes each value. Never pass a `template.HTML` that a user wrote: the browser that prints the page would run it, inside your network.

Your application gives an invoice its number. The plugin counts only the versions of a file.

## Add the actions

Name the documents in the plugin, in `admin/panel.go`:

```go
halogen.NewPanel("admin", policies.ViewPanel).
	Plugins(documents.New[models.User]().Document(Invoice{}).NavigationGroup("Shop"))
```

Then add their actions to the resource:

```go
RecordActions(
	documents.NewOpenAction(Invoice{}),
	documents.NewEmailAction(Invoice{}),
	documents.NewRemakeAction(Invoice{}),
).
ToolbarActions(documents.NewOpenBulkAction(Invoice{}))
```

| Action | What it does |
|---|---|
| `NewOpenAction` | Opens the record's document over the page |
| `NewOpenBulkAction` | Opens the documents of a selection in one file, at most 50 at once |
| `NewEmailAction` | Emails the record's document, to an address that the user can change |
| `NewEmailBulkAction` | Emails each selected record's document to its own address |
| `NewRemakeAction` | Makes the next version of a kept document |

To let fewer users email a document and make it again, give it an `AuthorizeChanges` method with the signature of `Authorize`.

## Options

| `Definition` | What it does |
|---|---|
| `View("documents.invoice")` | Prints this view. Every document needs one |
| `Label`, `PluralLabel`, `EmailLabel`, `RemakeLabel` | Name the buttons |
| `Icon(schema.IconReceipt)` | Sets the icon of the open buttons |
| `FileNameFunc` | Names the file |
| `PDFFunc` | Sets the paper, the margins, the header, the footer and anything else of Spatie's builder |
| `LocaleFunc` | Writes the document and its email in the record's language |
| `KeysFunc("Month", ..)` | Lets the user choose which document, such as a month's |
| `Kept()` | Keeps the file |
| `Retention(365 * 24 * time.Hour)` | Deletes kept files after this time |
| `RecipientFunc` | Gives the address of the record |
| `MailFunc` | Writes the email |
| `Queued()` | Works on a selection on the queue, with no limit of 50 |

Number the pages in a footer:

```go
import pdf "github.com/spatie/laravel-pdf-go"

PDFFunc(func(file *pdf.Builder, _ *models.Order) {
	file.Format(pdf.A4).Margins(20, 15, 20, 15, pdf.Millimeter).FooterView("documents.footer", nil)
})
```

## Keep the files

Without `Kept()`, each opening prints the record as it is at that moment.

With `Kept()`, the first opening makes the file and the later ones open the same file. **Make again** makes the next version, and the older ones stay on the Documents page. Your own code can make one too, such as when an order is paid:

```go
kept, err := documents.Keep(ctx, Invoice{}, order, "")
```

`Kept` reads the newest file, and `Remake` makes another version.

The files are on the disk that `DOCUMENTS_DISK` names, `local` by default. Use a private disk. A kept file holds the personal data of its record, also after you delete the record. `Retention` has [`halogen:prune`](https://halogenhq.dev/go/docs/0.x/production/queues-and-files) delete it in time.

Show the files on the record's own page:

```go
entries.NewLoadedFileEntry("documents", func(o *models.Order) int64 { return o.ID }, documents.KeptFiles[models.Order]).
	Disk("local").
	VisibleFor(policies.ViewDocuments)
```

Whoever sees the entry can open the files.

## Send by email

An email carries the kept file, in words of yours:

```go
Kept().
RecipientFunc(func(order *models.Order) string { return order.Email }).
MailFunc(func(_ context.Context, order *models.Order, invoice mail.Attachment) mail.Mailable {
	return mail.Message{
		Subject:     "Invoice " + order.Number,
		Text:        "Your invoice is attached.",
		Attachments: []mail.Attachment{invoice},
	}
})
```

The email goes through your queue. The Documents page shows who it was last sent to. The [activity log](https://halogenhq.dev/go/docs/0.x/resources/activity-log), if the panel has one, holds each address.

## Print elsewhere

| Variable | What it does |
|---|---|
| `LARAVEL_PDF_DRIVER` | Prints with another driver of Spatie's, such as `gotenberg` |
| `GOTENBERG_URL` | The address of [Gotenberg](https://gotenberg.dev) 8, which brings its own Chromium |
| `LARAVEL_PDF_CHROME_BINARY` | The browser. Without it, the first Chrome or Chromium on the `PATH` |
| `LARAVEL_PDF_CHROME_NO_SANDBOX` | Set it to `true` in a container without user namespaces |

`documents.New` also takes functions that change Spatie's `pdf.Config`, such as its `Defaults` for every document.

Chrome takes some 200 MB of memory for each document. For large selections, call `Queued()` and give the queue one worker. The panel then needs [`DatabaseNotifications`](https://halogenhq.dev/go/docs/0.x/panels/notifications), where the user gets the file.

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel.AuthorizeFunc`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `DocumentsPolicy::view_any` | Opening the Documents page | `CanViewDocuments` |
| `DocumentsPolicy::delete` | Deleting a file there | `CanManageDocuments` |
| `OpenKeptDocument::authorize` | Opening a file there | `CanViewDocuments` |
| `EmailKeptDocument::authorize` | Emailing a file from there | `CanManageDocuments` |
| `OpenInvoice::authorize`, `OpenSelectedInvoice::authorize` | Opening a record's invoice | `Authorize` |
| `EmailInvoice::authorize`, `EmailSelectedInvoice::authorize`, `RemakeInvoice::authorize` | Emailing it and making it again | `AuthorizeChanges` |

`DocumentsPolicy::view`, `DocumentsPolicy::create` and `DocumentsPolicy::update` are in the list too, but nothing uses them.

In a panel with tenants, the page lists the files that were made in the open tenant.

## Test your documents

Spatie's fake records what would be printed, so a test needs no browser:

```go
fake := &pdf.FakeDriver{}
documents.New[models.User](func(config *pdf.Config) {
	config.Drivers = map[string]pdf.Driver{"fake": fake}
	config.Driver = "fake"
}).Document(Invoice{})

html := fake.Requests()[0].HTML
```

Check what the plugin kept, and the address that it went to:

```go
import "github.com/halogenhq/halogen-documents/go/documentstest"

invoice := documentstest.AssertDocumentKept(t, client.Context(), Invoice{}, &order, "")
documentstest.AssertDocumentSent(t, client.Context(), Invoice{}, &order, "", "linh@example.com")
```

The empty text is the key, for a document without [`KeysFunc`](#options).

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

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

[MIT](../LICENSE)
