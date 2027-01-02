package audience

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

const subscribersList = "/admin/forge/subscribers"

// reader0@closed-list.example on.
func closedList(t *testing.T, ctx context.Context, count int) []any {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	keys := make([]any, count)
	for i := range count {
		reader := models.Subscriber{
			PublicationID: forge.ID,
			Email:         fmt.Sprintf("reader%d@closed-list.example", i),
			FirstName:     "Reader",
			Status:        models.SubscriberStatusSubscribed,
		}
		if err := model.Create(ctx, &reader); err != nil {
			t.Fatal(err)
		}
		keys[i] = reader.ID
	}

	return keys
}

func unsubscribed(t *testing.T, ctx context.Context) int {
	t.Helper()
	count, err := model.Query[models.Subscriber]().
		Where("email", "like", "%@closed-list.example").
		WhereEq("status", models.SubscriberStatusUnsubscribed).
		Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return count
}

// How many records each RecordsChanged names, each on its resource's channel
// and on a channel of each record.
func recordsTold(t *testing.T, broadcasts *broadcasttest.Fake) []int {
	t.Helper()
	var told []int
	for _, sent := range broadcasts.Named("RecordsChanged") {
		keys, _ := sent.Payload()["keys"].([]any)
		if len(sent.Channels) != 1+len(keys) {
			t.Errorf("the event of %d records goes out on %d channels", len(keys), len(sent.Channels))
		}
		told = append(told, len(keys))
	}

	return told
}

// Unsubscribing a partner's closed list selects more readers than a request
// writes in time, so it runs on the queue: a job for each chunk of 100
// readers, each of which checks the policy and the action again and tells
// the open lists of its readers in one event, and a notification that tells
// the admin what it did.
func TestUnsubscribingAWholeListRunsOnTheQueueAChunkAtATime(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	keys := closedList(t, ctx, 250)
	queue := queuetest.New(client)
	notifications := notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	halogentest.CallBulkAction(linh.From(subscribersList), subscribersList, "unsubscribe-selected", keys, nil).
		AssertRedirect(subscribersList).
		AssertProp("queuedRuns.0.label", "Unsubscribe").
		AssertProp("queuedRuns.0.isWaiting", true).
		AssertProp("queuedRuns.0.workerCommand", "laravel queue:work").
		AssertPropMissing("queuedRuns.0.notification")
	halogentest.AssertActionQueued(t, queue, "subscribers", "unsubscribe-selected")
	halogentest.AssertBulkBatch(t, queue, 3)
	if count := unsubscribed(t, ctx); count != 0 {
		t.Fatalf("the request unsubscribed %d readers", count)
	}

	// Support unsubscribed one of them meanwhile, so the job that reaches
	// them skips them.
	gone, err := model.Query[models.Subscriber]().WhereEq("email", "reader120@closed-list.example").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &gone, db.Values{"status": models.SubscriberStatusUnsubscribed}); err != nil {
		t.Fatal(err)
	}
	broadcasts := broadcasttest.New(client)
	events := eventtest.New(client, eventtest.Only(halogen.QueuedActionStarted{}, halogen.QueuedActionEnded{}))
	batch := halogentest.QueuedRun(t, queue, "subscribers")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	linh.Get(subscribersList).AssertProp("queuedRuns.0.isWaiting", false)
	halogentest.RunBatchFinally(t, ctx, batch, false)
	finish := halogentest.QueuedRunFinish(t, queue, "subscribers")
	client.Attempt(finish).AssertSucceeded()
	// The queue hands the job out again where its worker died at the end.
	client.Attempt(finish, queuetest.Number(2)).AssertSucceeded()
	notifications.AssertSentTimes[*halogen.Notification](1)
	started, ended := events.Dispatched[halogen.QueuedActionStarted](), events.Dispatched[halogen.QueuedActionEnded]()
	if len(started) != 1 || len(ended) != 1 {
		t.Fatalf("a listener hears %d starts and %d ends of the run", len(started), len(ended))
	}
	run := halogen.QueuedActionStarted{
		Run:      started[0].Run,
		Panel:    "/admin",
		Tenant:   fmt.Sprintf("Publication:%d", gone.PublicationID),
		Resource: "subscribers",
		Action:   "unsubscribe-selected",
		Label:    "Unsubscribe",
		Actor:    strconv.FormatInt(tests.Staff(t, ctx, models.RoleAdmin).ID, 10),
		Records:  250,
	}
	if started[0] != run || run.Run == "" {
		t.Errorf("a listener hears that %+v started, not %+v", started[0], run)
	}
	want := halogen.QueuedActionEnded{
		Run: run.Run, Panel: run.Panel, Tenant: run.Tenant, Resource: run.Resource, Action: run.Action, Label: run.Label,
		Actor: run.Actor, Records: 250, Succeeded: 249, End: halogen.QueuedActionEndFinished,
	}
	if ended[0] != want {
		t.Errorf("a listener hears that %+v ended, not %+v", ended[0], want)
	}

	if count := unsubscribed(t, ctx); count != 250 {
		t.Errorf("the run left %d of 250 readers unsubscribed", count)
	}
	if told := recordsTold(t, broadcasts); !slices.Equal(told, []int{100, 99, 50}) {
		t.Errorf("the run's events name %v readers, not 100, 99 and 50", told)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		return n.Title == "Unsubscribe: done for 249, skipped 1" && n.Status == schema.StatusWarning
	})
}

// A moderator who leaves The Forge while their run waits on the queue takes
// its authority with them: each job checks that they still work for the
// title before it writes, and unsubscribes no one.
func TestAQueuedRunStopsOnceItsMemberLeavesTheTitle(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	keys := closedList(t, ctx, 150)
	queue := queuetest.New(client)
	moderator := tests.Staff(t, ctx, models.RoleModerator)
	browser := tests.As(t, client, models.RoleModerator)

	halogentest.CallBulkAction(browser.From(subscribersList), subscribersList, "unsubscribe-selected", keys, nil).
		AssertRedirect(subscribersList)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := model.Detach(ctx, moderator, forge); err != nil {
		t.Fatal(err)
	}

	events := eventtest.New(client, eventtest.Only(halogen.QueuedActionStarted{}, halogen.QueuedActionEnded{}))
	batch := halogentest.QueuedRun(t, queue, "subscribers")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertFailed()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "subscribers")).AssertSucceeded()
	events.AssertNotDispatched[halogen.QueuedActionStarted]()
	events.AssertDispatched(func(e halogen.QueuedActionEnded) bool {
		return e.End == halogen.QueuedActionEndFailed && e.Records == 150 && e.Succeeded == 0
	})
	if count := unsubscribed(t, ctx); count != 0 {
		t.Errorf("the run unsubscribed %d readers after its moderator left", count)
	}
}

// The admin cancels a run that went to the wrong list: the jobs that hadn't
// started never run, and the notification counts their readers as not
// attempted. The pages show the run as cancelled until it ends, and how
// it went after, and only the admin who started it cancels it.
func TestAQueuedRunIsCancelledByTheMemberWhoStartedIt(t *testing.T) {
	client := tests.New(t, laraveltest.Queue("database"))
	ctx := client.Context()
	keys := closedList(t, ctx, 250)
	notifications := notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	halogentest.CallBulkAction(linh.From(subscribersList), subscribersList, "unsubscribe-selected", keys, nil).
		AssertRedirect(subscribersList)
	page := linh.Get(subscribersList).
		AssertOK().
		AssertProp("queuedRuns.0.label", "Unsubscribe").
		AssertProp("queuedRuns.0.records", 250).
		AssertPropMissing("queuedRuns.0.progress").
		AssertProp("queuedRuns.0.isWaiting", true).
		AssertProp("queuedRuns.0.isCancelled", false)
	id := page.Prop[string]("queuedRuns.0.id")
	cancel := "/admin/forge/queued-runs/" + id
	if url := page.Prop[string]("queuedRuns.0.cancelUrl"); !strings.HasSuffix(url, cancel) {
		t.Errorf("the run cancels at %s, want %s", url, cancel)
	}

	tests.As(t, client, models.RoleModerator).Delete(cancel).AssertNotFound()
	linh.WithoutRedirects().From(subscribersList).Delete(cancel).AssertRedirect(subscribersList)
	linh.Get(subscribersList).
		AssertProp("queuedRuns.0.isCancelled", true).
		AssertPropMissing("queuedRuns.0.cancelUrl").
		AssertPropMissing("queuedRuns.0.notification")

	events := eventtest.New(client, eventtest.Only(halogen.QueuedActionStarted{}, halogen.QueuedActionEnded{}))
	client.Command("queue:work --stop-when-empty").AssertSuccessful()
	events.AssertNotDispatched[halogen.QueuedActionStarted]()
	events.AssertDispatched(func(e halogen.QueuedActionEnded) bool {
		return e.Run == id && e.End == halogen.QueuedActionEndCancelled
	})
	if count := unsubscribed(t, ctx); count != 0 {
		t.Errorf("the cancelled run unsubscribed %d readers", count)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		return n.Title == "Unsubscribe: done for 0, skipped 250" && n.Body != nil && *n.Body == "250 not attempted: the run was cancelled."
	})
	linh.Get(subscribersList).
		AssertProp("queuedRuns.0.id", id).
		AssertProp("queuedRuns.0.notification.title", "Unsubscribe: done for 0, skipped 250").
		AssertPropMissing("queuedRuns.0.cancelUrl")
	linh.WithoutRedirects().From(subscribersList).Delete(cancel).AssertRedirect(subscribersList)
}

// A moderator leaves The Forge while their run waits on the queue, so its job
// fails, and once they are back, their pages tell them so for a minute, in the
// words of their notifications.
func TestAQueuedRunThatFailedSaysSoForAMinute(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	queue, notifications := queuetest.New(client), notificationtest.New(client)
	member := tests.Hire(t, ctx, models.RoleModerator, "lan.pham@example.com")
	moderator := tests.AsUser(client.NewBrowser(), member)
	halogentest.CallBulkAction(moderator.From(subscribersList), subscribersList, "unsubscribe-selected", closedList(t, ctx, 2), nil).
		AssertRedirect(subscribersList)
	client.Freeze()

	batch := halogentest.QueuedRun(t, queue, "subscribers")
	forge := tests.Forge(t, ctx)
	if _, err := model.Detach(ctx, member, forge); err != nil {
		t.Fatal(err)
	}
	client.Attempt(batch.Jobs[0]).AssertFailed()
	if err := model.Attach(ctx, member, forge); err != nil {
		t.Fatal(err)
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	moderator.Get(subscribersList).
		AssertProp("queuedRuns.0.label", "Unsubscribe").
		AssertPropMissing("queuedRuns.0.progress").
		AssertPropMissing("queuedRuns.0.notification")

	client.Attempt(halogentest.QueuedRunFinish(t, queue, "subscribers")).AssertSucceeded()
	var stored schema.Notification
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, member, func(n schema.Notification) bool {
		stored = n
		return true
	})
	if stored.Title != "Unsubscribe: done for 0, skipped 2" || stored.Status == schema.StatusSuccess {
		t.Errorf("the notifications tell of the failed run with %+v", stored)
	}
	for range 2 {
		if runs := moderator.Get(subscribersList).Prop[[]schema.QueuedRun]("queuedRuns"); len(runs) != 1 || !reflect.DeepEqual(runs[0].Notification, &stored) {
			t.Errorf("the pages show the runs %+v, not the notification %+v", runs, stored)
		}
	}
	client.Travel(59 * time.Second)
	moderator.Get(subscribersList).AssertPropCount("queuedRuns", 1)
	client.Travel(time.Second)
	moderator.Get(subscribersList).AssertProp("queuedRuns", []any{})
}

func TestAQueuedRunIsFollowedUnderItsTitleAndLeavesWithoutAWordAfterFiveMinutes(t *testing.T) {
	client := tests.New(t)
	queuetest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)
	halogentest.CallBulkAction(linh.From(subscribersList), subscribersList, "unsubscribe-selected", closedList(t, client.Context(), 2), nil).
		AssertRedirect(subscribersList)
	client.Freeze()

	linh.Get(subscribersList).AssertPropCount("queuedRuns", 1)
	linh.Get("/admin/anvil/subscribers").AssertProp("queuedRuns", []any{})
	client.Travel(5 * time.Minute)
	linh.Get(subscribersList).AssertProp("queuedRuns", []any{})
}

// The editor sends an issue from its View page to every subscribed reader
// of the title, each greeted by their own name by a job of their own, on the
// queue, which the tests run at once, and a notification tells them how many
// it reached. A sent issue goes out once, one without a section never, and
// a reader's job of an issue that isn't sent fails.
func TestTheViewPageSendsTheIssueToTheSubscribedReadersOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	for _, reader := range []models.Subscriber{
		{Email: "ada@example.com", FirstName: "Ada", Status: models.SubscriberStatusSubscribed, Locale: "en"},
		{Email: "grace@example.com", FirstName: "Grace", Status: models.SubscriberStatusSubscribed, Locale: "vi"},
		{Email: "linus@example.com", FirstName: "Linus", Status: models.SubscriberStatusUnsubscribed, Locale: "en"},
	} {
		reader.PublicationID = forge.ID
		if err := model.Create(ctx, &reader); err != nil {
			t.Fatal(err)
		}
	}
	readers, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", forge.ID).
		WhereEq("status", models.SubscriberStatusSubscribed).
		Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	greeting := `<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span>, the release is here.</p>`
	empty := models.Issue{PublicationID: forge.ID, Number: 101, Subject: "Empty"}
	ready := models.Issue{
		PublicationID: forge.ID,
		Number:        102,
		Subject:       "Rust 1.92 lands",
		Preheader:     new(db.NewJSON[any](map[string]any{"en": "Plus: a year of Rust", "vi": "Thêm: một năm Rust"})),
		Intro:         &greeting,
		Sections: db.JSON[[]models.IssueSection]{V: []models.IssueSection{
			{Type: models.IssueSectionHeading, Data: map[string]any{"content": "This week"}},
			{Type: models.IssueSectionStory, Data: map[string]any{"title": "Rust 1.92", "summary": "What happened.", "url": "https://theforge.example/posts/1"}},
		}},
	}
	for _, issue := range []*models.Issue{&empty, &ready} {
		if err := model.Create(ctx, issue); err != nil {
			t.Fatal(err)
		}
	}
	issues := "/admin/forge/issues/"
	view := issues + strconv.FormatInt(ready.ID, 10)
	sent := mailtest.New(client)
	notifications := notificationtest.New(client)
	broadcasts := broadcasttest.New(client)
	events := eventtest.New(client, eventtest.Only(halogen.ActionRan{}, halogen.BulkActionRan{}))
	linh := tests.As(t, client, models.RoleAdmin)

	reach := func() []schema.Stat {
		return halogentest.StatsOverviewData[widgets.IssueReach](t, linh.Get(view).AssertOK()).Stats
	}
	if got := reach(); len(got) != 0 {
		t.Errorf("the page of an issue that isn't sent shows %+v", got)
	}

	page := linh.Get(view).AssertOK().
		AssertProp("headerActions.1.name", "send-issue").
		AssertProp("headerActions.1.requiresConfirmation", true)
	halogentest.AssertRecordActionEnabled(t, page, "send-issue")
	halogentest.AssertRecordActionDisabled(t, linh.Get(issues+strconv.FormatInt(empty.ID, 10)), "send-issue", "")

	halogentest.CallAction(linh.From(view), view, "send-issue", nil).
		AssertRedirect(view).
		AssertProp("queuedRuns.0.label", "Send").
		AssertProp("queuedRuns.0.notification.title", fmt.Sprintf("Sent to %d readers", readers)).
		AssertPropMissing("queuedRuns.0.progress")
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		return n.Title == fmt.Sprintf("Sent to %d readers", readers) && n.Status == schema.StatusSuccess
	})
	// The run on the queue is the issue's own, as a send during the request.
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Action == "send-issue" && e.Key == strconv.FormatInt(ready.ID, 10)
	})
	events.AssertNotDispatched[halogen.BulkActionRan]()
	sent.AssertSentTimes[admin.IssueEmail](readers)
	// Each reader's note greets them by their own name, under the preheader in their own language.
	for _, reader := range []struct{ email, name, preheader string }{
		{"ada@example.com", "Ada", "Plus: a year of Rust"},
		{"grace@example.com", "Grace", "Thêm: một năm Rust"},
	} {
		sent.AssertSent(func(_ admin.IssueEmail, email *mail.Email) bool {
			return email.HasTo(reader.email) && email.Subject == "Rust 1.92 lands" &&
				strings.Contains(email.HTML, "<p>Hi "+reader.name+", the release is here.</p>") &&
				strings.Contains(email.HTML, reader.preheader)
		})
	}
	issue, err := model.Query[models.Issue]().Find(ctx, ready.ID)
	if err != nil {
		t.Fatal(err)
	}
	if issue.Status != models.IssueStatusSent || issue.SentAt == nil {
		t.Errorf("the issue is %s, sent at %v", issue.Status, issue.SentAt)
	}
	// The list and the issue's page follow each percent of the send, by the
	// issue's ID alone, on the title's channel.
	if issue.Reached == nil || issue.Readers == nil || int(*issue.Reached) != readers || int(*issue.Readers) != readers {
		t.Errorf("the send reached %v of %v readers, not %d", issue.Reached, issue.Readers, readers)
	}
	percents := broadcasts.Named("IssueReachedReaders")
	if len(percents) != 100 {
		t.Errorf("the send of %d readers announces itself %d times", readers, len(percents))
	}
	for _, percent := range percents {
		if len(percent.Channels) != 1 || percent.Channels[0].String() != "private-issues.forge" || percent.Payload()["issue"] != float64(ready.ID) {
			t.Errorf("a percent of the send goes out on %v with %v", percent.Channels, percent.Payload())
		}
	}
	if got := reach(); len(got) != 1 || got[0].Label != "Readers reached" || string(got[0].Value) != strconv.Itoa(readers) || got[0].Progress == nil || string(got[0].Progress.MaxValue) != strconv.Itoa(readers) {
		t.Errorf("the issue's page shows %+v", got)
	}

	// A sent issue goes out once.
	halogentest.AssertRecordActionHidden(t, linh.Get(view), "send-issue")
	halogentest.CallAction(linh, view, "send-issue", nil).AssertForbidden()
	sent.AssertSentTimes[admin.IssueEmail](readers)

	ada, err := model.Query[models.Subscriber]().WhereEq("email", "ada@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	refused := client.Attempt(admin.SendIssueEmail{Issue: empty.ID, Reader: ada.ID}).AssertFailed()
	if refused.Err == nil || !strings.Contains(refused.Err.Error(), "issue #101 hasn't been sent, so it goes to no reader") {
		t.Errorf("the draft's email failed with %v", refused.Err)
	}
	sent.AssertSentTimes[admin.IssueEmail](readers)
}

// Two editors who send the same issue at once both find it unsent, and
// both runs go on the queue: the first run that marks it sent mails the
// readers, and the other is refused.
func TestOfTwoSendsOfAnIssueAtOnceOneMailsTheReaders(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	reader := models.Subscriber{PublicationID: forge.ID, Email: "ada@example.com", FirstName: "Ada", Status: models.SubscriberStatusSubscribed}
	if err := model.Create(ctx, &reader); err != nil {
		t.Fatal(err)
	}
	readers, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", forge.ID).
		WhereEq("status", models.SubscriberStatusSubscribed).
		Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	issue := models.Issue{
		PublicationID: forge.ID,
		Number:        103,
		Subject:       "Go 1.27 lands",
		Sections: db.JSON[[]models.IssueSection]{V: []models.IssueSection{
			{Type: models.IssueSectionHeading, Data: map[string]any{"content": "This week"}},
		}},
	}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}
	first, second := issue, issue
	sent := mailtest.New(client)

	if _, err := (admin.SendIssue{}).Handle(ctx, &first, nil, struct{}{}); err != nil {
		t.Fatal(err)
	}
	if _, err := (admin.SendIssue{}).Handle(ctx, &second, nil, struct{}{}); web.StatusOf(err) != http.StatusForbidden {
		t.Errorf("the second send fails with %v, want a 403", err)
	}
	sent.AssertSentTimes[admin.IssueEmail](readers)
	if first.Status != models.IssueStatusSent || first.SentAt == nil {
		t.Errorf("the sent issue is %s, sent at %v", first.Status, first.SentAt)
	}
}

// The readers who never confirmed their address get the link again from the
// list's header, on the mail queue, as one job on no record. A second
// reminder while the first goes on is refused rather than mailing them
// twice, and the next one starts once the first has ended.
func TestPendingReadersAreRemindedOnTheQueueOneReminderAtATime(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	pending, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", forge.ID).
		WhereEq("status", models.SubscriberStatusPending).
		Count(ctx)
	if err != nil || pending < 2 {
		t.Fatalf("the seed has %d pending readers: %v", pending, err)
	}
	queue := queuetest.New(client)
	notifications := notificationtest.New(client)
	sent := mailtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin).From(subscribersList)
	remind := func() *webtest.Response {
		return halogentest.CallResourceAction(linh, subscribersList, "remind-pending-readers", nil).AssertRedirect(subscribersList)
	}

	remind().
		AssertProp("queuedRuns.0.label", "Remind pending readers").
		AssertProp("queuedRuns.0.records", 0)
	remind().
		AssertFlash("toasts.0.title", "Remind pending readers is running already").
		AssertFlash("toasts.0.status", "warning")
	halogentest.AssertActionQueued(t, queue, "subscribers", "remind-pending-readers")
	if batches := queue.Batches(); len(batches) != 1 || batches[0].Queue != "mail" {
		t.Fatalf("the reminders queued %d batches", len(batches))
	}
	sent.AssertQueuedTimes[admin.ConfirmSubscription](0)

	batch := halogentest.QueuedRun(t, queue, "subscribers")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "subscribers")).AssertSucceeded()
	sent.AssertQueuedTimes[admin.ConfirmSubscription](pending)
	sent.AssertQueued(func(_ admin.ConfirmSubscription, email mail.QueuedEmail) bool {
		return email.Subject == "Confirm your subscription to The Forge"
	})
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		return n.Title == fmt.Sprintf("%d pending readers were reminded", pending) && n.Status == schema.StatusSuccess
	})

	remind().AssertPropMissing("queuedRuns.1.notification")
	if batches := queue.Batches(); len(batches) != 2 {
		t.Errorf("the next reminder queued %d batches in all", len(batches))
	}
}
