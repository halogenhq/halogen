package audience

import (
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestTheSelectedReadersReceiveOneBlindCopyEach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	readers, err := model.Query[models.Subscriber]().WhereIn("id", []int64{1, 2}).Get(ctx)
	if err != nil || len(readers) != 2 {
		t.Fatalf("readers: %v", err)
	}
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	messages := mailtest.New(client)
	events := eventtest.New(client)
	const list = "/admin/forge/subscribers"
	input := map[string]any{"subject": "The next issue", "message": "It arrives on Friday."}
	halogentest.CallBulkAction(editor.WithoutRedirects(), list, "email-selected-subscribers", []any{"2", "501", "1", "1"}, input).AssertFound()
	batch := halogentest.AssertActionQueued(t, fake, "subscribers", "email-selected-subscribers")
	messages.AssertQueuedTimes[mail.Message](0)
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertSucceeded()
	halogentest.AssertQueuedOutcome(t, ctx, batch, "501", schema.OutcomeRejected)
	for _, key := range []string{"1", "2"} {
		halogentest.AssertQueuedOutcome(t, ctx, batch, key, schema.OutcomeSucceeded)
		halogentest.AssertActionEvent(t, events, func(e halogen.BulkActionRan) bool { return e.Key == key })
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "subscribers")).AssertSucceeded()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == "Đã gửi email cho 2 độc giả" && n.Status == schema.StatusSuccess
	})
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return email.Subject == "The next issue" && len(email.BCC) == 2 && email.HasTo("editor@example.com") && email.HasBCC(readers[0].Email) && email.HasBCC(readers[1].Email)
	})
	halogentest.CallBulkAction(editor.WithoutRedirects(), list, "email-selected-subscribers", []any{"501"}, input).AssertFound()
	client.Attempt(halogentest.QueuedRun(t, fake, "subscribers").Jobs[0].(queue.Job)).AssertSucceeded()
	messages.AssertQueuedTimes[mail.Message](1)
}

func TestOneQueuedMessageRechecksTheWholeFrozenSelection(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	keys := closedList(t, ctx, 102)
	editor := tests.As(t, client, models.RoleEditor)
	fake := queuetest.New(client)
	messages := mailtest.New(client)
	halogentest.CallBulkAction(editor.WithoutRedirects(), subscribersList, "email-selected-subscribers", keys, map[string]any{"subject": "News", "message": "Friday"}).AssertFound()
	batch := halogentest.AssertActionQueued(t, fake, "subscribers", "email-selected-subscribers")
	halogentest.AssertBulkBatch(t, fake, 1)
	gone, err := model.Query[models.Subscriber]().WhereEq("email", "reader0@closed-list.example").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Delete(ctx, &gone); err != nil {
		t.Fatal(err)
	}
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertSucceeded()
	halogentest.AssertQueuedOutcome(t, ctx, batch, keys[0], schema.OutcomeRejected)
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return len(email.BCC) == 101 && !email.HasBCC(gone.Email) && email.HasBCC("reader101@closed-list.example")
	})
}
