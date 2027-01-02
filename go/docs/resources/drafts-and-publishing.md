# Drafts & Publishing

Keep a record as a draft and publish it with a button that sets its status.

## Introduction

Sometimes a record isn't ready for your customers yet. Your team starts a product today, adds its description tomorrow and puts it on sale next week. Until then, the product is a draft.

A draft is a normal record with a column that says so, such as a status. You may add a **Publish** button that saves the form and changes this status in one step. Pass it to the `SaveButtons` method of the form:

```go title="admin/products.go" preview="A draft product with a name, a description and the Draft status selected, above a Save button and a Publish button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose drafts a button publishes.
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
				form.NewTextarea(&p.Description).RequiredIf(&p.Status, models.ProductStatusActive),
				form.NewToggleButtons(&p.Status).
					EnumOptions(models.ProductStatuses...).
					Default(models.ProductStatusDraft).
					Grouped(),
			).SaveButtons(
				form.NewSaveButton("publish").Set(&p.Status, models.ProductStatusActive),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextColumn(&p.Status).Badge(),
			)
		})
}

```

**Save** keeps the product as a draft. **Publish** saves everything in the form too, and the status becomes "Active".

:::warning
Halogen doesn't hide a draft from your customers. Your website reads the same table, so its own queries must leave the drafts out.
:::

If you want to keep what someone types before they save it, see [drafts and autosave](../forms/drafts-and-autosave.md) instead. Those drafts stay in the browser.

## Starting with a draft

In the example above, the `Default` method selects "Draft" on the Create page. Someone who only clicks **Create** gets a draft. If they click **Publish** there, the product is created and published at once.

The status is also a field of the form, so your team sees it and may change it back. If they shouldn't see it, use a [hidden field](../forms/hidden.md) for the status. The button can only set a field that is in the form.

## Adding a publish button

Create a button using `form.NewSaveButton` and give it a name. Then pass a field and its value to the `Set` method. You may call it once for each field that the button changes:

```go title="admin/products.go" preview="A draft product with Featured off, above Save, Publish and Publish on the home page buttons."

// FeaturedForm publishes a product, on the home page or without it.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
		form.NewToggle(&p.Featured),
	).SaveButtons(
		form.NewSaveButton("publish").Set(&p.Status, models.ProductStatusActive),
		form.NewSaveButton("feature").
			Label("Publish on the home page").
			Set(&p.Status, models.ProductStatusActive).
			Set(&p.Featured, true),
	)
}

```

By default, the text on the button comes from its name. For example, `take-off-sale` becomes "Take off sale". You may write your own using `Label`.

The buttons appear beside the form's own button, in the order you list them. They also work in a [modal](listing-records.md#simple-resources) and in the form of a [relation manager](managing-relationships.md). Pressing Enter or Cmd+S still saves the form without them.

A button does nothing after the save that **Save** wouldn't do. To send an email or call another service, use a [lifecycle hook](lifecycle-hooks.md) or an [action](../actions/index.md).

### Which fields a button may set

A button may set most fields, such as a select, a toggle, a text or a date. It can't set a password, a file, a list of items, a related record or a translated text. If you try, the panel doesn't start and the message names the button.

You write the value once, when the panel starts. For this reason, never pass the current time to `Set`. To save when a product was published, set the date in a [lifecycle hook](lifecycle-hooks.md#change-the-forms-values-before-theyre-written).

## Showing a button at the right time

If the form already holds the values of a button, the button is hidden. In the first example, **Publish** disappears once the product is active, so you don't need a condition for that.

You may show a button only while a [condition](../forms/conditional-fields.md) holds using `VisibleWhen`, or hide it using `HiddenWhen`. To leave it out of the Create or the Edit page, use `HiddenOn`. In this example, only a draft can be published, and only a product that isn't a draft can be taken off sale:

```go title="admin/products.go" preview="An active product above a Save button and a Take off sale button."

// StatusForm publishes a draft, and takes any other product off sale.
func StatusForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	).SaveButtons(
		form.NewSaveButton("publish").
			Set(&p.Status, models.ProductStatusActive).
			VisibleWhen(form.Field(&p.Status).Eq(models.ProductStatusDraft)),
		form.NewSaveButton("take-off-sale").
			Set(&p.Status, models.ProductStatusArchived).
			HiddenWhen(form.Field(&p.Status).Eq(models.ProductStatusDraft)).
			HiddenOn(schema.OperationCreate),
	)
}

```

A condition reads the form as it stands, before the button sets its values. The server checks it again when someone clicks the button.

## Asking for more before publishing

A draft may miss things that a published product needs. In the first example, the description has the `RequiredIf` rule, so only an active product needs one.

The server sets the values of the button first and then checks the form. If the description is empty, **Publish** shows an error on it and saves nothing. **Save** still keeps the draft without a description. You may use any other [rule that depends on a field](../forms/validation.md#validation-rules) in the same way.

## Deciding who may publish

Often everyone may write a draft, but only some people may publish it. Add an ability to the policy:

```go title="policies/policies.go"

// PublishProduct lets an admin put a product on sale.
func PublishProduct() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

Then pass it to the `EditableFor` method of the status:

```go title="admin/products.go"

// ReviewedForm leaves the status, and its button, to who may publish.
func ReviewedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).
			EnumOptions(models.ProductStatuses...).
			Grouped().
			EditableFor(policies.PublishProduct),
	).SaveButtons(
		form.NewSaveButton("publish").Set(&p.Status, models.ProductStatusActive),
	)
}

```

The others still see the status, but they can't change it. They don't get the **Publish** button either, because a button never sets a field that the user can't change. If they send the request by hand, the server refuses it.

### Hiding only the button

You may also pass an ability to the `VisibleFor` method of the button:

```go title="admin/products.go"

// ShortcutForm offers the button to who may publish.
func ShortcutForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	).SaveButtons(
		form.NewSaveButton("publish").
			Set(&p.Status, models.ProductStatusActive).
			VisibleFor(policies.PublishProduct),
	)
}

```

:::warning
This only takes away the button. Anyone who may change the status can still select "Active" and click **Save**. To decide who may publish, protect the field.
:::

## Finding the drafts

Your team needs to find what isn't published yet. You may give the drafts a [tab](../tables/tabs-and-saved-views.md) with a count, or add a [filter](../tables/filters.md) on the status.

To publish several drafts at once, write a [bulk action](../actions/bulk-actions.md). A save button only works in a form.

## Publishing with autosave

If the edit page [saves itself](../forms/drafts-and-autosave.md#saving-automatically), it saves the status like any other field. An automatic save never clicks a button for your team, so a draft stays a draft until someone publishes it.

After the product is published, each pause in typing changes the live product. If that's a problem, leave autosave off for this resource.

## Testing a publish button

The browser sends the name of the button in the address of the save, as `?_button=publish`. Your test may do the same. This one checks that a product needs its description before it's published:

```go title="tests/products_test.go"
import (
	"testing"

	"shop/database/factories"
	"shop/models"
)

func TestADraftNeedsADescriptionToBePublished(t *testing.T) {
	client := New(t)
	admin := client.Create(factories.User)
	draft := client.Create(factories.Product, func(p *models.Product) { p.Status = models.ProductStatusDraft })
	browser := client.ActingAs(&admin).Client
	input := map[string]any{"name": draft.Name, "description": "", "status": "draft"}

	browser.WithHeader("If-Match", "*").PatchJSON("/admin/products/"+draft.Slug+"?_button=publish", input).
		AssertUnprocessable().AssertInvalid("description")
	input["description"] = "Closed-back, 40 hours a charge."
	browser.WithHeader("If-Match", "*").PatchJSON("/admin/products/"+draft.Slug+"?_button=publish", input).
		AssertRedirect("/admin/products/" + draft.Slug + "/edit")

	if stored := client.Find[models.Product](draft.ID); stored.Status != models.ProductStatusActive {
		t.Errorf("the product is %s", stored.Status)
	}
}

```

A button that the user may not use answers with a 403 error, and one that the form doesn't have with a 404.

## Available methods

| Option | Method | Does |
|---|---|---|
| Buttons | `SaveButtons` on a form | Add buttons beside the form's own. |
| Button | `form.NewSaveButton` | Create a button with a name. |
| Value | `Set` | Set a field when the button saves the form. |
| Text | `Label` | Write the text of the button. |
| Condition | `VisibleWhen`, `HiddenWhen` | Show or hide the button while a condition holds. |
| Page | `HiddenOn` | Leave the button out of a page. |
| Access | `VisibleFor` | Show the button to those with an ability. |
