package audience

import (
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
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
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	readers, err := model.Query[models.Subscriber]().WhereIn("id", []int64{1, 2}).Get(ctx)
	if err != nil || len(readers) != 2 {
		t.Fatalf("readers: %v", err)
	}
	queue := queuetest.New(client)
	notifications := notificationtest.New(client)
	messages := mailtest.New(client)
	events := eventtest.New(client)
	const list = "/admin/forge/subscribers"
	input := map[string]any{"subject": "The next issue", "message": "It arrives on Friday."}
	halogentest.CallBulkAction(editor.WithoutRedirects(), list, "email-selected-subscribers", []string{"2", "501", "1", "1"}, input).AssertFound()
	batch := halogentest.AssertActionQueued(t, queue, "subscribers", "email-selected-subscribers")
	messages.AssertQueuedTimes[mail.Message](0)
	client.Attempt(batch.Jobs[0]).AssertSucceeded()
	halogentest.AssertQueuedOutcome(t, ctx, batch, "501", schema.OutcomeRejected)
	for _, key := range []string{"1", "2"} {
		halogentest.AssertQueuedOutcome(t, ctx, batch, key, schema.OutcomeSucceeded)
		halogentest.AssertActionEvent(t, events, func(e halogen.BulkActionRan) bool { return e.Key == key })
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "subscribers")).AssertSucceeded()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, member(t, ctx, models.RoleEditor), func(n schema.Notification) bool {
		return n.Title == "Emailed 2 readers." && n.Status == schema.StatusSuccess
	})
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return email.Subject == "The next issue" && len(email.BCC) == 2 && email.HasTo("editor@example.com") && email.HasBCC(readers[0].Email) && email.HasBCC(readers[1].Email)
	})
	halogentest.CallBulkAction(editor.WithoutRedirects(), list, "email-selected-subscribers", []string{"501"}, input).AssertFound()
	client.Attempt(halogentest.QueuedRun(t, queue, "subscribers").Jobs[0]).AssertSucceeded()
	messages.AssertQueuedTimes[mail.Message](1)
}

func TestOneQueuedMessageRechecksTheWholeFrozenSelection(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	keys := closedList(t, ctx, 102)
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	queue := queuetest.New(client)
	messages := mailtest.New(client)
	halogentest.CallBulkAction(editor.WithoutRedirects(), subscribersList, "email-selected-subscribers", keys, map[string]any{"subject": "News", "message": "Friday"}).AssertFound()
	batch := halogentest.AssertActionQueued(t, queue, "subscribers", "email-selected-subscribers")
	halogentest.AssertBulkBatch(t, queue, 1)
	gone, err := model.Query[models.Subscriber]().WhereEq("email", "reader0@closed-list.example").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Delete(ctx, &gone); err != nil {
		t.Fatal(err)
	}
	client.Attempt(batch.Jobs[0]).AssertSucceeded()
	halogentest.AssertQueuedOutcome(t, ctx, batch, keys[0], schema.OutcomeRejected)
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return len(email.BCC) == 101 && !email.HasBCC(gone.Email) && email.HasBCC("reader101@closed-list.example")
	})
}
