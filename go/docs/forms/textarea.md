# Textarea

Let your team write several lines of text and choose how much room the field takes.

## Introduction

A textarea lets your team write several lines of plain text, such as the delivery instructions of an order:

```go title="admin/orders.go" preview="A Notes textarea with separate lines for leaving the parcel at the front desk and asking for the concierge."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders takes the notes on an order.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextarea(&o.Notes),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

The line breaks are saved with the text. If your team needs headings, links or lists, use a [rich editor](rich-editor.md).

Like every field, a textarea has methods for its [label, help and required mark](fields.md).

## Changing the height

By default, a textarea is four lines tall. You may choose another height using the `Rows` method:

```go title="admin/orders.go" preview="A five-line Notes textarea with instructions for the concierge."

// FiveLines builds the order form.
func FiveLines(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(5),
	)
}

```

### Growing with the text

If the length of the text varies, use `Autosize`. The textarea starts at the height you give to `Rows` and grows as someone types:

```go title="admin/orders.go" preview="A Notes textarea that starts at two lines and grows to show four delivery instructions."

// GrowingNotes builds the order form.
func GrowingNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(2).Autosize(),
	)
}

```

## Changing the width

By default, a textarea fills its column. You may set its width as a number of characters using `Cols`:

```go title="admin/orders.go" preview="A Notes textarea about 40 characters wide, with space beside it."

// NarrowNotes builds the order form.
func NarrowNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Cols(40),
	)
}

```

This doesn't limit the length of the text. For that, [set a maximum length](validation.md#limiting-the-length). You may also [show a character count](fields.md#counting-characters) below the textarea.

## Turning off Grammarly

You may ask the Grammarly browser extension to leave the text alone using `WithoutGrammarly`:

```go title="admin/orders.go"

// PackingNotes builds the order form.
func PackingNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(12).WithoutGrammarly(),
	)
}

```

## Cleaning the text

By default, Halogen trims the spaces and line breaks from both ends of the text. You may keep them using `WithoutTrim`:

```go title="admin/orders.go"

// GiftMessage builds the order form.
func GiftMessage(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).WithoutTrim(),
	)
}

```

If you turned trimming off [for the whole panel](fields.md#setting-panel-defaults), you may trim this field alone using `Trim`:

```go title="admin/orders.go"

// TrimmedNotes builds the order form.
func TrimmedNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Trim(),
	)
}

```

To remove a character wherever it appears, use `StripCharacters`. This example removes the invisible zero-width spaces that pasted text may hold:

```go title="admin/orders.go"

// CleanNotes builds the order form.
func CleanNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).StripCharacters("\u200b"),
	)
}

```

## Filling the textarea from another field

You may fill in a textarea as your team writes in another field, using `DeriveFrom`. Here a search snippet copies the product's summary, without the spaces around it:

```go title="admin/listings.go" preview="A Summary indented by four spaces and a Search snippet with the same text and no indent."

type ListingInput struct {
	Summary       string `json:"summary"`
	SearchSnippet string `json:"search_snippet"`
}

func Snippet(in *ListingInput) []form.Component {
	return []form.Component{
		form.NewTextarea(&in.Summary),
		form.NewTextarea(&in.SearchSnippet).DeriveFrom(&in.Summary, schema.DeriveTransformTrim),
	}
}

```

The snippet stops following the summary as soon as someone edits it. To combine several fields, use `DeriveFromTemplate` as you would on a [text input](text-input.md#filling-one-field-from-another).

## Setting a default

You may start the create page with some text using `Default`:

```go title="admin/orders.go" preview="A Notes textarea filled with Leave at the front desk."

// Reception builds the order form.
func Reception(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Default("Leave at the front desk."),
	)
}

```

If the text depends on who opens the form, pass a function to `DefaultFunc`. Here the notes name the person who takes the order:

```go title="admin/orders.go"

// PhoneOrder builds the order form.
func PhoneOrder(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name + " by phone.", nil
		}),
	)
}

```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Choosing a column type

A textarea needs a column that holds text. For a number, use a [text input](text-input.md).

If you pass a field of another type, such as the shop's stock, the code doesn't compile.

## Available methods

A textarea also has the [methods fields share](fields.md) and the [validation rules for text](validation.md).

| Option | Method | Does |
|---|---|---|
| Field | `NewTextarea` | Edit several lines of text. |
| Height | `Rows`, `Autosize` | Set the initial height or grow with the text. |
| Width | `Cols` | Choose a width in characters. |
| Writing assistance | `WithoutGrammarly` | Ask Grammarly to skip the field. |
| Cleaning | `Trim`, `WithoutTrim`, `StripCharacters` | Keep whitespace or remove unwanted characters. |
| Derived text | `DeriveFrom`, `DeriveFromTemplate` | Fill from one or more fields. |
| Initial text | `Default`, `DefaultFunc` | Prefill the create page. |
