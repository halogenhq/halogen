# Resources

Give your team a table and a form for managing the records of a model.

A resource gives your team pages to list, create, edit and delete the records of a model. Your team can find them by name and check how many orders they've placed.

The `Table` method lists the columns your team sees. The `Form` method lists the fields they fill in:

```go title="admin/customers.go" preview="A Customers list with a search box and sortable Name, Country and Orders columns."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

// Customers lets the team maintain contact details and compare order counts.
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
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	)
}

func customerTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name).Sortable().Searchable(),
		table.NewTextColumn(&c.Country).Sortable(),
		table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
	)
}

```

The table shows how many orders each customer has. The form asks for a name, an email address and a country.

Call `halogen.For` once, with the type of user who signs in to your panel. Pass the model to `NewResource` and its [policy](../users/policies.md) to `Policy`.

Give the form and the table a function each, and pass their names to `Form` and `Table`. Both receive the model. Give each field and column a pointer to one of its fields, such as `&c.Email`. Halogen finds the matching column when the panel boots.

The key of a model may be a number, a UUID, a ULID or text. [Model Keys and Connections](models.md) has the details, and covers database views too. If your records aren't in your database, you may use a [record store](custom-data-sources.md) instead of a model.

## Generating a resource

If you already have a model, Halogen can write its resource for you. Run your migrations, then run this command in your application directory:

```sh
laravel make:halogen-resource Customer
```

Halogen reads the model and its database table to choose the fields, columns and filters. It also writes [relation managers](managing-relationships.md) for the related records it can list. If the database can't be reached, it uses the model alone and tells you what is missing, such as the length of a text.

Give the name of a model in your `models` package. The command writes tests too, so review them with the resource. The resource goes in the `admin` package. You may choose another one with `--dir`.

To generate a resource for every model that doesn't have one, leave out the name and pass `--all`:

```sh
laravel make:halogen-resource --all
```

Halogen names each record by its `name` or `title` column. To use another one, such as the email address, pass it with `--record-title-attribute`:

```sh
laravel make:halogen-resource Customer --record-title-attribute email
```

Pass `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, pass `--simple` to open it [in a modal](listing-records.md#simple-resources).

### Reviewing the policy

If the model has no policy, the command writes one in the `policies` package and asks who may manage the records:

- **Nobody** is the default. The policy refuses everything, and nobody sees the resource until you decide [who may do what](../users/policies.md). In a script, where nobody can answer, the command writes this one.
- **Everyone who may open the panel** lets your team start at once. Before you deploy, narrow it.

If the package has some of the functions already, the command asks about the others and adds them to the model's file. The generated tests need a user who may manage the records. If the functions refuse everyone, they start with `t.Skip`. Remove it once you have written the policy.

The policy only has the abilities that every resource needs, plus `View` if you passed `--view`. Add the optional ones you want, such as `Replicate`.

### Reviewing the form and table

Check what the command chose. Remove any value that your team shouldn't see or change. Then compare the required fields, length limits and unique values with your own rules.

A generated customer resource may look like this:

```go title="admin/customers.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Customers is the customer resource: the list that searches and sorts
// them, and the form that writes them.
func Customers() *Resource[models.Customer] {
	everyone := func(context.Context, *models.User) error { return nil }
	each := func(*models.Customer) auth.Ability[models.User] { return everyone }

	return panels.NewResource[models.Customer]().
		RecordTitleAttribute(func(p *models.Customer) *string { return &p.Name }).
		// Every user whom the panel lets in may view, create, edit and delete
		// every customer: narrow each ability to the application's rules
		// before deploying.
		Policy(Policy[models.Customer]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return everyone },
			Update:  each,
			Delete:  each,
		}).
		Form(func(p *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).MaxLength(255).Required(),
				form.NewTextInput(&p.Email).Email().MaxLength(255).Required().Unique(),
				form.NewTextInput(&p.Phone).MaxLength(32),
				form.NewTextInput(&p.Country).MaxLength(100).Required(),
				form.NewTextInput(&p.Region).MaxLength(100),
				form.NewDatePicker(&p.Birthday),
				form.NewCheckboxList(&p.Newsletters).EnumOptions(models.NewsletterNewArrivals, models.NewsletterOffers, models.NewsletterBackInStock),
				form.NewTextInput(&p.Discount),
				form.NewTagsInput(&p.Tags),
				form.NewCheckboxList(&p.ContactChannels).EnumOptions(models.ContactChannelEmail, models.ContactChannelSMS, models.ContactChannelPhone),
			)
		}).
		Table(func(p *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&p.ID).Label("ID").Sortable(),
				table.NewTextColumn(&p.Name).Searchable().Sortable(),
				table.NewTextColumn(&p.Email).Searchable().Sortable(),
				table.NewTextColumn(&p.Phone).Searchable().Sortable(),
				table.NewTextColumn(&p.Country).Searchable().Sortable(),
				table.NewTextColumn(&p.Region).Searchable().Sortable(),
				table.NewTextColumn(&p.CreatedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.UpdatedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.DeletedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.Birthday).Date().Sortable(),
				table.NewTextColumn(&p.Discount).Numeric(0).Sortable(),
				table.NewTextColumn(&p.Tags).Badge(),
			)
		}).
		RelationManagers(CustomerOrders())
}

```

## Registering the resource

Use the `Resources` method to add the resource to your [panel](../panels/index.md):

```go title="admin/panel.go"
Resources(Customers())
```

Sign in as someone who may list customers and open `/admin/customers`. The policy decides what each user may do with a customer. To limit which customers they can reach at all, change the [resource query](../users/authorization.md).

## Choosing what each page shows

You declare the form and the table once, and each page uses them:

- On the [list](listing-records.md), your team can search, sort and act on several records together.
- [Create](creating-records.md) and [Edit](editing-records.md) share the form. [View](viewing-records.md) shows it read-only, unless you give it an infolist.
- You may check a change with a [lifecycle hook](lifecycle-hooks.md), [restore a deleted record](deleting-records.md) or see who changed it in the [activity log](activity-log.md).

To help your team find a record in other ways, add [global search](global-search.md) or a [lens](lenses.md). You may also give a task its own [record page](record-pages.md), or [export](exporting.md) and [import](importing.md) records.

### Leaving out pages

Sometimes a resource doesn't need every page. For example, your team adds photos on the product form, so a list of photos only needs to show the files and let an admin delete them.

Use `WithoutCreatePage` and `WithoutEditPage` to leave out the two forms. If the list already shows everything, you may leave out the View page with `WithoutViewPage` too:

```go title="admin/photos.go"

// Photos lists the photos that the product form uploads, which arrive and
// change through that form, largest first.
func Photos() *halogen.StoreResource[stores.ProductPhoto, models.User] {
	return halogen.NewStoreResource(stores.ProductPhotos{}, func(p *stores.ProductPhoto) *string { return &p.Name }).
		Slug("photos").
		ModelLabel("photo").
		PluralModelLabel("photos").
		NavigationLabel("Photos").
		NavigationIcon(schema.IconImages).
		NavigationGroup("Catalog").
		NavigationSort(3).
		RecordTitleAttribute(func(p *stores.ProductPhoto) *string { return &p.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Policy(halogen.Policy[stores.ProductPhoto, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Delete:  DeletePhoto,
		}).
		Table(func(p *stores.ProductPhoto) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Label("File name").Sortable().Searchable(),
				table.NewTextColumn(&p.Size).Numeric(0).Suffix(" bytes").Sortable(),
			).
				DefaultSort(&p.Size, table.SortDirectionDesc).
				Paginated(25, 50)
		})
}

// DeletePhoto lets an admin delete a photo that no product shows.
func DeletePhoto(photo *stores.ProductPhoto) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin deletes a photo.")
		}
		shown, err := model.Query[models.Product]().
			WhereJSONContains("images", "products/"+photo.Name).
			Exists(ctx)
		if err != nil {
			return err
		}
		if shown {
			return auth.Deny("A product shows this photo: remove it from the product first.")
		}

		return nil
	}
}

```

This resource reads its photos from a [record store](custom-data-sources.md), but a resource with a model takes the same three options.

Without an Edit page, choosing a row opens the View page. An [editable column](../tables/editable-columns.md) still saves. Without a View page, the policy's `View` ability still decides who may open a record's private files and its other pages.

If you list actions yourself, leave out those that open a missing page. The panel doesn't start with one.

## Available methods

These methods define your first resource. See [resource methods](../reference/resource-methods.md) for the full list of settings.

| Option | Method | Does |
|---|---|---|
| Model | `NewResource` | Choose the records to manage. |
| Access | `Policy`, `For` | Choose the policy and the panel's user type. |
| List | `Table` | Define the table. |
| Fields | `Form` | Define the form for creating and editing records. |
| Registration | `Resources` | Add the resource to a panel. |
| Pages | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | Leave out a page. |
