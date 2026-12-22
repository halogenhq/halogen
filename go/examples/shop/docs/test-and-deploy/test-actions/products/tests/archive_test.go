package tests

//#region testing/actions-and-accounts/queued-action
import (
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/notificationtest"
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
	queue, notifications := queuetest.New(client), notificationtest.New(client)

	list := halogentest.CallBulkAction(browser, "/admin/products", "archive-selected", []any{product.Slug}, nil)
	halogentest.AssertNotified(t, list, schema.StatusInfo, "Archive is running in the background.")
	halogentest.AssertActionQueued(t, queue, "products", "archive-selected")
	halogentest.AssertBulkBatch(t, queue, 1)

	batch := halogentest.QueuedRun(t, queue, "products")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "products")).AssertSucceeded()

	if status := client.Find[models.Product](product.ID).Status; status != models.ProductStatusArchived {
		t.Errorf("the product is %s", status)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, admin, func(sent schema.Notification) bool {
		return sent.Title == "Archive: done for 1."
	})
}

//#endregion testing/actions-and-accounts/queued-action
