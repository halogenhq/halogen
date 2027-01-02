# Queued Actions

Run a long action in the background, show its progress and limit how often it may run.

## Introduction

By default, an action runs while the user waits. If it takes more than a few seconds, you may run it in the background so your team can keep working.

Call `Queued` in the definition. For example, this action takes hundreds of products off the store:

```go title="admin/archive_selected.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ArchiveSelected takes the selected products off the store, a chunk of them
// at a time on the queue.
type ArchiveSelected struct{}

// Definition asks the user to confirm, offers the action on the products
// still on sale or in draft, and runs it on the queue.
func (ArchiveSelected) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Archive").
		Icon(schema.IconArchive).
		RequiresConfirmation().
		VisibleFunc(func(product *models.Product) bool { return product.Status != models.ProductStatusArchived }).
		Queued()
}

// Authorize lets the user archive a product they may change.
func (ArchiveSelected) Authorize(ctx context.Context, user *models.User, product *models.Product) error {
	return policies.UpdateProduct(product)(ctx, user)
}

// Handle archives product, one of the selected products.
func (ArchiveSelected) Handle(ctx context.Context, product *models.Product, _ *models.User, _ struct{}) error {
	return model.Update(ctx, product, db.Values{"status": models.ProductStatusArchived})
}

```

When someone runs it, a toast shows the progress. At the end, the same toast tells them how it went, and the bell keeps the message.

You need two things for this:

- [Database notifications](../panels/notifications.md) on the panel. Without them, the panel won't start with a queued action.
- A running [queue worker](../production/queues-and-files.md).

## Choosing what to queue

You may queue an action on a record, a selection, a resource, a page or a dashboard. A [form action](../forms/form-actions.md) and an action in the user menu always run right away.

A few things only work while the user waits. A queued action can't:

- take an uploaded file
- [change the row](results-and-undo.md#optimistic) before the server answers
- offer [automatic undo](results-and-undo.md#undo)

The panel tells you at startup if you combine them.

### Queuing a selection

A queued action takes up to 100,000 selected records, whatever the [table's own limit](bulk-actions.md#limiting-the-selection) is. It runs on the records that were selected when it started.

The selection bar then offers to select every matching record up to that number. Past the table's limit, the bulk actions that aren't queued are off, and their tooltips say how many records they take.

How the work is split depends on the kind of bulk action:

| Bulk action | Jobs |
|---|---|
| Runs on each record | One job for every 100 records |
| [All or none](bulk-actions.md#changing-all-records-or-none) | One job and one transaction for everything |
| [One call](bulk-actions.md#handling-the-selection-in-one-call) | One job that receives every allowed record |

Each job is tried once. If it fails, it doesn't start again by itself.

### Making a file

A report over a whole year may take minutes to write. An action that [makes a file](results-and-undo.md#downloading-a-file) may run on the queue too. Call both `Downloads` and `Queued` in its definition.

When the file is ready, the toast and the bell offer **Download**, or **Open** if the action [opens its file](results-and-undo.md#opening-a-file). The link works for the person who ran the action, as long as they may open the page it's on. If the action ran on one record and its [policy](../users/policies.md) has a `View`, they must also be allowed to view that record. After [a week](results-and-undo.md#kept-files), the link asks them to run the action again.

For a selection, the action must [handle it in one call](bulk-actions.md#handling-the-selection-in-one-call), so that one job writes one file.

## Choosing a queue and a time limit

A long backup may hold up shorter work. You may give it a queue of its own using `Queue`, which also puts the action in the background. By default, a job may take one minute. You may raise that using `Timeout`:

```go title="admin/back_up.go"

// Definition gives the backup a queue of its own and six hours to finish.
func (BackUpOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Icon(schema.IconArchive).
		Queue("backups").
		Timeout(6 * time.Hour).
		WithoutOverlapping()
}

```

Then start a worker for that queue:

```shell
laravel queue:work --queue=backups
```

The time limit may be from one second to one day. Zero keeps the default. Any other value outside that range stops the panel from starting. It only works with `Queued` or `Queue`. Without one of them, the panel won't start.

When the time is up, the job stops and its open transaction is rolled back. What this means for a selection depends on how the action runs:

- With one record at a time, the finished records stay changed. The one that was running counts as failed, and the rest as not reached.
- An all or none action, or one that handles the selection in one call, does everything in one job. It fails for every record, so give it enough time for the whole selection.

### Running one at a time

Two people may start the same backup. To refuse the second run, use `WithoutOverlapping`, as the previous example does. The second person gets a warning, and nothing is queued.

A run that is waiting counts too. Each panel and each [tenant](../users/tenancy.md) counts on its own. If a run never finishes, the action is free again after a day. Like a time limit, this only works on the queue.

## Checking access in the background

Some time may pass between the click and the job. Halogen checks access and the input before it queues anything, then checks access again inside the job. If the user has lost access to an order by then, the action leaves that order alone.

The input waits in your queue as plain text, and stays there if the job fails. Don't ask for an API key or another secret in a queued action. If a field asks for the user's [current password](../forms/text-input.md#checking-the-current-password), Halogen checks it before it queues the action, and the job gets an empty one.

The whole job stops in these cases:

- The user may no longer use the panel or the tenant.
- The action is on a page, and the user may no longer open that page.
- The action is in a [relation manager](../resources/managing-relationships.md), and the user may no longer edit the record it belongs to.

A queued action sends the same [events](../reference/events.md) as one that runs right away. Two more tell you [when it starts and how it ended](../reference/events.md#queued-action-events).

## Following and cancelling a run

The person who started a run keeps its toast on every page of the same panel and tenant. A selection that takes several jobs shows a percentage. A run with one job, such as a backup, says **Running in the background** instead.

The toast may be closed without stopping the run. The bell's panel lists each run that is still going, above the notifications.

If you set up [broadcasting](../panels/realtime.md), the progress moves as each job ends. Otherwise the page asks every three seconds.

They may press **Cancel**, in the toast or in the bell's panel, to skip the jobs that haven't started. What has already been saved stays saved.

At the end, the page refreshes and the toast shows the notification. If something went wrong, it stays until they close it, even if they closed the toast before. For a selection, the notification counts the records that went through, were refused, failed or weren't reached. If the action [handles the selection in one call](bulk-actions.md#handling-the-selection-in-one-call) and every record went through, it shows your handler's message instead.

## Limiting how often an action runs

A customer shouldn't get the same email ten times. You may set how often one user may run an action using `RateLimit`. Here it's three times an hour for each order. To explain the limit in your own words, use `RateLimitedNotificationFunc`, which receives the time left:

```go title="admin/resend_confirmation.go" preview="A warning toast saying Three confirmations an hour, with the line Resend this one in 40 minutes."
import (
	"context"
	"errors"
	"fmt"
	"math"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ResendConfirmation emails the customer their order's confirmation again.
type ResendConfirmation struct{}

// Definition lets one user resend an order's confirmation three times an
// hour, and words the toast of a fourth attempt.
func (ResendConfirmation) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Resend confirmation").
		Icon(schema.IconMailCheck).
		RateLimit(rate.PerHour(3)).
		RateLimitedNotificationFunc(func(wait time.Duration) action.Notification {
			return TooSoon(int(math.Ceil(wait.Minutes())))
		})
}

// TooSoon is the toast of a fourth attempt.
func TooSoon(minutes int) *halogen.Notification {
	return halogen.NewNotification("Three confirmations an hour").
		Body(fmt.Sprintf("Resend this one in %d minutes.", minutes)).
		Status(schema.StatusWarning)
}

// Authorize lets the whole team resend a confirmation.
func (ResendConfirmation) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

// Handle queues the confirmation to the order's customer.
func (ResendConfirmation) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	customer, err := model.Find[models.Customer](ctx, order.CustomerID)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return action.Danger("This order has no customer to write to."), nil
	}
	if err != nil {
		return nil, err
	}
	message := mail.Message{
		Subject: "Your order #" + order.Number,
		Text:    fmt.Sprintf("We have your order #%s for $%s.", order.Number, order.Total),
	}
	if err := mail.To(mail.Addr(customer.Email, customer.Name)).Queue(ctx, message); err != nil {
		return nil, err
	}

	return action.Success("Confirmation sent to " + customer.Email + "."), nil
}

```

This works for any action, queued or not. Without a message of your own, the toast says how many seconds are left. The answer to the request is `429`.

This example lets everyone on the team send the email. Check your own policy in `Authorize`.

Choose the period with `rate.PerMinute`, `rate.PerHour`, `rate.PerDay`, or `rate.Per` for any other.

You may call the two in any order. The panel won't start with a message and no limit.

### Understanding what counts

The limit is per user. What it counts depends on the action:

- An action on a record has a limit for each record.
- A [form action](../forms/form-actions.md) on an edit page has one for each record. On a create page, every run counts together.
- A bulk action counts each run, whatever was selected.
- An action without a record counts each run.

A run with invalid input counts too. Checking a field while typing doesn't, and neither does a run that stops to ask for a password. A download counts when the browser follows its link. A queued run counts once, however many jobs it has.

The counts are in your default cache. If you have several servers, let them share it.

## Available methods

These methods move an action to the queue and limit how often it runs.

| Option | Method | Does |
|---|---|---|
| Background | `Queued` | Run the action on the queue. |
| Queue | `Queue` | Choose the queue, and run the action on it. |
| Time limit | `Timeout` | Change the one minute each job may take. |
| One at a time | `WithoutOverlapping` | Refuse a second run while one is waiting or running. |
| Rate limit | `RateLimit` | Limit how often a user may run the action. |
| Limit message | `RateLimitedNotificationFunc` | Build the toast from the time left. |
