package tests

//#region testing/actions-and-accounts/queued-action
import (
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheQueueArchivesTheProducts(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withProductActions))
	admin := client.Create(factories.User)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&admin).From("/admin/products").Client
	fake, notifications := queuetest.New(client), notificationtest.New(client)

	halogentest.CallBulkAction(browser, "/admin/products", "archive-selected", []any{product.Slug}, nil).
		AssertProp("queuedRuns.0.label", "Archive")
	halogentest.AssertActionQueued(t, fake, "products", "archive-selected")
	halogentest.AssertBulkBatch(t, fake, 1)

	batch := halogentest.QueuedRun(t, fake, "products")
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "products")).AssertSucceeded()

	if status := client.Find[models.Product](product.ID).Status; status != models.ProductStatusArchived {
		t.Errorf("the product is %s", status)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, admin, func(sent schema.Notification) bool {
		return sent.Title == "Archive: done for 1"
	})
}

//#endregion testing/actions-and-accounts/queued-action
