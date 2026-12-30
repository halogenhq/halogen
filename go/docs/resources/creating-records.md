# Creating Records

Choose the fields, buttons, confirmation and destination for someone adding a record.

## Introduction

When someone adds a customer from the list, Halogen opens the resource's form. The policy's `Create` ability decides who may do this. Halogen checks it when the page opens and again when the form is submitted.

You may choose the fields using the `Form` method. A team that takes calls may only need a name, an email address and a country:

```go title="admin/customers.go" preview="A Create customer page with Name, Email and Country fields, an All customers link and a single Create button beside Cancel."
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

// Customers lets the team enter one customer at a time.
func Customers() *halogen.Resource[models.Customer, models.User] {
	customers := panels.NewResource[models.Customer]()
	return customers.
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		WithoutStickyFormActions().
		CreateHeaderActions(action.NewResourceURLAction("All customers").URLFunc(
			func(ctx context.Context, _ *models.User) (string, error) {
				return customers.IndexURL(ctx)
			},
		)).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			).MaxWidth(schema.WidthLG)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable()).WithoutCreateAnother()
		})
}

```

If the email address is already in use, the form shows an error beside it. You may give fields a [default value](../forms/fields.md) or [fill them from a link](labels-and-urls.md#prefill).

## Arranging the form

By default, the form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). The buttons stay at the bottom of the window, in a bar that also tells the user whether they have unsaved changes.

The example above makes the form narrower using the `MaxWidth` method. To put the buttons at the end of the form instead, use `WithoutStickyFormActions` on the resource. Both settings also apply when [editing a record](editing-records.md).

### Adding a link above the form

The Create page has no header actions by default. You may add some using the `CreateHeaderActions` method. In the example above, **All customers** lets the user check the list before they enter another customer.

The customer doesn't exist yet, so the link must work without a record. Create it using `NewResourceURLAction` and build its address with `URLFunc`.

You may also add an [action](../actions/index.md) that runs on the resource.

## Creating several records in a row

The **Create and add another** button saves the record, clears the form and keeps the user on Create. It does this even if you choose a different page to open after saving.

If your team usually adds one record at a time, you may remove this button using the `WithoutCreateAnother` method on the table. It also works in a [simple resource](listing-records.md#simple-resources).

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CategoriesTable closes the create modal after each category.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable()).
		WithoutCreateAnother()
}

```

## Adding your own buttons

You may add a button that creates the record with some fields set, such as **Publish** beside **Create**. Pass it to the `SaveButtons` method of the form, as shown in [drafts and publishing](drafts-and-publishing.md).

## Choosing where to go after creation

By default, Halogen opens the record for editing. To go somewhere else, use the `CreatePageRedirectFunc` method. It receives the customer you just created. This example returns to the list:

```go title="admin/customers.go"

func returnToList(customers *halogen.Resource[models.Customer, models.User]) {
	customers.CreatePageRedirectFunc(func(*models.Customer) halogen.RedirectPage {
		return halogen.RedirectPageIndex
	})
}

```

To choose a page for every resource, use the `ResourceCreatePageRedirect` method on the panel. This example opens View after creation and returns to the list after an edit:

```go title="admin/panel.go"
ResourceCreatePageRedirect(halogen.RedirectPageView).
ResourceEditPageRedirect(halogen.RedirectPageIndex)
```

A resource's own choice wins over the panel's. If the user can't open the page you chose, Halogen tries Edit, then View, then the list.

## Changing the confirmation

After creating a record, Halogen shows a success notification. You may write your own [notification](../panels/notifications.md), such as one with the customer's name. For example, you may build the message in a function that takes the customer's name:

```go title="admin/customers.go" preview="A success notification titled Customer created with Ethan Carter underneath."

// Welcome names the customer the team just added.
func Welcome(name string) *halogen.Notification {
	return halogen.NewNotification("Customer created").Status(schema.StatusSuccess).Body(name)
}

```

Return it from `CreatedNotificationFunc`, which receives the saved record. To show no notification at all, return `nil, nil`:

```go title="admin/customers.go"

func notifyOnCreate(customers *halogen.Resource[models.Customer, models.User]) {
	customers.CreatedNotificationFunc(func(_ context.Context, c *models.Customer) (*halogen.Notification, error) {
		return Welcome(c.Name), nil
	})
}

```

To change the values before they are saved, use a [lifecycle hook](lifecycle-hooks.md).

## Available methods

These methods control the Create page and what happens after it.

| Option | Method | Does |
|---|---|---|
| Permission | `Create` | Decide who may add a record. |
| Fields | `Form` | Define the shared Create and Edit form. |
| Width | `MaxWidth` | Set the width of the form. |
| Buttons | `WithoutStickyFormActions` | Keep the buttons at the end of the form. |
| Header | `CreateHeaderActions` | Offer actions above the form. |
| Link | `NewResourceURLAction`, `URLFunc` | Build a link without a record. |
| Repeat entry | `WithoutCreateAnother` | Remove the second Create button. |
| Own buttons | `SaveButtons` on a form | Create the record with some fields set. |
| Destination | `CreatePageRedirectFunc`, `ResourceCreatePageRedirect` | Choose a page for this resource or the whole panel. |
| Confirmation | `CreatedNotificationFunc` | Change or omit the success notification. |
