# Halogen Signature for Laravel Go

Take a signature on a record of your [Halogen](https://halogenhq.dev) panel: in a form, in an action, on a record's page, in a list and in a filter.

> [!IMPORTANT]
> A signature here records that somebody signed on a colleague's device, when, and which words they read. It doesn't prove who signed: the name is what was typed. Where the law or a contract asks for more, use a service made for it.

## Install

You need Halogen at the same version.

```shell
go get github.com/halogenhq/halogen-signature/go
```

Make a migration for the table of the signatures:

```go
schema.Create(ctx, "halogen_signatures", func(table *schema.Blueprint) {
	table.ID()
	table.Morphs("record")
	table.String("name")
	table.String("signer")
	table.String("method")
	table.Text("statement").Nullable()
	table.String("disk")
	table.String("path")
	table.String("collected_by").Nullable()
	table.Timestamp("signed_at")

	table.Unique("record_type", "record_id", "name")
})
```

`table.Morphs("record")` is for records with integer keys. For UUIDs, write `table.UUIDMorphs("record")`, and for ULIDs `table.ULIDMorphs("record")`. The table takes one kind of key. SQLite stores the wrong kind without an error and PostgreSQL refuses it, so check this line against the keys of your models.

Add the plugin to the panel, in `admin/panel.go`, with each model whose records are signed:

```go
import signature "github.com/halogenhq/halogen-signature/go"

halogen.NewPanel("admin", policies.ViewPanel).
	Resources(Deliveries()).
	Plugins(signature.NewPlugin[models.User]().Disk("local").Owner[models.Delivery]())
```

`Owner` deletes the signatures of a deleted record with it, and their pictures. A record in the trash keeps its signatures until it is gone for good. A query that deletes many records at once fires no events, so delete their signatures yourself.

## Sign a record

Name the signature once, then use it in the form, the table and the record page:

```go
type Delivery struct {
	ID      int64            `json:"id"`
	Title   string           `json:"title"`
	Receipt *signature.Value `json:"receipt" db:"-"`
}

func Receipt() *signature.Signature[models.Delivery] {
	return signature.New[models.Delivery]("receipt").
		Label("Received by").
		Statement("I received the parcels in good order.").
		ClearableFor(policies.ClearSignature)
}

form.New(form.NewTextInput(&d.Title).Required(), Receipt().Field(&d.Receipt))
table.New(table.NewTextColumn(&d.Title), Receipt().Column()).Filters(Receipt().Filter[models.User]())
entries.New(Receipt().Entry(&d.Receipt))
```

`Receipt` in the model holds what the form reads and sends. No column of the table does, so its tag is `db:"-"`, and its JSON name is the name of the signature.

| Method | What you get |
|---|---|
| `Field(&d.Receipt)` | A name and a box to sign in, in a form. It takes every setter of a field, such as `Required()` |
| `Input(&in.Receipt)` | The same, in an action's modal |
| `Entry(&d.Receipt)` | Who signed, when and on what, with the picture. It reads the value of the form's field, so keep the field in the form |
| `Column()` | The picture in a list |
| `Filter[models.User]()` | The signed records, or the others |

| Setter | What it does |
|---|---|
| `Label(label)` | Names the signature, such as "Received by" |
| `Statement(statement)` | What the signer agrees to, above the box. Each signature keeps the words that its signer read |
| `ClearableFor(ability)` | Lets those clear a saved signature whom the ability allows over the record. Nobody may, unless set |

The signer types a name, signs in the box and accepts. The save of the form stores the signature. Somebody who can't draw uses the name as the signature, with the keyboard alone, and the record says that it was typed.

If you give the field a `VisibleFor`, give the entry and the column the same one. A filter has no such setter, and it tells who uses it which records are signed. Leave it out of a table whose readers may not know that.

A signature's `Statement` and `Label` are texts of your application, so its language files translate them.

### Clear a signature

Nobody changes a saved signature. Whoever the ability allows clears it, and may sign again in the same save:

```go
var ClearSignature = ability.NewRecord("DeliveryPolicy", "clear_signature", func(_ context.Context, user *models.User, _ *models.Delivery) error {
	return auth.Allow(user.IsAdmin)
})
```

If you give abilities to roles with [Halogen Permissions](https://halogenhq.dev/plugins/permissions), this one is listed with your policy's others, under the name that `ability.NewRecord` gives it. The role and the policy both have to allow the user.

To keep a signed record as it is, add a column such as `delivered_at`, set it when somebody signs, and refuse the edit in your policy's `update`.

### Sign in an action

A driver may sign for a delivery without editing it. Give the input of the action the name of the signature:

```go
type HandOverInput struct {
	Receipt *signature.Value `json:"receipt"`
}

// HandOver hands a delivery over to whoever signs for it.
type HandOver struct{}

func (HandOver) Definition(d *action.Definition[models.Delivery, HandOverInput]) *action.Definition[models.Delivery, HandOverInput] {
	return d.Schema(func(in *HandOverInput) []form.Component {
		return []form.Component{Receipt().Input(&in.Receipt).Required()}
	})
}

func (HandOver) Authorize(_ context.Context, user *models.User, _ *models.Delivery) error {
	return auth.Allow(user.IsDriver)
}

func (HandOver) Handle(ctx context.Context, d *models.Delivery, _ *models.User, input HandOverInput) (*action.Result, error) {
	if _, err := Receipt().Sign(ctx, d, input.Receipt); err != nil {
		return nil, err
	}

	return action.Success("Handed over."), nil
}
```

The action's own check says who may sign. A record that is signed already gets a validation error.

## Use a signature in your code

| Method | What it does |
|---|---|
| `Find(ctx, record)` | The signature, or nil: `ID`, `Name`, `Signer`, `Method`, `Statement`, `CollectedBy`, `SignedAt` and `Picture(ctx)` |
| `IsSigned(ctx, record)` | Whether somebody signed |
| `Sign(ctx, record, value)` | Signs the record with what an action's input holds |
| `Clear(ctx, record)` | Deletes the signature and its picture, whoever asks. Check who may first |

`Picture` returns a PNG of dark ink on white. Put it in a PDF, or attach it to an email:

```go
signed, err := Receipt().Find(ctx, &delivery)
if err != nil || signed == nil {
	return err
}
picture, err := signed.Picture(ctx)
if err != nil {
	return err
}
message.Attachments = append(message.Attachments, mail.AttachData(picture, "signature.png"))
```

## Where the pictures are

The pictures are in the directory `signatures` of your application's default disk. `Disk` and `Directory` change that. If several panels add the plugin, give it the same disk in each.

The disk is private and signs URLs. The application doesn't start with a disk that anybody reads, or one that signs no URLs. If it's a bucket, such as one on S3, keep the bucket itself private: its policy decides who reads the files, and the plugin can't see it. The panel lets the browser load the pictures from the bucket's address. A local disk signs URLs once it has a `Mount`. A page links to a picture for 30 minutes.

## Personal data

`halogen_signatures` holds the name of the signer, the time, the words that they agreed to, and in `collected_by` the ID of the user who was signed in on the device, or of the one who [acted as them](https://halogenhq.dev/go/docs/0.x/users/impersonation). The disk holds the picture. Both stay until the record is deleted or somebody clears the signature. How fast and how hard somebody drew never leaves the browser.

If you keep an [activity log](https://halogenhq.dev/go/docs/0.x/resources/activity-log), it stores the signer's name when somebody signs or clears, and never the picture.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

```json
{
    "Sign here": "Firme aquí"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A record holds one signature of each name. For two people, name two signatures.
- The API, the MCP server and the assistant read who signed, when and on what. They never sign or clear.
- A copy of a record is unsigned. An import and an export leave signatures out.
- Nobody signs offline, or from a link in an email.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE). The box is drawn with [Signature Pad](https://github.com/szimek/signature_pad), whose MIT license is in [`dist/licenses.md`](dist/licenses.md).
