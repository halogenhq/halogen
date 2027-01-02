# Text Input

Collect one line of text, check a password or let your team enter a price or quantity.

## Introduction

A text input lets your team enter one line of text or a number. Pass a pointer to the field to edit to `form.NewTextInput`:

```go title="admin/customers.go" preview="A Name input holding Ethan Carter."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers lets the team rename a customer.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name))
		})
}

```

For several lines of text, use a [textarea](textarea.md). For a verification code, use a [one-time code input](one-time-code-input.md).

Like every field, a text input has methods for its [label, help and required mark](fields.md). You may also [limit its length or check its format](validation.md).

## Asking for an email address, phone number or URL

The `Email` method shows a keyboard for email addresses on a phone, and the server checks the address. In this example, no other customer may have the same one:

```go title="admin/customers.go"

// EmailForm takes the customer's email address, unique among the customers.
func EmailForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Email).Email().Required().Unique())
}

```

For a phone number, use `Tel`:

```go title="admin/customers.go"

// PhoneForm takes the customer's phone number on a telephone keypad.
func PhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().MaxLength(32))
}

```

This shows a phone keypad and only checks which characters the number has. To choose the country, check the whole number and save it in one format, use a [phone input](phone-input.md) instead.

For a web address, use `URL`. It accepts addresses that start with `http://` or `https://`:

```go title="admin/suppliers.go"

// SupplierInput is a supplier's details, as an action's modal takes them.
type SupplierInput struct {
	Website *string `json:"website"`
}

// SupplierFields take the supplier's website.
func SupplierFields(in *SupplierInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.Website).URL().MaxLength(255)}
}

```

## Entering numbers

If the column holds a number, the input takes a number without any other method. An integer column takes whole numbers. A decimal column keeps every digit as it was typed.

If the number column can't be null, the input is required unless you give it a default.

If the column holds text, you may still ask for a number using `Numeric`:

```go title="admin/shipping.go"

// ShippingInput is a parcel's weight, kept as the text the user typed.
type ShippingInput struct {
	WeightKg string `json:"weight_kg"`
}

// ShippingFields take the weight as numeric text.
func ShippingFields(in *ShippingInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.WeightKg).Numeric()}
}

```

For whole numbers only, use `Integer`. In this example, a postal code is kept as text, so it doesn't lose its leading zeros:

```go title="admin/addresses.go"

// AddressInput is a postal address, whose code keeps its leading zeros.
type AddressInput struct {
	PostalCode string `json:"postal_code"`
}

// AddressFields take a postal code of five digits.
func AddressFields(in *AddressInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.PostalCode).Integer().MinLength(5).MaxLength(5)}
}

```

### Setting a minimum and maximum

You may set the lowest number using `MinValue`. Here the stock can't fall below zero:

```go title="admin/products.go"

// StockForm keeps the stock from falling below zero.
func StockForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"))
}

```

To set the highest number, use `MaxValue`. Both limits are included, so this price may be zero or exactly 10,000:

```go title="admin/products.go"

// PriceForm takes a price of up to $10,000.
func PriceForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Prefix("$").MinValue(0).MaxValue(10_000))
}

```

On a text column, `MinValue`, `MaxValue` and `Step` stop the panel from starting. To limit the length of a name, use `MinLength` and `MaxLength`.

### Changing the step

On an integer column, the up and down arrows change the value by one. You may choose another amount using `Step`. For example, stock may arrive in boxes of six:

```go title="admin/products.go"

// StockSteps changes the stock by six units at a time.
func StockSteps(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).Step(6))
}

```

The step only affects the browser. To refuse a number that isn't a multiple of six, use `MultipleOf`. The server checks the number, and the arrows move by the same amount unless you set another step:

```go title="admin/products.go"

// BoxesForm stocks the product by the box of six.
func BoxesForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).MinValue(0).MultipleOf(6))
}

```

### Comparing two numbers

You may compare a number with another field of the form using `GT`. Here the regular price must be higher than the sale price:

```go title="admin/sales.go"

// SaleInput is a product's regular price and its price on sale.
type SaleInput struct {
	RegularPrice numeric.Decimal `json:"regular_price"`
	SalePrice    numeric.Decimal `json:"sale_price"`
}

// RegularPriceFields take a regular price above the sale price.
func RegularPriceFields(in *SaleInput) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.SalePrice),
		form.NewTextInput(&in.RegularPrice).GT(&in.SalePrice),
	}
}

```

The error appears on the field that has the method. To show it on the sale price instead, use `LT` there:

```go title="admin/sales.go"

// SalePriceFields take a sale price below the regular price.
func SalePriceFields(in *SaleInput) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.RegularPrice),
		form.NewTextInput(&in.SalePrice).LT(&in.RegularPrice),
	}
}

```

If the two prices may be equal, use `GTE` for "at least" or `LTE` for "at most":

```go title="admin/sales.go"
form.NewTextInput(&in.RegularPrice).GTE(&in.SalePrice),
form.NewTextInput(&in.SalePrice).LTE(&in.RegularPrice),
```

## Entering money

For an amount of money, pass a three-letter currency code (ISO 4217) to the `Money` method:

```go title="admin/products.go" preview="A Price input showing $249.00."

// DollarsForm shows the price in US dollars, as the request's locale writes
// them.
func DollarsForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Required().Money("USD").MinValue(0))
}

```

Your team types the amount in their own [number format](../panels/languages.md#write-numbers-in-the-readers-locale). When they leave the input, it groups the digits and shows the currency's symbol. The server receives the number alone. If the amount can't be read, the field shows an error.

### Saving amounts in cents

Payment providers often count amounts in cents, or in the smallest unit of another currency. If your column does too, add `MinorUnits`. Here `1999` in the column is $19.99 in the input:

```go title="admin/refunds.go" preview="An Amount input showing $19.99."

type Refund struct {
	Amount int64 `json:"amount"`
}

func RefundFields(r *Refund) []form.Component {
	return []form.Component{
		form.NewTextInput(&r.Amount).Money("USD").MinorUnits().MinValue(50),
	}
}

```

Halogen takes the units from ISO 4217, so `1999` is ¥1,999 in yen and 1.999 in Kuwaiti dinars. If someone types more decimals than the currency has, the amount is rounded.

Everything else counts cents, as the column does: the limits, the step, the default, your rules and hooks, and the values that the API and MCP tools read and write. The minimum above is 50 cents, and the message for a smaller amount says 0.50 USD. The arrow keys change the amount by one dollar unless you set `Step`.

### Using fixed separators

If everyone should write amounts in the same way, use a money mask with the `Mask` method. You choose the thousands separator, the decimal separator and the number of decimals. Here amounts have commas between the thousands and no decimals:

```go title="admin/quotes.go" preview="An Amount input showing 1,250,000 with VND after it."

type Quote struct {
	Amount int64 `json:"amount"`
}

func QuoteFields(q *Quote) []form.Component {
	return []form.Component{
		form.NewTextInput(&q.Amount).
			Required().
			Suffix("VND").
			Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 0}}),
	}
}

```

The number of decimals only changes how the amount looks. In this example, the server refuses a fraction because the column holds an integer.

Use an integer or floating-point column for a fixed money mask. A decimal column keeps its value as text.

## Entering text in a fixed pattern

You may guide your team as they type a code using the `Mask` method. Set the `Pattern` field of `schema.Mask`. In a pattern, `9` stands for a digit, `a` for an English letter and `*` for either:

```go title="admin/products.go" preview="A SKU input showing AUD-1001 with a hyphen after the three letters."
form.NewTextInput(&p.SKU).Label("SKU").Mask(schema.Mask{Pattern: new("aaa-9999")}),
```

The input adds the other characters by itself, so typing `AUD1001` gives `AUD-1001`. The server checks the whole pattern, including the hyphen.

## Asking for a password

The `Password` method hides the characters as someone types. On the edit page, the field starts empty, and leaving it blank keeps the saved password:

```go title="admin/team.go"

// TeamMember holds the password for a staff account.
type TeamMember struct {
	Password string `json:"password"`
}

// TeamMemberFields take the member's password, which they may show as
// they type it.
func TeamMemberFields(in *TeamMember) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.Password).
			Password().
			Revealable().
			RequiredOn(schema.OperationCreate).
			MinLength(12),
	}
}

```

This method doesn't hash the password. Hash it before it's stored, for example in a [hook](../resources/lifecycle-hooks.md).

You may add a button that shows the password using `Revealable`. Call it after `Password`:

```go title="admin/team.go" preview="An empty Password input with a button to show the password."

// RevealableFields take the member's password, with a button that shows
// it as they type it.
func RevealableFields(in *TeamMember) []form.Component {
	return []form.Component{form.NewTextInput(&in.Password).Password().Revealable()}
}

```

### Checking the current password

Before a sensitive change, such as a new email address, you may ask for the signed-in user's own password. Call `CurrentPassword` after `Password`. Add `Required` too, or the user may leave the field blank:

```go title="admin/account.go"

// Account is what a user confirms before a change to their account.
type Account struct {
	CurrentPassword string `json:"current_password"`
}

// AccountFields check the password that the user types against their own.
func AccountFields(in *Account) []form.Component {
	return []form.Component{form.NewTextInput(&in.CurrentPassword).Password().CurrentPassword().Required()}
}

```

Someone without a password doesn't see the field, and [confirms it's them](../users/profile.md#what-counts-as-a-confirmation) before the form is saved.

## Keeping a secret

For a setting such as the key of a payment gateway, use a `form.Secret` field. The form never sends the saved key to the browser, and leaving the field blank keeps it:

```go title="admin/settings.go" preview="An empty Payment gateway key input with a reminder that leaving it blank keeps the current key."

// GatewaySettings is the payment gateway's settings, whose key no page
// shows back.
type GatewaySettings struct {
	PaymentGatewayKey *form.Secret `json:"payment_gateway_key"`
}

// GatewayFields take the gateway's key, which its type masks.
func GatewayFields(in *GatewaySettings) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.PaymentGatewayKey).
			Label("Payment gateway key").
			HelperText("Leave it blank to keep the current key."),
	}
}

```

The activity log hides the value too. In your code, wrap a value using `form.NewSecret` and check for text using `IsZero`. Call `Expose` only where you need the original text, such as when you configure the gateway:

```go title="admin/settings.go"

func configureGateway(value string, configure func(string)) {
	key := form.NewSecret(value)
	if !key.IsZero() {
		configure(key.Expose())
	}
}

```

A secret is stored as plain text. If you write your own settings store, encrypt the value when you store it.

## Adding text or an icon beside the input

You may show text before the value using `Prefix`. The text isn't saved. Here your team sees `#10263`, and the order number is `10263`:

```go title="admin/orders.go" preview="A Number input holding 10263 with a # before it."

// NumberForm shows a # before the order's number.
func NumberForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Number).Prefix("#"))
}

```

To show text after the value, such as a unit, use `Suffix`:

```go title="admin/products.go" preview="A Stock input holding 25 followed by units."

// UnitsForm shows the unit after the stock.
func UnitsForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).Suffix("units"))
}

```

To show an icon before the value, use `PrefixIcon`:

```go title="admin/customers.go" preview="An envelope before ethan.carter@example.com in the Email input."

// EmailIconForm shows an envelope before the customer's email address.
func EmailIconForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Email).Email().PrefixIcon(schema.IconMail))
}

```

To show it after the value, use `SuffixIcon`:

```go title="admin/customers.go" preview="A Country input with a globe after United States."

// CountryIconForm shows a globe after the customer's country.
func CountryIconForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).SuffixIcon(schema.IconGlobe))
}

```

## Copying the value

You may add a button that copies the value using `Copyable`. The button only appears when the input has a value:

```go title="admin/customers.go" preview="A Phone input holding +1 415 555 0142 with a copy button."

// CopyablePhoneForm adds a button that copies the customer's phone number.
func CopyablePhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().Copyable())
}

```

For a button that changes the value, see [form actions](form-actions.md).

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in the subject of an email. Pass the names and labels to `MergeTags`:

```go title="admin/send_newsletter.go" preview="A Subject input with an open Insert a merge tag menu that offers First name and Country."

// CustomerTags are what the shop fills in for each customer a newsletter goes
// to.
var CustomerTags = []form.SelectOption{
	form.Option("first_name", "First name"),
	form.Option("country", "Country"),
}

// Newsletter is an email to the shop's customers, written in the panel.
type Newsletter struct {
	Subject string `json:"subject"`
}

// NewsletterFields ask for the newsletter's subject.
func NewsletterFields(n *Newsletter) []form.Component {
	return []form.Component{form.NewTextInput(&n.Subject).Required().MergeTags(CustomerTags...)}
}

```

The button in the input writes a tag where the cursor is, such as `{{ first_name }}`. Your team may also type it. If they write a tag that you didn't list, the form shows an error.

The text keeps its tags when it is saved. Fill them in when you use it, with `richcontent.FillMergeTags`. Your function receives the name of each tag and returns its text, or `false` if it has none:

```go title="emails/newsletter.go"
import (
	"strings"

	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// Subject returns the newsletter's subject for customer.
func Subject(text string, customer *models.Customer) string {
	firstName, _, _ := strings.Cut(customer.Name, " ")

	return richcontent.FillMergeTags(text, func(name string) (string, bool) {
		switch name {
		case "first_name":
			return firstName, true
		case "country":
			return customer.Country, true
		}
		return "", false
	})
}

```

The result is plain text. Escape it before you put it in HTML. For a message with formatting, use a [rich editor](rich-editor.md#inserting-merge-tags), which has merge tags too.

## Suggesting values

You may offer some common values using `Datalist`. The browser suggests the ones that match as someone types:

```go title="admin/customers.go" preview="An empty Country input with United States, Canada and Mexico available as browser suggestions."

// SuggestedCountryForm suggests the countries the shop ships to most, and
// takes any other.
func SuggestedCountryForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).Datalist("United States", "Canada", "Mexico"))
}

```

Your team may still type another country. To accept only the values you offer, use a [select](select.md).

### Capitalization and autofill

You may ask the keyboard of a phone to capitalize the first letter of each word using `Autocapitalize`:

```go title="admin/customers.go"

// CapitalizedNameForm asks a touch keyboard to capitalize each word of the
// customer's name.
func CapitalizedNameForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Autocapitalize(schema.AutocapitalizeWords))
}

```

The `Autocomplete` method tells the browser which saved value to offer. This input asks for the name of a country:

```go title="admin/customers.go"

// AutofilledCountryForm lets the browser fill the customer's country.
func AutofilledCountryForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).Autocomplete(schema.AutocompleteCountryName))
}

```

Browsers may ignore both settings, and neither changes what the server accepts.

## Cleaning text before validation

By default, Halogen trims the spaces from both ends of the text, except in a password. If you turned this off [for the whole panel](fields.md#setting-panel-defaults), you may trim one input using `Trim`:

```go title="admin/customers.go"

// TrimmedNameForm removes the spaces around the customer's name.
func TrimmedNameForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Trim())
}

```

If the spaces matter, as they may on an engraving, keep them using `WithoutTrim`:

```go title="admin/gifts.go"

// GiftInput is the engraving a gift order carries.
type GiftInput struct {
	Engraving string `json:"engraving"`
}

// GiftFields keep the engraving's spaces as the customer typed them.
func GiftFields(in *GiftInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.Engraving).WithoutTrim()}
}

```

You may remove characters anywhere in the text using `StripCharacters`. Halogen removes them before it trims and validates the value:

```go title="admin/customers.go"

// StrippedPhoneForm keeps the digits of a phone number typed with
// punctuation.
func StrippedPhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().StripCharacters("(", ")", "-", " "))
}

```

## Filling one field from another

You may fill in one field as your team types in another, using `DeriveFrom`. Here a product's slug follows its name:

```go title="admin/products.go" preview="A Name of Aria Wireless Headphones and the matching Slug aria-wireless-headphones."

// SlugForm fills the product's slug from its name until the user edits it.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name),
		form.NewTextInput(&p.Slug).DeriveFrom(&p.Name, schema.DeriveTransformSlug).Required().Unique(),
	)
}

```

The slug stops following the name as soon as someone edits it. On the edit page, a saved slug that differs from the name's stays as it is. So does one that the edit page [disables](fields.md#preventing-changes). The server validates the slug like any other value.

To combine several fields, use `DeriveFromTemplate`. Each `{}` takes the value of the next field, in order:

```go title="admin/listings.go" preview="Brand Aria and Name Wireless Headphones combined into the Title Aria Wireless Headphones."

// ListingInput is a marketplace listing.
type ListingInput struct {
	Name  string `json:"name"`
	Brand string `json:"brand"`
	Title string `json:"title"`
}

// ListingFields fill the listing's title from its brand and its name.
func ListingFields(in *ListingInput) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.Brand),
		form.NewTextInput(&in.Name),
		form.NewTextInput(&in.Title).DeriveFromTemplate("{} {}", &in.Brand, &in.Name),
	}
}

```

Use one `{}` for each field. A field without a value adds nothing. To write a brace in the result, use `{{` or `}}`.

## Setting a default value

You may fill in the create page using `Default`:

```go title="admin/customers.go" preview="A Country input filled with United States on the create page."

// CountryDefaultForm starts a new customer in the United States.
func CountryDefaultForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).Default("United States"))
}

```

If the value depends on who opens the form, pass a function to `DefaultFunc`:

```go title="admin/orders.go"

// NotesForm starts a new order's notes with who took it.
func NotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name, nil
		}),
	)
}

```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

A text input also has the [methods fields share](fields.md), [validation rules](validation.md) and [form actions](form-actions.md).

| Option | Method | Does |
|---|---|---|
| Input | `NewTextInput` | Edit a value on one line. |
| Contact details | `Email`, `Tel`, `URL` | Check the format and suggest a keyboard. |
| Numbers | `Numeric`, `Integer` | Require a number or a whole number. |
| Bounds | `MinValue`, `MaxValue` | Set inclusive limits. |
| Increments | `Step`, `MultipleOf` | Choose the arrow step or check multiples on the server. |
| Comparisons | `GT`, `GTE`, `LT`, `LTE` | Compare two numbers. |
| Currency | `Money` | Read and format a local amount. |
| Minor units | `MinorUnits` | Edit an amount stored in cents. |
| Masks | `Mask` | Use fixed separators or a text pattern. |
| Passwords | `Password`, `Revealable`, `CurrentPassword` | Mask, reveal or verify a password. |
| Secrets | `NewSecret`, `IsZero`, `Expose` | Wrap, check or read a secret. |
| Text | `Prefix`, `Suffix` | Show text outside the value. |
| Icons | `PrefixIcon`, `SuffixIcon` | Show an icon inside either end. |
| Clipboard | `Copyable` | Add a copy button. |
| Merge tags | `MergeTags`, `richcontent.FillMergeTags` | Insert values to fill in later. |
| Suggestions | `Datalist` | Offer values without limiting the choices. |
| Keyboard | `Autocapitalize`, `Autocomplete` | Suggest capitalization or autofill. |
| Cleaning | `Trim`, `WithoutTrim`, `StripCharacters` | Remove characters or keep surrounding spaces. |
| Derived values | `DeriveFrom`, `DeriveFromTemplate` | Fill from one or more fields. |
| Initial value | `Default`, `DefaultFunc` | Prefill the create page. |
