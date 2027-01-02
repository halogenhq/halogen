# Reordering

Let your team put records in order and save each one's position in a column.

## Introduction

Some lists have an order that only your team can decide, such as the categories in a store's menu. You may keep each category's position in an integer column and let your team move the rows. Pass the column to `Reorderable`:

```go title="admin/categories.go" preview="Three categories under a Reorder records button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories lists the categories in the order of the store's menu, which
// an admin arranges by dragging them.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
			Reorder: policies.ReorderCategories,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required())
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				Reorderable(&c.Position)
		})
}

```

The table gets a **Reorder records** button. It adds a handle to each row, which your team can drag or move with the keyboard. The menu of each row has **Move up** and **Move down**, for everyone who can't drag. Halogen saves the order after each move and numbers the positions from 1.

A record that your team creates, copies or imports comes last in the list. To give it another place, set the position in your `MutateBeforeCreate` [hook](../resources/lifecycle-hooks.md).

## Preparing the table

Moving one category changes the position of others, so the user needs to see the whole list. A reorderable table shows its records on [one page](sorting-and-pagination.md#showing-everything-on-one-page) and sorts them by the position. You may make it a [client-side table](custom-data.md#client-side) too.

The panel doesn't start if the table has another default sort, [groups](grouping.md) or [pages by cursor](sorting-and-pagination.md#keep-a-cursor-stable).

The button is disabled while the user searches, filters, opens a tab or sorts in another way.

A table that shows [cards](layout.md#showing-records-as-cards) or appears inside another page doesn't offer it. A phone shows cards too, so to reorder there, keep the rows using `WithoutStackedOnMobile`.

One page holds up to 1,000 records. To allow a different number, change the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

## Choosing who may reorder

Since a move affects the whole list, the policy's answer can't depend on one record. Add a `Reorder` ability to the policy:

```go title="policies/policies.go"

// ReorderCategories lets admins arrange the store's menu.
func ReorderCategories() auth.Ability[models.User] {
	return keepsCatalog
}

```

If the policy has no such ability, the panel doesn't start. Users who fail the check see the list without the button.

A [read-only table](layout.md#making-a-table-read-only) doesn't offer reordering either.

## Counting down

By default, the first record has position 1. If the highest number should come first, change the direction using `ReorderDirection`:

```go title="admin/categories.go"

// RankingTable puts the category with the highest position on top.
func RankingTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).
		Reorderable(&c.Position).
		ReorderDirection(table.SortDirectionDesc)
}

```

## Running code around a move

You may check an order before Halogen saves it using the `BeforeReorder` hook. The `AfterReorder` hook runs once the positions are saved. Both receive the records in the order the user chose:

```go title="admin/category_menu.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

// The store's menu starts with one of the shelves at the catalog's top.
func topLevelFirst(_ context.Context, categories []*models.Category) error {
	if len(categories) > 0 && categories[0].ParentID != nil {
		return auth.Deny("The store's menu opens with a top-level category.")
	}

	return nil
}

func announceFirst(ctx context.Context, categories []*models.Category) error {
	if len(categories) == 0 {
		return nil
	}

	return halogen.NewNotification(categories[0].Name + " opens the store's menu").Send(ctx)
}

```

Register both hooks on the resource with `BeforeReorder(topLevelFirst)` and `AfterReorder(announceFirst)`.

The hooks and the save share one transaction. If a hook returns an error, every record keeps its old position.

Halogen only writes the positions that changed, and it doesn't run your model's own hooks for them. The [activity log](../resources/activity-log.md) gets one entry, for the record that the user moved.

### Handling changes from someone else

If someone added a category after the page loaded, Halogen saves nothing and asks the user to reorder the updated list. If someone deleted one, nothing is saved either, and the move fails with a `404`.

## Testing the order

You may reorder the list in a test. Pass the key of every record to `halogentest.Reorder`, in the order you want:

```go title="tests/categories_test.go"
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminMovesTheSecondCategoryUp(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	categories, err := model.Query[models.Category]().OrderBy("position").Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	categories[0], categories[1] = categories[1], categories[0]
	keys := make([]any, len(categories))
	for i, category := range categories {
		keys[i] = category.ID
	}
	browser := client.ActingAs(&admin).Client.WithoutRedirects()

	halogentest.Reorder(browser.From("/admin/categories"), "/admin/categories", keys...).AssertFound()

	browser.Get("/admin/categories").AssertOK().AssertProp("records.data.0.name", categories[0].Name)
}

```

## Using the order in your store

The position is an ordinary column. Sort by it wherever the store shows its categories. If your list counts down, sort in descending order here too:

```go title="http/menu.go"
import (
	"context"

	"go.laravel.com/model"

	"shop/models"
)

// Menu lists the categories as the team arranged them.
func Menu(ctx context.Context) ([]models.Category, error) {
	return model.Query[models.Category]().OrderBy("position").Get(ctx)
}

```

## Available methods

The first two methods belong to the table. The hooks belong to the resource.

| Option | Method | Does |
|---|---|---|
| Position | `Reorderable` | Save the order in an integer column. |
| Direction | `ReorderDirection` | Count up from the first record or down to the last. |
| Hooks | `BeforeReorder`, `AfterReorder` | Run code before or after the positions change. |
