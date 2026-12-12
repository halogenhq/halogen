package audience

import (
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"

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
	messages := mailtest.New(client)
	events := eventtest.New(client)
	const list = "/admin/forge/subscribers"
	input := map[string]any{"subject": "The next issue", "message": "It arrives on Friday."}
	halogentest.CallBulkAction(editor.WithoutRedirects(), list, "email-selected-subscribers", []string{"2", "501", "1", "1"}, input).AssertFound()
	page := editor.Get(list).AssertOK()
	halogentest.AssertOutcome(t, page, "501", schema.OutcomeRejected)
	for _, key := range []string{"1", "2"} {
		halogentest.AssertOutcome(t, page, key, schema.OutcomeSucceeded)
		halogentest.AssertActionEvent(t, events, func(e halogen.BulkActionRan) bool { return e.Key == key })
	}
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Emailed 2 readers.")
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool {
		return email.Subject == "The next issue" && len(email.BCC) == 2 && email.HasTo("editor@example.com") && email.HasBCC(readers[0].Email) && email.HasBCC(readers[1].Email)
	})
	halogentest.CallBulkAction(editor.WithoutRedirects(), list, "email-selected-subscribers", []string{"501"}, input).AssertFound()
	messages.AssertQueuedTimes[mail.Message](1)
}
