# Listing Records

Help your team find records, work from the list and use the same actions and filters on several resources.

## Introduction

The list is the page your team sees when they choose a resource in the sidebar. The `Table` method chooses its columns.

You may put tabs above the table using the `Tabs` method. Give each tab a filter. A tab without one, such as **All**, shows every order the user may see:

```go title="admin/orders.go" preview="An Orders list with All, Pending and Shipped tabs above three searchable order numbers."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders splits the list into all the orders, the pending ones and the
// shipped ones.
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
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable()).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").
					Icon(schema.IconClock).
					Filter(&o.Status, models.OrderStatusPending),
				table.NewTab("shipped").
					Icon(schema.IconTruck).
					Filter(&o.Status, models.OrderStatusShipped),
			)
		})
}

```

A tab keeps the same columns. If you need different columns as well, give the resource a [lens](lenses.md).

The tables section covers [columns](../tables/columns.md), [search](../tables/searching.md) and showing a count on each [tab](../tables/tabs-and-saved-views.md).

## Adding actions to the header

Some actions apply to the whole list, so your team shouldn't have to select a row first. You may put them above the table using `IndexHeaderActions` and `NewResourceAction`. For example, an admin may cancel every order that has waited more than two weeks for payment:

```go title="admin/orders.go" preview="An Orders list with Cancel unpaid orders above the search box and three order numbers."
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders, and lets an admin cancel the unpaid ones from
// the list's header.
func Orders() *Resource[models.Order] {
	orders := panels.NewResource[models.Order]()
	return orders.
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		}).
		IndexHeaderActions(action.NewResourceAction(CancelUnpaidOrders{orders}))
}

// CancelUnpaidOrders cancels the orders whose payment hasn't cleared in two
// weeks.
type CancelUnpaidOrders struct{ orders *Resource[models.Order] }

// Definition asks for a confirmation before it cancels anything.
func (CancelUnpaidOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Cancel unpaid orders").
		Icon(schema.IconCircleX).
		RequiresConfirmation()
}

// Authorize lets an admin alone cancel the orders.
func (CancelUnpaidOrders) Authorize(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin cancels unpaid orders.")
}

// Handle cancels the pending orders placed more than 14 days ago.
func (a CancelUnpaidOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	cutoff := date.Now(ctx).AddDate(0, 0, -14)
	orders, err := a.orders.ScopedQuery(ctx)
	if err != nil {
		return nil, err
	}
	cancelled, err := orders.
		WhereEq("status", models.OrderStatusPending).
		WhereLt("placed_at", cutoff).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("Cancelled %d unpaid orders.", cancelled)), nil
}

```

The [action](../actions/index.md) checks who may run it and asks for confirmation. Start its query with `ScopedQuery`, so it only changes orders the user can reach. The search and the selected tab don't narrow this query.

### Keeping Import and Export

If you set up [imports and exports](exporting.md), both actions appear in the header.

When you replace the header, use `NewImportAction` and `NewExportAction` to keep both actions. For example, you may call `transfers(orders)` when setting up the resource:

```go title="admin/orders.go"

func transfers(orders *Resource[models.Order]) {
	orders.IndexHeaderActions(action.NewImportAction(), action.NewExportAction())
}

```

### Choosing actions for a row or selection

By default, each row's menu offers **Edit** and **Delete**, and the toolbar offers **Delete** when someone selects records. You may replace these lists using the `RecordActions` and `ToolbarActions` methods.

For example, a resource that [keeps deleted records](deleting-records.md) can offer **Restore** in both places:

```go title="admin/customers.go" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."
customers.
	RecordActions(action.NewActionGroup(
		action.NewEditAction(),
		action.NewDeleteAction(),
		action.NewRestoreAction(),
		action.NewForceDeleteAction(),
	)).
	ToolbarActions(
		action.NewDeleteBulkAction(),
		action.NewRestoreBulkAction(),
		action.NewForceDeleteBulkAction(),
	)
```

## Showing a summary

You may show [widgets](../widgets/index.md) above the table using the `HeaderWidgets` method, and below it using `FooterWidgets`. A resource's widgets appear on its record pages too. To keep one on the list, use the `On` method:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
	"shop/policies"
)

// Orders shows the month's orders by status between the list's heading and
// its records.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		HeaderWidgets(halogenwidgets.New(widgets.OrdersByStatus{}).On(halogenwidgets.PageIndex)).
		FooterWidgets(halogenwidgets.New(widgets.RevenuePerWeek{}).On(halogenwidgets.PageIndex)).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

## Explaining an empty list

When a list has no records, you may tell your team what to expect. Use `EmptyStateHeading`, `EmptyStateDescription` and `EmptyStateIcon` to change the message and its icon:

```go preview="An empty Orders list with a shopping cart, No orders yet and a message about checkout."
list.EmptyStateHeading("No orders yet").
	EmptyStateDescription("Orders show here once a customer checks out.").
	EmptyStateIcon(schema.IconShoppingCart)
```

If the user can do something to fill the list, you may offer an action there using the `EmptyStateAction` method. The action must be in the list's header too. For example, an admin may sync the supplier's catalog:

```go title="admin/products.go"
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products offers to pull the supplier's catalog into an empty list.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).
				EmptyStateAction[SyncSupplierCatalog]()
		}).
		IndexHeaderActions(
			action.NewResourceAction(SyncSupplierCatalog{}).Label("Sync supplier catalog").Icon(schema.IconRefreshCw),
		)
}

// SyncSupplierCatalog pulls the supplier's catalog into the shop's
// products, as drafts.
type SyncSupplierCatalog struct{}

func (SyncSupplierCatalog) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (SyncSupplierCatalog) Authorize(ctx context.Context, user *models.User) error {
	return policies.CreateProduct()(ctx, user)
}

func (SyncSupplierCatalog) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	synced, err := syncCatalog(ctx)
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%d products synced as drafts.", synced)), nil
}

```

## Making room for more columns

A resource's pages use the panel's content width. If your table has many columns, you may let them fill the window using the `MaxContentWidth` method:

```go title="admin/orders.go" preview="The Orders list using the full page width for the Number column."
return panels.NewResource[models.Order]().
	Policy(Policy[models.Order]{
		ViewAny: policies.ViewAnyOrders,
		Create:  policies.CreateOrder,
		Update:  policies.UpdateOrder,
		Delete:  policies.DeleteOrder,
	}).
	MaxContentWidth(schema.WidthFull).
	RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
```

To change the title, subheading or last breadcrumb, use [page headings](labels-and-urls.md#name-individual-records).

## Creating and editing in modals

If the form is short, your team may not need to leave the list. The `Simple` method opens Create and Edit in modals over the table:

```go title="admin/categories.go" preview="The Categories list with the actions menu open for Headphones, offering Edit and Delete."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories creates and edits the catalog's shelves in its list's modal.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Simple().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		NavigationIcon(schema.IconFolderTree).
		NavigationGroup("Catalog").
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
				form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).
					Label("Parent").
					IgnoreRecord(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Slug),
			)
		})
}

```

If validation fails, the modal stays open so the user can correct the fields. Saving refreshes the list. You may [replace the modal's save](lifecycle-hooks.md#replacing-writes) without changing how other edits are saved.

The modals are as wide as the [form](editing-records.md#adjusting-the-form-width), if you set its width. They have no header actions. [Links to Create and Edit](labels-and-urls.md#linking) open the same modals. View keeps its own page.

By default, the create form has a second button that saves the record and starts another. You may remove it using the `WithoutCreateAnother` method on the table:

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

### Sliding the form in from the side

To open the Edit form in a side panel, use the `SlideOver` method on the Edit action. You may set its width using `ModalWidth`:

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SlideOver edits each category in a wide panel that slides over the list.
func SlideOver(categories *halogen.Resource[models.Category, models.User]) *halogen.Resource[models.Category, models.User] {
	return categories.RecordActions(
		action.NewEditAction().SlideOver().ModalWidth(schema.WidthLG),
		action.NewDeleteAction(),
	)
}

```

## Extending several resources

If several lists need the same action, column or filter, you may add it once using the `ResourcesFunc` method on the panel. Halogen calls your function for each resource, so you may choose which ones to change by their slug.

Give each action, column and filter a name that the resource and its lenses don't already use.

### Adding a column and a row action

In this example, your team can flag any record for an admin, and the customers list shows how often each customer changed:

```go title="admin/panel.go"
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel adds Flag for an admin to every row, and a count of each one's
// changes to the customers.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(databasenotifications.New("notifications")).
		ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
			additions.AddRecordAction(action.NewPanelRecordAction(FlagForAdmin{}).Ability(schema.RecordAbilityView))
			// The log keys its entries by ID, as a customer's URL does.
			if resource.Labels().Slug != "customers" {
				return additions
			}

			return additions.AddColumn(halogen.NewPanelColumn("changes", changes).Label("Changes").Placeholder("0").Toggleable().ToggleableHiddenByDefault())
		})
}

// changes counts the activity log's entries of each listed customer.
func changes(ctx context.Context, slug string, keys []string, _ *models.User) (map[string]any, error) {
	logged, err := db.Table("activity_log").
		WhereEq("resource", slug).
		WhereIn("record_key", keys).
		Pluck[string](ctx, "record_key")
	if err != nil {
		return nil, err
	}
	counts := map[string]any{}
	for _, key := range logged {
		count, _ := counts[key].(int)
		counts[key] = count + 1
	}

	return counts, nil
}

// FlagForAdmin asks the shop's admins to look at a record that seems wrong,
// from any list.
type FlagForAdmin struct{}

// Definition shows the action with a flag.
func (FlagForAdmin) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Flag for an admin").Icon(schema.IconFlag)
}

// Handle tells each admin which record user flagged.
func (FlagForAdmin) Handle(ctx context.Context, user *models.User, slug, key string, _ struct{}) (*action.Result, error) {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, admin := range admins {
		flagged := halogen.NewNotification(fmt.Sprintf("%s flagged %s %s", user.Name, slug, key))
		if err := flagged.SendToDatabase(ctx, &admin); err != nil {
			return nil, err
		}
	}

	return action.Success("The admins will take a look."), nil
}

```

`AddColumn` adds the column, and `NewPanelColumn` loads its values for a whole page of records at once. Your function receives the route keys of the listed records and returns a value for each. The `Label` method sets the heading, and `Placeholder` shows a zero when there is no value. The `Toggleable` method lets the user hide the column, and `ToggleableHiddenByDefault` starts with it hidden.

`AddRecordAction` adds `NewPanelRecordAction` to each row. By default, the user needs permission to update the record. In this example, `Ability` lets anyone who can view a record flag it.

### Offering actions in other places

You may also add an action to the list's header, to a record's page or to a selection:

```go title="admin/panel.go"

func review(panel *halogen.Panel[models.User]) {
	panel.ResourcesFunc(func(_ halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		return additions.AddHeaderAction(action.NewPanelResourceAction(RequestReview{})).
			AddRecordHeaderAction(action.NewPanelRecordAction(FlagForAdmin{}).Ability(schema.RecordAbilityView)).
			AddBulkAction(action.NewPanelBulkAction(FlagSelection{}).Ability(schema.RecordAbilityView))
	})
}

type RequestReview struct{}

func (RequestReview) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Request review")
}

func (RequestReview) Handle(ctx context.Context, user *models.User, slug string, _ struct{}) (*action.Result, error) {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, admin := range admins {
		message := fmt.Sprintf("%s asked you to review %s", user.Name, slug)
		if err := halogen.NewNotification(message).SendToDatabase(ctx, &admin); err != nil {
			return nil, err
		}
	}
	return action.Success("Review requested."), nil
}

type FlagSelection struct{}

func (FlagSelection) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Atomic().SuccessNotificationTitle("Records flagged").
		FailureNotificationTitle("Could not flag the selection")
}

func (FlagSelection) Handle(ctx context.Context, user *models.User, slug, key string, _ struct{}) error {
	_, err := (FlagForAdmin{}).Handle(ctx, user, slug, key, struct{}{})
	return err
}

```

- `AddHeaderAction` takes `NewPanelResourceAction`, which runs on the whole list. By default, the user needs access to the list. You may ask for another ability with `Ability`.
- `AddRecordHeaderAction` puts a record action above an individual record.
- `AddBulkAction` takes `NewPanelBulkAction`, which runs on the selected records. Halogen checks each record separately and reports the ones it refused.

If an error on one record should undo the changes to the others, use the `Atomic` method. It needs a resource with a model.

You may change the messages your team sees using `SuccessNotificationTitle` and `FailureNotificationTitle`.

### Filtering by related records

You may add a filter to the resources you choose using `AddFilter` with `NewPanelFilter`. This filter finds products by their tags:

```go title="admin/panel.go"
import (
	"context"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel adds a Tagged filter to the products' list.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
			if resource.Labels().Slug != "products" {
				return additions
			}
			return additions.AddFilter(halogen.NewPanelFilter("tagged", tagged).
				Label("Tagged").Placeholder("Choose tags").AlwaysVisible().
				Multiple().
				SearchResultsFunc(tagsMatching).
				OptionLabelsFunc(tagLabels))
		})
}

// tagged selects the products of the chosen tags, from the product_tag join
// table.
func tagged(_ context.Context, _ string, tags []string, _ *models.User) *db.Query {
	return db.Table("product_tag").Select("product_id").WhereIn("tag_id", tagIDs(tags))
}

// tagsMatching returns the first 50 tags whose name holds search, by name.
func tagsMatching(ctx context.Context, search string) ([]schema.SelectOption, error) {
	tags, err := model.Query[models.Tag]().WhereContains("name", search).OrderBy("name").Limit(50).Get(ctx)

	return tagOptions(tags), err
}

// tagLabels returns the chosen tags that still exist.
func tagLabels(ctx context.Context, ids []string) ([]schema.SelectOption, error) {
	tags, err := model.Query[models.Tag]().WhereIn("id", tagIDs(ids)).Get(ctx)

	return tagOptions(tags), err
}

func tagIDs(texts []string) []int64 {
	ids := make([]int64, 0, len(texts))
	for _, text := range texts {
		if id, err := strconv.ParseInt(text, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}

	return ids
}

func tagOptions(tags []models.Tag) []schema.SelectOption {
	options := make([]schema.SelectOption, len(tags))
	for i, tag := range tags {
		options[i] = schema.SelectOption{Value: strconv.FormatInt(tag.ID, 10), Label: tag.Name}
	}

	return options
}

```

Its query must select a single column containing the matching primary keys. Here the join table supplies the product IDs for the chosen tags.

The `Multiple` method lets the user choose several tags. The `AlwaysVisible` method keeps the filter on the page, so the user doesn't have to pick it from **Add filter** first.

The `SearchResultsFunc` method finds tags as the user types. You also need `OptionLabelsFunc`, which returns the names of tags that are already chosen, such as when someone follows a link to the filtered list.

If there are only a few choices, you may pass their values and labels to `Options` instead:

```go title="admin/panel.go"

func featuredTags() *halogen.PanelFilter[models.User] {
	return halogen.NewPanelFilter("tagged", tagged).
		Options(form.Option("1", "Wireless"), form.Option("4", "Gift idea"))
}

```

## Available methods

These methods arrange the list and extend the resources on a panel.

| Option | Method | Does |
|---|---|---|
| List | `Table`, `Tabs` | Define columns and switch between subsets. |
| Header | `IndexHeaderActions`, `NewResourceAction` | Run an action without a record. |
| Scope | `ScopedQuery` | Query the records this user can reach. |
| Files | `NewImportAction`, `NewExportAction` | Place the file actions in a header of your own. |
| Rows | `RecordActions`, `ToolbarActions` | Choose row and bulk actions. |
| Summaries | `HeaderWidgets`, `FooterWidgets`, `On` | Put widgets above or below the list. |
| Empty list | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon`, `EmptyStateAction` | Explain an empty table and offer a header action. |
| Width | `MaxContentWidth` | Change the width of the resource's pages. |
| Modals | `Simple`, `SlideOver`, `ModalWidth` | Create and edit over the list. |
| Repeat entry | `WithoutCreateAnother` | Hide **Create and add another**. |
| Several resources | `ResourcesFunc` | Extend each resource on the panel. |
| Column | `AddColumn`, `NewPanelColumn` | Load values for the listed records. |
| Visibility | `Toggleable`, `ToggleableHiddenByDefault` | Let users choose when the column appears. |
| List action | `AddHeaderAction`, `NewPanelResourceAction` | Act on a list. |
| Record action | `AddRecordAction`, `AddRecordHeaderAction`, `NewPanelRecordAction` | Act on a row or record page. |
| Selection | `AddBulkAction`, `NewPanelBulkAction`, `Atomic` | Act on the selected records, all or none if you choose. |
| Permission | `Ability` | Choose the policy check. |
| Feedback | `SuccessNotificationTitle`, `FailureNotificationTitle` | Set the result messages. |
| Filter | `AddFilter`, `NewPanelFilter` | Filter the list by related records. |
| Text | `Label`, `Placeholder` | Set column or filter text. |
| Choices | `Multiple`, `AlwaysVisible`, `Promoted`, `Options` | Allow several values, keep the filter visible, put it beside the search or supply choices. |
| Search | `SearchResultsFunc`, `OptionLabelsFunc` | Search for choices and name the chosen ones. |
