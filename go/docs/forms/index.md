# Forms

Build a resource form and follow a field from the moment the form opens until the record is saved.

## Defining a form

Your resource has one form, which creates records and edits them. In this example, the shop asks for a customer's name, email address, phone number and country.

Define the fields in a function and pass its name to your resource's `Form` method. The function receives a probe, an empty model whose fields you point to. Pass each field a pointer to the model field it writes, then give `form.New` the fields in the order they should appear. The `panels` variable comes from your `panel.go`:

```go title="admin/customers.go" preview="A customer form showing Ethan Carter’s details, with an asterisk beside Name, Email and Country."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers lets the team manage the shop's customers.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(customerForm).
		Table(customerTable)
}

func customerForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Phone).Tel().MaxLength(32),
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	)
}

func customerTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable())
}

```

The phone number may stay blank, since its field isn't required. If another customer already uses the email address, an error appears under Email and nothing is saved.

## How a form gets its values

The create page starts with the [defaults you give its fields](fields.md#setting-a-default). The edit page starts with the values of the record.

You may change a value before the form shows it using `AfterStateHydrated`. For example, the shop shows a product code stored as `aud-1001` in capitals:

```go title="admin/products.go" preview="A SKU input displaying AUD-1001 in capitals."
form.NewTextInput(&p.SKU).Label("SKU").AfterStateHydrated(strings.ToUpper),
```

Opening the form doesn't change the record. If someone then saves the form, the code is saved in capitals.

Your function receives the value in its column's type. To show a value in another unit or notation, see [changing a value](conditional-fields.md#transforming-values).

## Responding to changes

Suppose an order needs its shipping date only once it's marked as shipped. You may give the field a [condition](conditional-fields.md), and the browser shows the field as soon as the status changes. The server checks the same condition again when someone saves the form.

If the answer is in your database, use a [live field](conditional-fields.md#live-fields), which asks the server each time the value changes. Or, let your team ask for it with a button using a [form action](form-actions.md).

## Locking the whole form

Once an order is delivered or cancelled, you may want to keep it as it is. Pass a [condition](conditional-fields.md) to the `DisabledWhen` method of the form:

```go title="admin/orders.go"

// ClosedOrderForm locks the edit page of an order that was delivered or
// cancelled.
func ClosedOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewTextInput(&o.Number).Required(),
	).DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusDelivered, models.OrderStatusCancelled))
}

```

The condition reads the saved order. While it holds, your team may read the edit page but can't save it. The create page is never locked.

## Saving the form

When someone submits the form, Halogen leaves out the fields they may not change. It then trims the text, runs the functions you set to convert values, and [validates](validation.md) the result. This is why a rule such as `unique` checks a product code without the spaces around it.

You may also [change a value](conditional-fields.md#transforming-values) after it's validated, just before it's saved. You don't need this for an amount stored in cents: a [money input](text-input.md#saving-amounts-in-cents) converts it for you.

To change several fields together, use the [hooks](../resources/lifecycle-hooks.md) of the resource:

- `MutateBeforeFill` runs before the edit page shows the values.
- `MutateBeforeCreate` runs before a record is created.
- `MutateBeforeSave` runs before a record is updated.

Sometimes a form asks for something that isn't part of the record, such as whether to email the customer a confirmation. An [extra input](fields.md#extra-inputs) passes the answer to a hook, so you don't need a column for it.

## Choosing fields

Start from the value you want to save:

- For a name, a price or a quantity, use a [text input](text-input.md). For a phone number, use a [phone input](phone-input.md), and for notes, a [textarea](textarea.md).
- For one or more choices, use a [select](select.md), a [radio](radio.md), [toggle buttons](toggle-buttons.md) or a [checkbox list](checkbox-list.md). For related records, use a [relationship select](relationship-select.md).
- For yes or no, use a [checkbox](checkbox.md) or a [toggle](toggle.md).
- For a date, use a [date and time picker](date-time-picker.md) or a [date range picker](date-range-picker.md).
- For a rough number, use a [slider](slider.md). You may also offer a [color picker](color-picker.md) or an [icon picker](icon-picker.md).
- For files, use a [file upload](file-upload.md). For long content, use a [rich editor](rich-editor.md), a [Markdown editor](markdown-editor.md) or a [code editor](code-editor.md).
- For a list, use a [tags input](tags-input.md), a [key-value field](key-value.md), a [repeater](repeater.md) or a [builder](builder.md).

## Arranging the form

If your form has more than ten fields, write a function for each section. The function takes the probe and returns the section, as in `func pricing(p *models.Product) *form.Section`. The form then lists them, as in `form.New(details(p), pricing(p), sale(p))`.

You may arrange fields in [columns and groups](layout.md), or split a long form into [sections, tabs or steps](sections.md). If your team may leave a form unfinished, see [drafts and autosave](drafts-and-autosave.md).

For labels, help and the other methods that fields share, see the [fields page](fields.md). You may also [translate a field](translatable-fields.md), [control who may edit it](../users/authorization.md) and [test your form](../testing/resources.md).
