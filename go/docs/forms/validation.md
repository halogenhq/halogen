# Validation

Check what your team enters, from simple text rules to checks against the database.

## Introduction

You add validation rules to the fields themselves. They apply when your team creates a record and when they edit one:

```go title="admin/products.go" preview="A Price of -5.00 with an error below it saying it must be at least 0."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products checks a product's name, SKU and price.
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
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

If a value breaks a rule, nothing is saved and the error appears under the field. The server checks every rule. The browser checks many of them too, so your team often sees a mistake before sending the form.

To require a value always, on one page or under a condition, see [requiring a value](fields.md#requiring-a-value). Some fields have rules of their own, such as the limits of a [number](text-input.md#setting-a-minimum-and-maximum) or a [date](date-time-picker.md#limiting-the-dates), the number of [choices](select.md#limiting-the-number-of-options) and the [size of a file](file-upload.md#limiting-what-your-team-may-upload).

## Requiring a value depending on another field

You may require a field while another one holds a certain value using `RequiredIf`. In this example, a shipped order needs its shipping date:

```go title="admin/orders.go" preview="A Shipped status and an empty Shipped at picker with a required asterisk."

// ShippedAtForm requires the ship date of a shipped order.
func ShippedAtForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).RequiredIf(&o.Status, models.OrderStatusShipped),
	)
}

```

The asterisk appears as soon as someone selects "Shipped".

To require the field for every value except one, use `RequiredUnless`. Here every product except a draft needs its cost:

```go title="admin/products.go"

// CostForm needs the cost of a product once it leaves the drafts.
func CostForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.Cost).Prefix("$").RequiredUnless(&p.Status, models.ProductStatusDraft),
	)
}

```

You may call these methods more than once. The field is then required as soon as one of them asks for it. For a condition on several fields, use `RequiredWhen`, as shown under [conditional fields](conditional-fields.md#requiring-or-disabling-a-field).

### Requiring a value beside another

Sometimes it only matters whether another field is filled in. The `RequiredWith` method requires a value when the other field has one. For example, a sale price needs the date the sale ends:

```go title="admin/products.go" preview="A Sale price of 199.00 and an empty Sale ends at picker with a required asterisk."

// SaleForm needs the end of a sale that has a price.
func SaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateTimePicker(&p.SaleEndsAt).RequiredWith(&p.SalePrice),
	)
}

```

The `RequiredWithout` method requires a value when the other field is empty. Here a product without a description needs keywords instead:

```go title="admin/products.go"

// FindableForm needs the keywords of a product without a description.
func FindableForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextarea(&p.Description),
		form.NewTextInput(&p.Keywords).RequiredWithout(&p.Description),
	)
}

```

### Requiring a value beside a switch

If the other field is a [toggle](toggle.md) or a [checkbox](checkbox.md), use `RequiredIfAccepted`. It requires a value while the other field is on:

```go title="admin/orders.go" preview="Gift wrap is on, above an empty Gift message with a required asterisk."

// GiftForm needs the message of a wrapped gift.
func GiftForm(o *models.Order) *form.Form {
	return form.New(
		form.NewToggle(&o.GiftWrap),
		form.NewTextarea(&o.Notes).Label("Gift message").RequiredIfAccepted(&o.GiftWrap),
	)
}

```

To require the switch itself to be on, use `Accepted`. To require it to be off, use `Declined`. The [toggle](toggle.md#requiring-the-switch-to-be-on) page shows both.

## Requiring an empty field

You may refuse a value that makes no sense yet using `ProhibitedIf`. For example, a pending order can't have a shipping date:

```go title="admin/orders.go"

// PendingForm refuses the ship date of a pending order.
func PendingForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).ProhibitedIf(&o.Status, models.OrderStatusPending),
	)
}

```

To allow a value in one case only, use `ProhibitedUnless`. Here only an active product may have a sale price:

```go title="admin/products.go"

// ActiveSaleForm takes the sale price of an active product alone.
func ActiveSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.SalePrice).Prefix("$").ProhibitedUnless(&p.Status, models.ProductStatusActive),
	)
}

```

To refuse every value, use `Prohibited`. These rules show an error and leave the field on the page. If your team shouldn't see the field at all, [hide it](conditional-fields.md#showing-or-hiding-a-field) instead.

### Filling one field or the other

Sometimes your team may fill in either of two fields, but not both. The `Prohibits` method requires the other field to be empty while this one has a value. In this example, a category has a color or an image, but not both:

```go title="admin/categories.go"

// CoverForm shows a category with a color or an image, never both.
func CoverForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Prohibits(&c.Image),
		form.NewFileUpload(&c.Image).Image(),
	)
}

```

## Comparing with another field

You may require two fields to differ using `Different`. Here the keywords of a product can't be a copy of its name:

```go title="admin/products.go"

// KeywordsForm refuses keywords that only repeat the name.
func KeywordsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name),
		form.NewTextInput(&p.Keywords).Different(&p.Name),
	)
}

```

The `Same` method requires both values to match. To ask someone to type an email address twice, use `Confirmed`. It compares the field with the one that has the same name and `_confirmation` after it, as shown under [extra inputs](fields.md#extra-inputs).

You may also compare two [numbers](text-input.md#comparing-two-numbers) or two [dates](date-time-picker.md#comparing-with-another-picker).

To ask for a [different value in each item](repeater.md#requiring-different-values) of a repeater, use `Distinct`. It ignores empty values. The panel doesn't start if you use it outside a repeater or a [builder](builder.md).

## Checking text

These rules belong to the [text input](text-input.md), the [textarea](textarea.md) and the [Markdown editor](markdown-editor.md).

### Limiting the length

You may set the shortest and longest text using `MinLength` and `MaxLength`. For an exact number of characters, use `Length`:

```go title="admin/customers.go"

// LengthsForm bounds the name and takes a two-letter country.
func LengthsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).MinLength(2).MaxLength(255),
		form.NewTextInput(&c.Country).Length(2),
	)
}

```

### Limiting the characters

The `AlphaDash` method accepts letters, numbers, dashes and underscores. Here it keeps spaces and symbols out of a product code:

```go title="admin/products.go" preview="An SKU input holding AUD-1001, which takes letters, numbers, dashes and underscores."

// PlainSKUForm keeps the SKU to letters, digits, dashes and underscores.
func PlainSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").AlphaDash())
}

```

There are stricter methods too:

- `AlphaNum` accepts letters and numbers.
- `Alpha` accepts letters alone.
- `ASCII` refuses accents and other scripts, for a system that can't read them.

### Matching a pattern

If your codes have a fixed shape, you may describe it with a regular expression using `Regex`. This one accepts `AUD-1001`:

```go title="admin/products.go"

// PatternSKUForm takes an SKU such as AUD-1001.
func PatternSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").Regex(`^[A-Z]{3}-\d{4}$`))
}

```

Start the pattern with `^` and end it with `$`. Without them, the server accepts text that only contains a match, while the browser always checks the whole text. Inside brackets, write a dash as `\-`, or the browser may ignore the pattern. If a pattern isn't valid, the panel doesn't start.

To refuse a pattern, use `NotRegex`. Only the server checks it.

If you [fill a slug from a name](text-input.md#filling-one-field-from-another), the slug may hold letters of any script, such as `tai-nghe-không-dây`. This pattern accepts them:

```go title="admin/products.go"

const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// SlugForm fills the slug from the name and checks its shape.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Slug).
			DeriveFrom(&p.Name, schema.DeriveTransformSlug).
			Required().
			Regex(slugPattern).
			Unique(),
	)
}

```

### Checking the start and the end

You may require a beginning using `StartsWith`, and refuse an ending using `DoesntEndWith`. Each one takes a list, and one match is enough:

```go title="admin/products.go"

// DepartmentSKUForm takes the SKUs of two departments.
func DepartmentSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			Label("SKU").
			StartsWith("AUD-", "OUT-").
			DoesntEndWith("-TEST"),
	)
}

```

The `EndsWith` and `DoesntStartWith` methods work the same way.

### Allowing or refusing words

You may refuse certain words using `NotOneOf`. In this example, the store already has pages at these addresses:

```go title="admin/categories.go"

// ReservedSlugForm refuses the names of the store's own paths.
func ReservedSlugForm(c *models.Category) *form.Form {
	return form.New(form.NewTextInput(&c.Slug).Required().NotOneOf("cart", "checkout", "search", "admin"))
}

```

The `OneOf` method accepts the listed words alone. If your team should pick one of them, a [select](select.md) is easier to use.

### Checking a format

Some formats have a method of their own, which takes no argument:

- `UUID` and `ULID` check an identifier.
- `IP` checks an IP address, and `IPv4` and `IPv6` check one version of it.
- `MACAddress` checks the address of a network device.
- `JSON` checks that the text is valid JSON.
- `HexColor` checks a color such as `#1d4ed8`.

For an email address, a phone number or a URL, see the [text input](text-input.md#asking-for-an-email-address-phone-number-or-url).

## Keeping a value unique

You may refuse a value that another record already has using `Unique`:

```go title="admin/products.go"

// UniqueSKUForm refuses the SKU of another product.
func UniqueSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").Required().Unique())
}

```

When your team edits a product, it may keep its own code.

:::warning
Also add a unique index to the column. Two people may save the same value at the same moment, and only the database can refuse the second one. The form then shows the error under the field, as if the first save had come earlier.
:::

An index may also cover something that no field checks, such as two columns together. If it refuses a save, or the restore of a deleted record, nothing changes and the user reads that another record already has these values. In a panel with [tenants](../users/tenancy.md#checking-unique-values), the message only says that these values can't be saved, because the other record may belong to another tenant.

You may compare with some of the records only, using `UniqueWhere`. Here a category can't take the name of a top-level one:

```go title="admin/categories.go" preview="A category named Audio with an error saying a top-level category has this name."

// TopLevelNameForm keeps the names of the top-level categories apart.
func TopLevelNameForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).
			Required().
			MaxLength(255).
			UniqueWhere(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
				return query.WhereNull("parent_id")
			}).
			ValidationMessage(form.RuleKindUnique, "A top-level category has this :attribute."),
	)
}

```

### Values of deleted records

If your resource keeps a [trash](../resources/deleting-records.md), the records in it still count. A product in the trash keeps its SKU, so your team can restore it at any time. The error for a second product says that the SKU is taken. It doesn't mention the trash, since not everyone may see it.

To let your team use the SKU of a deleted product again, leave the trash out using `UniqueWhere`:

```go title="admin/products.go"

// ReusedSKUForm refuses the SKU of another product, but for those in the
// trash.
func ReusedSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			Label("SKU").
			Required().
			UniqueWhere(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
				return query.WhereNull("deleted_at")
			}),
	)
}

```

A unique index on the column counts the trash too, so it has to leave out the same records. On PostgreSQL and SQLite, replace it with a partial index:

```sql
create unique index products_sku_unique on products (sku) where deleted_at is null
```

MySQL and MariaDB have no partial indexes, so let deleted records keep their values there. Once another product has taken the SKU of a deleted one, the database refuses to restore the deleted one.

### Checking another table

You may look for the value in another model using `UniqueIn`. In this example, a customer can't use the email address of a team member:

```go title="admin/customers.go"

// NotStaffForm refuses the address of a team member.
func NotStaffForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Email).
			Email().
			UniqueIn(func(u *models.User) *string { return &u.Email }),
	)
}

```

This also helps on a [page of your own](../panels/custom-pages.md), whose form belongs to no model. In a panel with [tenants](../users/tenancy.md), the rule only looks at the current tenant's records if the model's resource belongs to a tenant.

You may limit the check to some records of that model using `UniqueInWhere`. Here a category can't take the address of an active product:

```go title="admin/categories.go"

// DistinctSlugForm refuses the slug of an active product.
func DistinctSlugForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTextInput(&c.Slug).UniqueInWhere(
			func(p *models.Product) *string { return &p.Slug },
			func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
				return query.WhereEq("status", models.ProductStatusActive)
			},
		),
	)
}

```

## Checking that a record exists

A [relationship select](relationship-select.md) already checks that the chosen record exists. If your team types a number instead, you may check it using `ExistsIn`:

```go title="admin/orders.go"

// CustomerNumberForm takes the number of a customer that exists.
func CustomerNumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.CustomerID).
			Label("Customer number").
			Integer().
			ExistsIn(func(c *models.Customer) *int64 { return &c.ID }),
	)
}

```

To accept only some of the records, use `ExistsInWhere`. This form only takes customers in the United States:

```go title="admin/orders.go"

// DomesticCustomerForm takes the number of a customer in the United States.
func DomesticCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.CustomerID).
			Label("Customer number").
			Integer().
			ExistsInWhere(func(c *models.Customer) *int64 { return &c.ID },
				func(query *model.Builder[models.Customer]) *model.Builder[models.Customer] {
					return query.WhereEq("country", "United States")
				}),
	)
}

```

## Using your own rules

You may add any Laravel rule to a field using `Rules`. In this example, the text must be in capitals:

```go title="admin/products.go"

// UppercaseSKUForm requires an SKU in capitals.
func UppercaseSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Rules(rule.Uppercase))
}

```

Only the server checks a rule that you add this way. If a method above does the same, use the method, since the browser may check it too.

### Depending on the user or the record

Some rules depend on who is saving. You may return them from the resource's `RulesFunc` method, which receives the context and the record. In this example, only an admin may cancel an order:

```go title="admin/orders.go"

// Orders is the customers' orders, whose status only an admin sets to
// cancelled.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required(),
			)
		}).
		RulesFunc(func(o *models.Order) *models.OrderStatus { return &o.Status },
			func(ctx context.Context, _ *models.Order) ([]validation.Rule, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return nil, nil
				}
				return []validation.Rule{rule.NotIn(models.OrderStatusCancelled)}, nil
			}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

The first argument is the column to check. To check several columns, call the method once for each. When someone creates a record, the record is `nil`.

These rules are added to those of the field. The form must have a field for the column, or the panel doesn't start.

## Changing the error message

You may replace the message of a rule using `ValidationMessage`. By default, a message calls the field by its label. You may choose another name for it using `ValidationAttribute`:

```go title="admin/orders.go" preview="A Shipped order with no date and the error A shipped order needs its ship date."

// ShipDateForm names the ship date in its error, and says why a shipped
// order needs one.
func ShipDateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			RequiredIf(&o.Status, models.OrderStatusShipped).
			ValidationAttribute("ship date").
			ValidationMessage(form.RuleKindRequired, "A shipped order needs its :attribute."),
	)
}

```

Halogen writes the field's name in place of `:attribute`. A message for `form.RuleKindRequired` covers every way of requiring the field, such as `RequiredOn` and `RequiredIf`.

Other rules have placeholders of their own. For example, `:max` stands for the limit, so the message stays right when you change the limit:

```go title="admin/products.go"

// StockCodeForm words the error of an SKU too long for the labels.
func StockCodeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			MaxLength(32).
			ValidationAttribute("stock code").
			ValidationMessage(form.RuleKindMaxLength, "Keep the :attribute within :max characters."),
	)
}

```

A kind is named after its rule's method: `form.RuleKindStartsWith` for `StartsWith`, `form.RuleKindUUID` for `UUID`. These kinds cover more than one method:

| Kind | In code |
|---|---|
| Required | `form.RuleKindRequired` |
| `Unique` and its variants | `form.RuleKindUnique` |
| `ExistsIn` and its variants | `form.RuleKindExists` |
| A pattern or a phone number | `form.RuleKindRegex` |
| Listed words and the options of a select | `form.RuleKindOneOf` |

The largest length, the largest number and the largest number of items share one kind, and so do the smallest ones. If a field has two of them, your message replaces both.

## Checking a field as your team leaves it

By default, the server checks the form when it's submitted. The `LiveValidation` method checks one field as soon as someone changes it and moves on. This is useful for a value that may already be taken:

```go title="admin/products.go"

// LiveSKUForm checks the SKU as the user leaves the field.
func LiveSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").Required().Unique().LiveValidation())
}

```

The check uses Laravel's Precognition, which runs the rules and saves nothing. You may [turn it on for the whole panel](fields.md#setting-panel-defaults), then turn it off for one field using `WithoutLiveValidation`.

## Available methods

These methods work on any field, except the one for lists:

| Option | Method | Does |
|---|---|---|
| Required by value | `RequiredIf`, `RequiredUnless` | Require a value when another field holds a value, or unless it does. |
| Required by presence | `RequiredWith`, `RequiredWithout` | Require a value when another field is filled or blank. |
| Required by a switch | `RequiredIfAccepted` | Require a value while a switch is on. |
| Empty | `Prohibited`, `ProhibitedIf`, `ProhibitedUnless` | Refuse a value always, on a match or unless there is one. |
| One of two | `Prohibits` | Require the other field to be empty. |
| Comparison | `Same`, `Different` | Match another field or differ from it. |
| Unique | `Unique`, `UniqueWhere` | Refuse a value another record has. |
| Unique elsewhere | `UniqueIn`, `UniqueInWhere` | Refuse a value found in another model. |
| Existing | `ExistsIn`, `ExistsInWhere` | Require a value found in another model. |
| List | `Distinct` | Require a different value in each item. Only for a field inside a repeater or a builder. |
| Laravel rules | `Rules` | Add a rule of Laravel or your own. |
| Name | `ValidationAttribute` | Change what messages call the field. |
| Message | `ValidationMessage` | Replace the message of a kind of rule. |
| Timing | `LiveValidation`, `WithoutLiveValidation` | Check the field as someone leaves it, or on submission. |

These methods belong to the fields that hold text:

| Option | Method | Does |
|---|---|---|
| Length | `MinLength`, `MaxLength`, `Length` | Set the shortest, longest or exact length. |
| Characters | `Alpha`, `AlphaNum`, `AlphaDash`, `ASCII` | Limit the characters. |
| Pattern | `Regex`, `NotRegex` | Require or refuse a pattern. |
| Start | `StartsWith`, `DoesntStartWith` | Require or refuse a prefix. |
| End | `EndsWith`, `DoesntEndWith` | Require or refuse an ending. |
| Words | `OneOf`, `NotOneOf` | Accept or refuse listed words. |
| Identifiers | `UUID`, `ULID` | Check an identifier. |
| Network | `IP`, `IPv4`, `IPv6`, `MACAddress` | Check an address. |
| Other formats | `JSON`, `HexColor` | Check JSON or a color. |

These belong to a switch, a text input or the resource:

| Option | Method | Does |
|---|---|---|
| Agreement | `Accepted`, `Declined` | Require a switch to be on or off. |
| Confirmation | `Confirmed` | Match the field ending in `_confirmation`. |
| Resource rules | `RulesFunc` | Add rules for the user or the record. |
