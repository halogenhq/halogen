# Halogen Email Texts for Laravel Go

Let your team word the emails that your application sends, in each language, from your [Halogen](https://halogenhq.dev) panel.

## Install

You need Halogen at the same version.

```shell
go get github.com/halogenhq/halogen-email-texts/go
```

Run `laravel migrate`, which creates the `halogen_email_texts` table.

Say who reads the texts and who changes them:

```go
func (u User) CanViewEmailTexts() bool   { return u.IsStaff() }
func (u User) CanManageEmailTexts() bool { return u.IsAdmin() }

// Optional: the address that a test is offered.
func (u User) TestEmailAddress() string { return u.Email }
```

## Declare an email

Name the email once, beside its mailable, in `app/mails/order_shipped.go`. A tag is a value that only your code knows, and a text holds it by its name, as `{{ customer_name }}`:

```go
import (
	"context"

	"go.laravel.com/lang"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/form"

	emailtexts "github.com/halogenhq/halogen-email-texts/go"
)

type OrderShipped struct{ Order models.Order }

var OrderShippedText = emailtexts.NewEmail[OrderShipped]("order-shipped").
	Label("Order shipped").
	Description("It goes out as the parcel leaves.").
	Tags(
		form.Option("customer_name", "Customer name"),
		form.Option("order_number", "Order number"),
		form.Option("track_button", "Track button"),
	).
	HTMLTags("track_button").
	RequiredTags("track_button").
	DefaultFunc(shippedText).
	ValueFunc(shippedValue).
	SampleFunc(sampleShipped)

func shippedText(ctx context.Context) emailtexts.DefaultText {
	return emailtexts.DefaultText{
		Subject: lang.Get(ctx, "Your order {{ order_number }} is on its way"),
		Body:    lang.Get(ctx, "<p>Hi {{ customer_name }},</p><p>{{ track_button }}</p>"),
	}
}

func shippedValue(ctx context.Context, m OrderShipped, tag string) (emailtexts.Value, error) {
	switch tag {
	case "customer_name":
		return emailtexts.Text(m.Order.CustomerName), nil
	case "order_number":
		return emailtexts.Text(m.Order.Number), nil
	}

	return emailtexts.Button(ctx, lang.Get(ctx, "Track your order"), m.Order.TrackingURL)
}

func sampleShipped(context.Context) (OrderShipped, error) {
	return OrderShipped{Order: models.SampleOrder()}, nil
}

func (m OrderShipped) Build(ctx context.Context) mail.Message {
	return OrderShippedText.Message(ctx, m)
}
```

| Setter | What it says |
|---|---|
| `NewEmail[M](name)` | The email's name in the table and in the address of its page |
| `Label(label)`, `Description(text)` | What the team calls the email, and when it goes out |
| `Tags(options...)` | The tags that a text may use, with their labels |
| `RequiredTags(names...)` | The tags that a text must keep |
| `HTMLTags(names...)` | The tags whose value is HTML, such as a button. Only the body takes them |
| `View(name)` | The view around the body, which shows it with `{{.Body}}`. Laravel's mail layout, unless you name one of yours. An error of `ValueFunc` fails the email only in a view that shows `{{.Body}}` |
| `DefaultFunc(text)` | The text that goes out until the team writes one |
| `ValueFunc(value)` | What a tag says in this email. The body escapes `emailtexts.Text`, and takes `emailtexts.HTML` as it is |
| `SampleFunc(sample)` | An email with made-up values, for the preview and the test. Use no customer's data |

The default text is in the language of `ctx`, so `lang.Get` translates it. Its body is HTML. `ValueFunc` and `SampleFunc` get the same language.

`Message` returns Laravel's `mail.Message`. Add attachments, tags or a reply address to it.

Add the plugin to the panel, in `admin/panel.go`:

```go
import emailtexts "github.com/halogenhq/halogen-email-texts/go"

halogen.NewPanel("admin", policies.ViewPanel).
	Plugins(emailtexts.New[models.User]().
		Emails(mails.OrderShippedText).
		Locale("en", "English").
		Locale("vi", "Tiếng Việt"))
```

## Send it

Send the mailable as you send any other, in the reader's language:

```go
err := mail.To(mail.Addr(order.Email)).Locale(order.Locale).Queue(ctx, mails.OrderShipped{Order: order})
```

`Message` reads the texts from the cache, at most once in a request. Laravel builds a queued email when you queue it, so a text that changes later doesn't change that email.

## Which text goes out

The first of these that there is:

1. The team's text in the reader's language, or in that language without its region: `pt` for `pt-BR`.
2. Your code's default, if it has the reader's language.
3. The team's text in the application's fallback language.
4. Your code's default in the fallback language.

A text that names a tag that you removed, or that lacks one that you require, isn't sent. The next one is, the error is in the log, and the email's page says what is wrong.

## The pages

Each email has a page in **Email texts**, with a row for each language:

| Text | What goes out |
|---|---|
| Default | The next text in the order above, which the row shows |
| Changed | The team's text |
| Needs attention | The next text too, because the team's has a tag that is gone or lacks one that the email needs |

Open a language to change its subject and body. Type `{{` or use the menu to add a tag. The preview under the form follows what you type, and **Default text** shows what goes out without a text of this language.

| Action | What it does |
|---|---|
| Send a test | Sends the text that goes out, with the sample's values and `[Test]` before the subject, at most ten times a minute. Unsaved changes aren't in it. If it fails, the application's log says why |
| Reset to default | Removes the team's text in this language |

If two people save at the same time, the second save doesn't overwrite the first.

A mailable whose `Build` adds a recipient of its own sends the test there too.

## Options

| Setter | What it does |
|---|---|
| `Emails(emails...)` | Adds emails, each by the variable that declares it |
| `Locale(tag, name)` | Adds a language. Without any, the texts are in the panel's `ContentLocale`s, or in the languages that it speaks |
| `TenantTexts()` | Gives each tenant texts of its own |
| `NavigationGroup("Website")` | Puts the pages in this sidebar group, in place of their own cluster |
| `Cluster(cluster)` | Puts them in your cluster |

## Tenants

With `TenantTexts()`, each tenant words its own emails. A tenant without a text sends the application's, then your code's. Name the tenant as you build the message:

```go
func (m OrderShipped) Build(ctx context.Context) mail.Message {
	return OrderShippedText.TenantMessage(ctx, m.Order.ShopID, m)
}
```

In a panel with tenants and without `TenantTexts()`, the texts are the whole application's. Let only your own staff change them.

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel.AuthorizeFunc`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `EmailTextsPolicy::view_any`, `EmailTextsPolicy::view` | Reading the texts | `CanViewEmailTexts` |
| `EmailTextsPolicy::update`, `ResetText::authorize` | Changing a text and resetting it | `CanManageEmailTexts` |
| `SendTest::authorize` | Sending a test to any address | `CanSendTestEmails`, or `CanManageEmailTexts` if the user has no such method |

If your panel has an [activity log](https://halogenhq.dev/go/docs/0.x/resources/activity-log), it records who changed which text.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

```json
{
    "Email texts": "Textos de correo"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A body holds text, links, headings, lists and quotes, and no images. Put your logo in the mail layout.
- The preview loads only the images that the panel's content security policy allows.
- Your code decides which emails there are and when they go out.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
