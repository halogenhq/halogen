# Key-Value

Let your team edit a list of names and their values.

## Introduction

A key-value field lets your team edit pairs of text in two columns. It suits data whose names differ from one record to the next, such as a product's specifications:

```go title="admin/products.go" preview="A Specifications field with rows for Battery, Bluetooth and Weight."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lists a product's specifications.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewKeyValue(&p.Specifications),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

The pairs are saved as a JSON object, such as `{"Weight": "250 g"}`. The field's type is `db.JSON[map[string]string]`, or a pointer to it.

A row without a key isn't saved. If two rows have the same key, the last one is saved. The form says so on the row.

If the field has another type, the panel doesn't start.

If each row needs more than two inputs, or a number or a date, use a [repeater](repeater.md). Like every field, a key-value field has methods for its [label, help and required mark](fields.md).

## Naming the columns

By default, the two columns are named "Key" and "Value". You may choose clearer words using `KeyLabel` and `ValueLabel`.

To show an example in empty inputs, use `KeyPlaceholder` and `ValuePlaceholder`:

```go title="admin/products.go" preview="Columns headed Specification and Detail, with an empty row suggesting Weight and 250 g."

// NamedSpecificationsForm names the columns and suggests a row.
func NamedSpecificationsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).
			KeyLabel("Specification").
			ValueLabel("Detail").
			KeyPlaceholder("Weight").
			ValuePlaceholder("250 g"),
	)
}

```

## Limiting what your team may change

### Keeping the same keys

Sometimes your application decides the keys and your team only fills in the values. Three methods help with this:

- `WithoutAdding` removes the button that adds a row.
- `WithoutDeleting` removes the buttons that delete one.
- `WithoutEditingKeys` locks the keys.

You may use them together, as here, or each one on its own:

```go title="admin/products.go" preview="Rows whose keys are locked, without buttons to add or delete a row."

// FixedSpecificationsForm changes the values alone.
func FixedSpecificationsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).
			WithoutAdding().
			WithoutDeleting().
			WithoutEditingKeys(),
	)
}

```

If your team can still add rows, they may type a key in the rows they add.

### Keeping the same values

To lock the values instead, use `WithoutEditingValues`:

```go title="admin/products.go" preview="Rows whose values are locked, with keys that can be edited."

// LockedValuesForm changes the keys alone.
func LockedValuesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).WithoutEditingValues(),
	)
}

```

:::warning
These four methods only change the form. The server still accepts other keys and values. To check the pairs, add a [validation rule](validation.md). To decide who may change the field at all, use `EditableFor` as on [any field](fields.md#deciding-who-may-see-or-change-a-field).
:::

## Keeping the rows in order

A JSON object doesn't keep the order of its keys. If the order matters, save the pairs as a list. Give the field the type `db.JSON[[][2]string]`.

Your team may then drag the rows by their handles, press the buttons that move a row up or down, or move it from the keyboard with Space and the arrow keys. On a narrow screen, the buttons of a row are in its menu:

```go title="admin/settings.go" preview="Support hours in order, with a handle and two arrow buttons on each row."

// SupportHoursForm keeps the days in the team's order.
func SupportHoursForm(s *models.Setting) *form.Form {
	return form.New(
		form.NewKeyValue(&s.SupportHours).
			KeyLabel("Days").
			ValueLabel("Hours"),
	)
}

```

You may leave out the buttons using `WithoutReorderingButtons`. Some people can't drag, so only do this if the order hardly matters. If you call it on a map, the panel doesn't start.

## Available methods

A key-value field also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Pairs | `NewKeyValue` | Edit pairs of text. |
| Headings | `KeyLabel`, `ValueLabel` | Name the two columns. |
| Examples | `KeyPlaceholder`, `ValuePlaceholder` | Fill empty inputs with an example. |
| Rows | `WithoutAdding`, `WithoutDeleting` | Remove the buttons that add or delete rows. |
| Inputs | `WithoutEditingKeys`, `WithoutEditingValues` | Lock the keys or the values in the form. |
| Order | `WithoutReorderingButtons` | Keep the rows in order, or move them by their handles alone. |
