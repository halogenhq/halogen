# Slider

Let your team set a number, or a low and a high number, by dragging.

## Introduction

A slider lets your team set a number by dragging a handle. It suits a number that doesn't need to be exact, such as a discount:

```go title="admin/customers.go" preview="A Discount slider at 10 out of 100, with the number at the right of its label."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers sets a customer's discount.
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
				form.NewSlider(&c.Discount).
					HelperText("Percent off every order the customer places."),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

The field may hold whole numbers, floating-point numbers or decimals. The current number appears beside the label.

A slider may also set [two numbers at once](#choosing-a-range). If your team needs to type an exact amount, use a [text input](text-input.md#entering-numbers).

Like every field, a slider has methods for its [label and help](fields.md).

## Setting the minimum and maximum

By default, a slider goes from 0 to 100. You may change both ends using `MinValue` and `MaxValue`:

```go title="admin/customers.go" preview="A Discount slider at 10 out of 30, a third of the way along."

// DiscountRangeForm bounds the discount.
func DiscountRangeForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSlider(&c.Discount).MinValue(0).MaxValue(30),
	)
}

```

Your team may choose both of these numbers, and the server refuses a number outside them.

The minimum must be lower than the maximum, or the panel doesn't start.

## Changing the step

By default, each move adds or takes away 1. You may change this using the `Step` method. This discount goes up five percent at a time:

```go title="admin/customers.go"

// DiscountStepForm moves five percent at a time.
func DiscountStepForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSlider(&c.Discount).MaxValue(30).Step(5),
	)
}

```

The steps count from the minimum. With a minimum of 2 and a step of 5, the slider stops at 2, 7, 12 and so on. If no step lands on the maximum, the slider ends at the last step below it.

The step only affects the browser. The server accepts any number between the minimum and the maximum.

## Choosing a range

If the field holds a pair of numbers, the slider shows two handles. In this example, a product keeps a low and a high stock level in one JSON column:

```go title="admin/products.go" preview="A Stock levels slider with handles at 10 and 60."

// StockLevelsForm slides both ends of the stock to keep.
func StockLevelsForm(p *models.Product) *form.Form {
	return form.New(
		// The warehouse reorders below the low end, up to the high end.
		form.NewSlider(&p.StockLevels).MaxValue(200).Step(10),
	)
}

```

The field's type is `db.JSON[[2]int]`, or a pointer to it.

The server refuses a pair whose first number is higher than its second. It also checks both numbers against the minimum and the maximum.

## Leaving the slider empty

If the column is nullable and has no value, the handle rests at the start. For a pair, the handles rest at both ends. The column stays `null` until someone moves a handle.

## Available methods

A slider also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Slider | `NewSlider` | Set a number or a pair by dragging. |
| Limits | `MinValue`, `MaxValue` | Change the range from 0 to 100. |
| Step | `Step` | Choose how far each move goes. |
