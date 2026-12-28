# Sections, Tabs & Wizards

Group fields under a heading, split them into tabs or ask for them step by step.

## Introduction

A section groups fields that belong together under a heading. For example, you may keep a customer's contact details apart from the rest of the form:

```go title="admin/customers.go" preview="A Contact section with a mail icon and a description above the Email and Phone inputs."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers groups the ways to reach a customer.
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
				form.NewSection("Contact").
					Description("Where the shop reaches the customer about an order.").
					Icon(schema.IconMail).
					Columns(2).
					Schema(
						form.NewTextInput(&c.Email).Email().Required(),
						form.NewTextInput(&c.Phone).Tel(),
					),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

The `Description`, `Icon` and `Columns` are optional. Without columns, each field takes a full row.

If a form has too many sections to scroll through, you may split it into [tabs](#tabs). If your team should answer in a certain order, use a [wizard](#wizard). Sections, tabs and steps only arrange fields. They don't change how the record is saved.

## Changing how a section looks

### Placing the heading beside the fields

On a wide page, you may place the heading to the left of the fields using `Aside`:

```go title="admin/customers.go"

// AsideForm puts the heading and the description beside the fields.
func AsideForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Description("Where the shop reaches the customer about an order.").
			Aside().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

The fields sit in a card of up to 48rem, and the heading stands beside it on the page. If the section itself is narrower than 48rem, the heading moves above the card.

In such a section, a [toggle](toggle.md) that takes the full width becomes a row of the card, with its switch at the end.

### Saving space

The `Compact` method leaves less space around the fields:

```go title="admin/customers.go" preview="A Contact section with little space around the Email and Phone inputs."

// CompactForm fits the section into less room.
func CompactForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Compact().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

### Making a section less prominent

If a section matters less than the others, give it a quieter background using `Secondary`:

```go title="admin/customers.go" preview="A Contact section on a gray background."

// SecondaryForm sets the section back from the form's main content.
func SecondaryForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Secondary().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

You may place a section inside another one. The inner section is drawn without a border.

## Folding a section

You may let your team fold a section they don't need using `Collapsible`. To keep it folded the next time they open the page, add `PersistCollapsed`:

```go title="admin/customers.go" preview="An open Contact section with an arrow to fold it."

// CollapsibleForm lets the user fold the section, and remembers it.
func CollapsibleForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Collapsible().
			PersistCollapsed().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

The browser remembers the choice, so it doesn't follow the user to another device.

To start with the section folded, use `Collapsed`:

```go title="admin/customers.go" preview="A folded Contact section showing only its heading."

// CollapsedForm starts with the section folded.
func CollapsedForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Collapsed().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

If you call `Collapsed` or `PersistCollapsed`, you don't need `Collapsible` as well. The fields of a folded section are still saved. If one of them has an error, the section opens.

In an [infolist](../infolists/entries.md), a section may also wait to load its values until it scrolls into view, using `Lazy`. A form can't use this method. If it does, the panel doesn't start.

## Adding buttons to a section

### Beside the heading

You may place [form actions](form-actions.md) at the end of the heading using `HeaderActions`:

```go title="admin/orders.go" preview="An Order section with a Copy number button beside its heading."

// NumberForm copies the order's number from the section's heading.
func NumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Order").
			HeaderActions(action.NewCopyClientAction("Copy number", &o.Number)).
			Schema(form.NewTextInput(&o.Number).Prefix("#").Required()),
	)
}

```

### Saving one section

The `FooterActions` method places actions below the fields. Add `action.NewSaveSectionAction()` there to save the section by itself:

```go title="admin/orders.go"

// StatusForm saves an order's status alone, with a button of its section.
func StatusForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Status").
			FooterActions(action.NewSaveSectionAction()).
			Schema(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...)),
	)
}

```

The button only appears on the edit page. Changes elsewhere in the form stay there, unsaved. To see the button and what happens on the server, read [saving one section](../resources/editing-records.md#saving-one-section).

## Framing fields without a heading

For a small group, a `Fieldset` draws a frame with a label on it. By default, its fields are in two columns. You may choose another number using `Columns`:

```go title="admin/customers.go" preview="The Email and Phone inputs side by side in a frame labeled Contact."

// FieldsetForm frames the contact details under one legend.
func FieldsetForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewFieldset("Contact").
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

To keep the label without the frame, use `WithoutBorder`:

```go title="admin/customers.go" preview="The label Contact above the Email and Phone inputs, with no frame."

// BorderlessForm keeps the legend without a line around the fields.
func BorderlessForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewFieldset("Contact").
			WithoutBorder().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

```

Screen readers read the label when someone enters the group. If you need neither a label nor a frame, use a [group](layout.md#grouping-fields).

## Editing one related record

A form may also edit a record that belongs to this one. In this example, the order's form holds the fields of its customer:

```go title="admin/orders.go" preview="An order number above the name, email and phone of its customer."
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderCustomerForm writes an order and the customer who placed it in one
// save.
func OrderCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Prefix("#").Required().Unique(),
		form.NewGroup().Columns(2).Relationship(&o.Customer, func(c *models.Customer) []form.Component {
			return []form.Component{
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel().MaxLength(32),
			}
		}),
	)
}

```

The `Relationship` method accepts a belongs-to or a has-one relationship. A `Fieldset` has the same method.

Halogen saves both records in one transaction. If one of them fails, neither is written. The events of the customer model run, but the [hooks](../resources/lifecycle-hooks.md) of the customer's resource don't.

If the order has no customer yet, saving the form creates one. Halogen never deletes the related record. To edit several related records, use a [repeater](repeater.md#editing-related-records).

### Who may edit the related record

The related model needs a resource in the same panel, and the policy of that resource applies:

- If someone may not update customers, they see these fields but can't change them.
- If they may not view customers, the fields are hidden. They are also hidden if the order has no customer and the user may not create one.
- If the customer is in the [trash](../resources/deleting-records.md), the fields are hidden until someone restores them.

An error on a related field has the name of the relationship in front, as in `customer.email`. If another user gives the order a different customer while the form is open, Halogen reports a conflict and writes nothing.

### What a related record can't hold

The panel doesn't start if the fields of a related record include:

- another related record
- a field with `Distinct`
- a [form action](form-actions.md)
- a select that creates or edits records, or picks them from a table
- a `form.NewMorphToSelect`
- a wizard step with `AfterValidation`

It also can't include:

- a layout with `VisibleFor`
- a hidden field with `FillOnCreateFunc`
- a select for a belongs-to-many relationship

The layout itself holds only the fields of the related record. Put the order's own fields in another layout instead of calling `Schema`. A has-one relationship that uses `of_many` isn't accepted either.

You also can't disable the related record's fields together with one condition. Disable each field instead.

## Tabs

Tabs show one group of fields at a time. Add each one using `Tab`. Give `form.NewTab` a label, and pass the fields to `Schema`:

```go title="admin/products.go" preview="Details and Pricing tabs with icons, open on the name and keywords of a product."

// TabbedForm splits a product's fields into two tabs.
func TabbedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTabs().
			Tab(form.NewTab("Details").Icon(schema.IconInfo).Schema(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextarea(&p.Keywords),
			)).
			Tab(form.NewTab("Pricing").Icon(schema.IconTag).Columns(2).Schema(
				form.NewTextInput(&p.Price).Prefix("$").Required(),
				form.NewTextInput(&p.Cost).Prefix("$"),
			)),
	)
}

```

Saving the form saves every tab. If a value is invalid, the form opens the tab that holds it and focuses the field. The label of each tab shows its number of errors.

The page's address holds the open tab, so you may share a link to it. The name in the address is the tab's English label, in small letters with dashes between the words. For example, "Search engines" becomes `?tab=search-engines`.

### Opening on another tab

By default, a form opens on its first tab. You may choose another one using `ActiveTab`, counting from one:

```go title="admin/products.go" preview="Details and Pricing tabs open on Pricing."

// PricingFirstForm opens on the second tab.
func PricingFirstForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		ActiveTab(2).
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

```

To open the tab that each user last used, call `PersistTab`:

```go title="admin/products.go"

// RememberedTabForm opens on the tab that the user last opened.
func RememberedTabForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		PersistTab().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

```

The browser remembers one tab for the whole resource, not one for each record. A tab named in the address comes first, then the remembered one, then the one you chose.

### Showing a badge on a tab

You may add a short text to a tab using `Badge`. The badge is gray unless you set `BadgeColor`:

```go title="admin/products.go" preview="A Details tab with a green Public badge."

// PublicDetailsForm marks the tab whose fields the store page shows.
func PublicDetailsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Tab(form.NewTab("Details").
			Badge("Public").
			BadgeColor(schema.ColorSuccess).
			Schema(form.NewTextInput(&p.Name))))
}

```

If the tab holds a list of related records, you may show how many there are using `BadgeCount`:

```go title="admin/orders.go" preview="An Items tab with a badge of 2 above two order items."
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsTabForm counts an order's items on their tab as the user adds and
// removes them.
func ItemsTabForm(o *models.Order) *form.Form {
	return form.New(form.NewTabs().Tab(
		form.NewTab("Items").
			BadgeCount(&o.Items).
			Schema(form.NewHasManyRepeater(&o.Items).Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Label("Product").Required(),
					form.NewTextInput(&i.Quantity).Required(),
					form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
				}
			})),
	))
}

```

The number changes as someone adds or removes an item. While a tab has errors, their number replaces the badge.

### Placing the tabs beside the fields

If you have many tabs, you may list them to the left of the fields using `Vertical`:

```go title="admin/products.go"

// VerticalTabsForm lists the tabs beside their fields.
func VerticalTabsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		Vertical().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

```

On a small screen, they return to a row above the fields.

### Removing the box around the tabs

Tabs sit in a box of their own. You may remove it using `WithoutContainer`:

```go title="admin/products.go" preview="Details and Pricing tabs directly on the page, without a box."

// UnboxedTabsForm draws no box around the tabs.
func UnboxedTabsForm(p *models.Product) *form.Form {
	return form.New(form.NewTabs().
		WithoutContainer().
		Tab(form.NewTab("Details").Schema(form.NewTextInput(&p.Name))).
		Tab(form.NewTab("Pricing").Schema(form.NewTextInput(&p.Price).Prefix("$"))))
}

```

### Showing a tab to some users only

A tab has the same [visibility methods](layout.md#showing-or-hiding-a-layout) as any layout. In this example, only admins see the total of an order:

```go title="admin/orders.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// SeeTotals lets an admin see and change what an order costs.
func SeeTotals() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// AdminTotalsForm shows an order's total to the admins alone. The order that
// anyone else creates needs its total from a hook.
func AdminTotalsForm(o *models.Order) *form.Form {
	return form.New(form.NewTabs().
		Tab(form.NewTab("Order").Schema(form.NewTextInput(&o.Number).Required())).
		Tab(form.NewTab("Totals").
			VisibleFor(SeeTotals).
			Schema(form.NewTextInput(&o.Total).Prefix("$").Required().Default(numeric.FromInt(0)))))
}

```

The default is for the admin's create page. When someone else creates an order, Halogen saves neither the field nor its default. Set the total in a [hook](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) too, or the database refuses the order.

## Wizard

A wizard asks for the fields in steps, and nobody can move on until the current step is valid. Add each one using `Step`, with a label for `form.NewStep` and the fields in `Schema`:

```go title="admin/orders.go" preview="Step 1 of 2, Customer, with a customer select, a country and a Next button."

// OrderForm takes an order in two steps.
func OrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewWizard().
			SubmitLabel("Place order").
			Step(form.NewStep("Customer").
				Description("Who the order is for, and where it ships.").
				Icon(schema.IconUser).
				Schema(
					form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required(),
					form.NewTextInput(&o.ShippingCountry).Required(),
				)).
			Step(form.NewStep("Review").Icon(schema.IconReceipt).Columns(2).Schema(
				form.NewTextInput(&o.Number).Prefix("#").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required(),
			)),
	)
}

```

The **Next** button checks the step on the server and saves nothing. If the step has no fields, or if the form is [locked](conditional-fields.md#locking-the-whole-form), the next step opens without a check.

The last step has the button that saves the form. You may change its text using `SubmitLabel`. The whole form is checked once more at that point, and the wizard returns to a step that has an error.

A step may have a `Description`, an `Icon` and `Columns`. On a wide page, the steps are listed above the fields. On a narrow one, the user sees "Step 1 of 2".

A few things differ from other forms:

- The page's address holds the open step, as in `?step=review`. The name comes from the label, as it does for a tab.
- A step hidden by a [condition](conditional-fields.md) is left out.
- The View page shows all the steps below each other.
- There is no keyboard shortcut to save, and no bar for unsaved changes.

### Letting users skip steps

Going through every step is slow when your team only wants to change one value of an existing order. The `SkippableOn` method lets them open any step on the pages you name:

```go title="admin/orders.go" preview="Step 2 of 2, Review, with the total of an order and a Back button."

// ReviewFirstForm opens on the review, and lets the user go back at any time.
func ReviewFirstForm(o *models.Order) *form.Form {
	return form.New(
		form.NewWizard().
			SkippableOn(schema.OperationEdit).
			StartOnStep(2).
			CompletedIcon(schema.IconCircleCheck).
			Step(form.NewStep("Customer").Schema(form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required())).
			Step(form.NewStep("Review").Schema(form.NewTextInput(&o.Total).Prefix("$").Required())),
	)
}

```

To allow it on every page, use `Skippable`. The steps they skip are still checked when the form is saved.

This example also opens on the second step, using `StartOnStep`. Steps count from one, and a step named in the address comes first. To change the check mark of a finished step, use `CompletedIcon`.

### Running code after a step

You may run your own code once a step is valid, before the next one opens. In this example, choosing a customer fills in the country to ship to:

```go title="admin/orders.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ShippingForm asks for the customer, then suggests their country as the
// one the order ships to.
func ShippingForm(o *models.Order) *form.Form {
	return form.New(form.NewWizard().
		Step(form.NewStep("Customer").
			Schema(form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required()).
			AfterValidation(shipToCustomer(o))).
		Step(form.NewStep("Shipping").
			Schema(form.NewTextInput(&o.ShippingCountry).Required())))
}

func shipToCustomer(o *models.Order) func(context.Context, *form.State) error {
	return func(ctx context.Context, state *form.State) error {
		id, ok := state.Get(&o.CustomerID)
		if !ok {
			return nil
		}
		customer, err := model.Find[models.Customer](ctx, id)
		if db.IsNotFound(err) {
			return nil
		}
		if err != nil {
			return err
		}
		state.Set(&o.ShippingCountry, customer.Country)

		return nil
	}
}

```

The function receives the values of the form and may change them. To stop on this step, return a `web.InputError` that names the field with the wrong value.

:::warning
The function doesn't run for a step that someone skips. Put rules on the [fields](validation.md) instead.
:::

You may use it in the form of a resource or a relation manager, on a page that saves its form and in the modal of an action. Anywhere else, the panel doesn't start.

## Available methods

These methods are for sections, fieldsets and related records:

| Option | Method | Does |
|---|---|---|
| Section | `NewSection`, `Schema` | Group fields under a heading. |
| Heading | `Description`, `Icon` | Explain the section. |
| Columns | `Columns`, `ResponsiveColumns` | Place the fields side by side. |
| Position | `Aside` | Place the heading beside the fields. |
| Look | `Compact`, `Secondary` | Save space, or use a quieter background. |
| Folding | `Collapsible`, `Collapsed`, `PersistCollapsed` | Fold the section and remember it. |
| Buttons | `HeaderActions`, `FooterActions` | Add actions above or below the fields. |
| Save one section | `NewSaveSectionAction` | Save the section by itself. |
| Loading | `Lazy` | Load an [infolist section](../infolists/entries.md) when it comes into view. |
| Fieldset | `NewFieldset`, `WithoutBorder` | Put a frame or only a label around fields. |
| Related record | `Relationship` | Edit the fields of one related record. |

These are for tabs:

| Option | Method | Does |
|---|---|---|
| Tabs | `NewTabs`, `Tab` | Split a form into tabs. |
| Tab | `NewTab`, `Schema`, `Icon`, `Columns`, `ResponsiveColumns` | Add a tab and its fields. |

| Opening | `ActiveTab`, `PersistTab` | Choose or remember the open tab. |
| Badge | `Badge`, `BadgeColor`, `BadgeCount` | Show a text or a number on a tab. |
| Look | `Vertical`, `WithoutContainer` | List the tabs on the left, or remove the box. |

These are for wizards:

| Option | Method | Does |
|---|---|---|
| Wizard | `NewWizard`, `Step` | Ask for fields in steps. |
| Step | `NewStep`, `Schema`, `Description`, `Icon`, `Columns`, `ResponsiveColumns` | Add a step and its fields. |
| Skipping | `Skippable`, `SkippableOn` | Let users open any step. |
| Opening | `StartOnStep` | Choose the first step shown. |
| Labels | `SubmitLabel`, `CompletedIcon` | Change the save button and the check mark. |
| Code | `AfterValidation` | Run code once a step is valid. |

Sections, fieldsets and tabs also have the methods of [any layout](layout.md#available-methods), such as `InlineLabel` and `VisibleWhen`. A section also has `WithoutGrow`.
