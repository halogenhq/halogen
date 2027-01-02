# Policies

See every question that a policy may answer, and what Halogen does when you leave one out.

## Introduction

A policy says what a user may do with one kind of record. It answers one question at a time, and each question is called an ability. Most policies answer these four:

```go title="admin/orders.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

func everyone() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// OrderPolicy lets the whole team take and edit orders, and an admin delete one.
func OrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny: everyone,
		Create:  everyone,
		Update:  func(*models.Order) auth.Ability[models.User] { return everyone() },
		Delete:  deleteOrder,
	}
}

func deleteOrder(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes an order.")
	}
}

```

This page lists every ability that Halogen asks about, and what happens when your policy doesn't have it. If you haven't written a policy yet, start with [Authorization](authorization.md). That page also shows how to give a reason, how to limit the records that a user sees, and how to use [Spatie's roles and permissions](authorization.md#roles-and-permissions).

## Abilities of a resource

### Listing, creating, editing and deleting

- `ViewAny` opens the list. It also decides whether the resource appears in the sidebar, in the search, and in the selects of other forms. A bulk action needs it too. Everyone it allows sees the title of each record in the list, even of one they can't open.
- `Create` adds a record, also from the form of a select.
- `Update` changes a record, also from an editable column of the table.
- `Delete` deletes a record. When a user deletes several, Halogen asks about each one.

Every resource with a model needs all four. If you forget one, the panel fails to boot, so no operation stays open by accident.

A resource that [reads from another service](../resources/custom-data-sources.md) only needs `ViewAny`, and the abilities for what its store can do. In a panel for guests, `GuestViewAny` may take the place of `ViewAny`.

### Reading a record, its history and the trash

You may add the other abilities when you need them. Here, the staff can't open an archived product, and nobody may delete a product for good:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

func adminsOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// ProductPolicy also decides who reads a product, its history and the trash.
func ProductPolicy() halogen.Policy[models.Product, models.User] {
	return halogen.Policy[models.Product, models.User]{
		ViewAny:      policies.ViewAnyProducts,
		Create:       policies.CreateProduct,
		Update:       policies.UpdateProduct,
		Delete:       policies.DeleteProduct,
		View:         viewProduct,
		ViewActivity: func(*models.Product) auth.Ability[models.User] { return adminsOnly() },
		Restore:      func(*models.Product) auth.Ability[models.User] { return adminsOnly() },
		ForceDelete:  forceDeleteProduct,
	}
}

func viewProduct(product *models.Product) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || product.Status != models.ProductStatusArchived)
	}
}

func forceDeleteProduct(*models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return auth.Allow(false) }
}

```

- `View` opens a record to read it. Without it, the users who may edit a record may also read it.
- `Replicate` limits which records may be [copied](../actions/built-in-actions.md#copying-a-record). Without it, everyone who may read a record and create one may copy it. A copy always needs both of these.
- `ViewActivity` shows the record's [history](../resources/activity-log.md). Without it, everyone who may read the record sees it.
- `Restore` takes a record out of the trash, and `ForceDelete` removes it for good. You need both if your model uses [soft deletes](../resources/deleting-records.md).

### Working with the whole list

These abilities are about the list, so they don't receive a record:

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// CategoryPolicy also decides who arranges, exports and imports the list, and
// who shares its views.
func CategoryPolicy() halogen.Policy[models.Category, models.User] {
	return halogen.Policy[models.Category, models.User]{
		ViewAny:    policies.ViewAnyCategories,
		Create:     policies.CreateCategory,
		Update:     policies.UpdateCategory,
		Delete:     policies.DeleteCategory,
		Reorder:    adminsOnly,
		Export:     adminsOnly,
		Import:     adminsOnly,
		ShareViews: adminsOnly,
	}
}

```

- `Reorder` lets a user [drag the rows](../tables/reordering.md) into another order. You need it if the table is reorderable.
- `Export` downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can never export it.
- `Import` adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
- `ShareViews` shares a [saved view](../tables/tabs-and-saved-views.md) with the team. Without it, nobody may share one.

An import also asks `Create` or `Update` for each row of the file.

### Discussing a record

If your team may [discuss a record](../panels/collaboration.md), you may choose who writes, and who looks after the messages:

```go title="admin/orders.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// DiscussedOrderPolicy also decides who writes in an order's discussion.
func DiscussedOrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny:            policies.ViewAnyOrders,
		Create:             policies.CreateOrder,
		Update:             policies.UpdateOrder,
		Delete:             policies.DeleteOrder,
		Discuss:            discuss,
		ModerateDiscussion: func(*models.Order) auth.Ability[models.User] { return adminsOnly() },
	}
}

func discuss(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}

		return auth.Deny("This order's discussion is closed.")
	}
}

```

- `Discuss` posts a message or a reply. Without it, everyone who may read the record may write.
- `ModerateDiscussion` edits and deletes the messages of others. Without it, nobody may.

### Revoking a colleague's AI access

If your users connect AI tools to the panel, you may let an admin see and revoke their [access tokens](../ai-and-api/access-tokens.md) and the AI tools that they connected. Add this ability to the policy of your users' resource:

```go title="admin/team.go"
import (
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

// TeamPolicy also lets an admin revoke a colleague's AI access.
func TeamPolicy() halogen.Policy[models.User, models.User] {
	member := func(*models.User) auth.Ability[models.User] { return adminsOnly() }

	return halogen.Policy[models.User, models.User]{
		ViewAny:        adminsOnly,
		Create:         adminsOnly,
		Update:         member,
		Delete:         member,
		RevokeAIAccess: member,
	}
}

```

The admin finds both on the user's View page. Without `RevokeAIAccess`, nobody sees those of another user.

### Letting guests read

In a panel that is [open to guests](authorization.md#guest-access), use `GuestViewAny` and `GuestView` instead of `ViewAny` and `View`. The other abilities always need a user who is logged in.

## Access to pages

A page of your own asks two questions: who may open it, and who may save its form.

| Page | Open | Save |
|---|---|---|
| [Page with a form](../panels/custom-pages.md#access) | The function you pass to `NewPage` | `SubmitFor` |
| [Page of a record](../resources/record-pages.md) | `VisibleFor`, after the resource's own check | `SubmitFor` |
| [Page with your own component](../panels/custom-pages.md) | `Authorize` | `Authorize` of each handler |
| [Dashboard](../widgets/dashboards.md) | `VisibleFor` | |

To open a page, a user must pass the function that you give to `NewPage`, or the page's `VisibleFor` or `Authorize` method. A user who is refused doesn't see the page in the sidebar.

To save the form, they must also pass `SubmitFor`. By default, everyone who may open the page may save it. On the page of a record, the default is the users who may edit the record. A user who may open the page but not save it sees the form and can't change it.

A handler only runs for a user who may also open the page.

If a page has a discussion, name its moderators with `ModerateDiscussionFor`. Without it, there are none.

## Access to actions

An [action](../actions/index.md) asks its own `Authorize` method, not the resource's policy. The method receives the user and what the action works on:

- An action on a row, or on a selection, receives each record.
- An action in a form receives the record, or `nil` on the Create page.
- An action of a page, a resource or the panel has no record.

The built-in actions, such as Edit and Delete, already ask the policy. If your own action needs the same answer, ask the policy too. This one empties the notes of an order, for the users who may edit it:

```go title="admin/clear_notes.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// ClearNotes empties an order's notes.
type ClearNotes struct{}

// Definition keeps the action's defaults.
func (ClearNotes) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d
}

// Authorize asks what the order's Edit page asks.
func (ClearNotes) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle empties the notes.
func (ClearNotes) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"notes": nil}); err != nil {
		return nil, err
	}

	return action.Success("The notes are gone."), nil
}

```

## Access to other parts of the panel

Many parts have a `VisibleFor` method that takes an ability. A user who is refused doesn't see the part, and its data isn't sent to the browser:

- [Fields](authorization.md#field-authorization), [columns](../tables/columns.md) and [entries](../infolists/entries.md)
- [Links in actions](../actions/index.md) and in the [navigation](../panels/navigation.md)
- [Widgets](../widgets/index.md)
- [Render hooks](../customization/render-hooks.md)
- The [assistant](../ai-and-api/assistant.md)

Two features have methods of their own. `ShareScreensFor` chooses who may share an [assistant screen](../ai-and-api/assistant-screens.md), and `ActivityLogPage` chooses who may open the [activity log](../resources/activity-log.md). `ActivityLogExport` chooses who may export it.

## Available methods

You always need these:

| Option | Method | Does |
|---|---|---|
| List | `ViewAny` | See the list. |
| Create | `Create` | Add a record. |
| Edit | `Update` | Change a record. |
| Delete | `Delete` | Delete a record. |

These depend on what the resource offers:

| Option | Method | Without it |
|---|---|---|
| Trash | `Restore`, `ForceDelete` | Needed with soft deletes. |
| Order | `Reorder` | Needed for a reorderable table. |
| View | `View` | Users who may edit may read. |
| Copy | `Replicate` | Users who may read a record and create one may copy it. They always need both. |
| History | `ViewActivity` | Users who may read may see it. |
| Export | `Export` | Users who may list may export. They always need the list. |
| Import | `Import` | Users who may create may import. If it only updates, users who may list may. |
| Sharing views | `ShareViews` | Nobody. |
| Writing | `Discuss` | Users who may read may write. |
| Moderating | `ModerateDiscussion` | Nobody. |
| AI access | `RevokeAIAccess` | Nobody. |
| Guests | `GuestViewAny`, `GuestView` | Guests see nothing. |
