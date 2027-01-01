package posts

// A post's review thread: its writer and the editors talk it over on its
// edit page, a mention notifies only those who may read the post and tells
// the writer whom it didn't, a reply notifies the thread, the delivery checks
// the reader's access again and links each to the page they reach the post
// through, a mention goes by email too under the same check as the queue
// sends it, and a message's Markdown never runs a script or a javascript:
// link.

import (
	"context"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/db"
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

func inReview(t *testing.T, ctx context.Context) (models.User, models.User, models.Post) {
	t.Helper()
	writer, reviewer := *tests.Staff(t, ctx, models.RoleContributor), *tests.Staff(t, ctx, models.RoleEditor)
	title := "Components at the edge, in review"
	post := models.Post{
		PublicationID: 1,
		UserID:        writer.ID,
		ReviewerID:    &reviewer.ID,
		Title:         title,
		Slug:          models.Slug(title),
		Stage:         models.StageInReview,
		Content:       new("<p>Begin small.</p>"),
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return writer, reviewer, post
}

func pageOf(post models.Post) string {
	return "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
}

// They freelance, and read their own posts alone.
func demote(t *testing.T, ctx context.Context, user models.User) {
	t.Helper()
	if _, err := db.Table("users").WhereEq("id", user.ID).Update(ctx, db.Values{"role": models.RoleContributor}); err != nil {
		t.Fatal(err)
	}
}

func delivered(t *testing.T, ctx context.Context, user models.User) []schema.Notification {
	t.Helper()
	rows, err := db.Table("notifications").WhereEq("user_id", user.ID).Pluck[db.JSON[schema.Notification]](ctx, "data")
	if err != nil {
		t.Fatal(err)
	}
	notifications := make([]schema.Notification, len(rows))
	for i, row := range rows {
		notifications[i] = row.V
	}

	return notifications
}

func TestAContributorTalksInHisOwnPostsThreadAndNeverSeesAnotherWritersOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)
	other := unpublishedPostOfAnother(t, ctx, models.RoleContributor)
	bao := tests.AsUser(client, &writer)

	posted := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(bao, pageOf(post), halogentest.NewMessageInput("Can I cut the cold-start numbers?")).AssertCreated())
	if posted.Message.IsOwn == nil || posted.Message.CanEdit == nil {
		t.Errorf("Bao's own message reads %+v", posted.Message)
	}
	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(bao, pageOf(post)).AssertOK())
	if thread.CanPost == nil || len(thread.Messages) != 1 || strings.TrimSpace(thread.Messages[0].BodyHTML) != "<p>Can I cut the cold-start numbers?</p>" {
		t.Errorf("the thread reads %+v", thread)
	}

	halogentest.Discussion(bao, pageOf(other)).AssertNotFound()
	halogentest.PostMessage(bao, pageOf(other), halogentest.NewMessageInput("Hello?")).AssertNotFound()
	halogentest.MentionCandidates(bao, pageOf(other), "").AssertNotFound()
}

func TestAMentionNotifiesOnlyThoseWhoMayReadThePostAndNamesTheOthers(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	colleague := tests.Hire(t, client.Context(), models.RoleContributor, "colleague@example.com")
	notifications := notificationtest.New(client)

	posted := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post),
		halogentest.NewMessageInput("@Minh, can I cut the intro? @Lan did it last week.").Mention(reviewer).Mention(*colleague)).AssertCreated())

	if len(posted.Unnotified) != 1 || posted.Unnotified[0] != schema.IntKey(colleague.ID) {
		t.Errorf("the message didn't notify %v", posted.Unnotified)
	}
	halogentest.AssertDiscussionNotifiedWhere(t, notifications, reviewer, func(n schema.Notification) bool {
		return strings.Contains(n.Title, post.Title)
	})
	halogentest.AssertDiscussionNotNotified(t, notifications, *colleague)
	halogentest.AssertDiscussionNotNotified(t, notifications, writer)
}

func TestAReplyNotifiesTheThreadAndWhomItMentions(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief := *tests.Staff(t, ctx, models.RoleAdmin)
	asked := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post), halogentest.NewMessageInput("Can I cut the benchmarks?")).AssertCreated())
	notifications := notificationtest.New(client)

	halogentest.PostMessage(tests.AsUser(client, &reviewer), pageOf(post),
		halogentest.NewMessageInput("Keep them. @Linh, shall we cut the intro instead?").ReplyTo(asked.Message.ID).Mention(chief)).AssertCreated()

	halogentest.AssertDiscussionNotified(t, notifications, writer)
	halogentest.AssertDiscussionNotified(t, notifications, chief)
	halogentest.AssertDiscussionNotNotified(t, notifications, reviewer)
}

func TestAReplyToAReplyJoinsItsThreadAndOneToADeletedMessageIsRefused(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	bao, minh := tests.AsUser(client, &writer), tests.AsUser(client, &reviewer)
	asked := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(bao, pageOf(post), halogentest.NewMessageInput("Can I cut the benchmarks?")).AssertCreated())
	answer := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(minh, pageOf(post), halogentest.NewMessageInput("Keep them.").ReplyTo(asked.Message.ID)).AssertCreated())

	again := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(bao, pageOf(post), halogentest.NewMessageInput("Even the cold starts?").ReplyTo(answer.Message.ID)).AssertCreated())
	if again.Message.ParentID == nil || *again.Message.ParentID != asked.Message.ID {
		t.Errorf("the reply to a reply joins %v, not the thread %s", again.Message.ParentID, asked.Message.ID)
	}

	bao.DeleteJSON(pageOf(post) + "/discussion/" + asked.Message.ID).AssertNoContent()
	halogentest.PostMessage(minh, pageOf(post), halogentest.NewMessageInput("Too late?").ReplyTo(asked.Message.ID)).AssertUnprocessable()
	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(minh, pageOf(post)).AssertOK())
	if first := thread.Messages[0]; first.Deleted == nil || first.BodyHTML != "" || first.Body != nil {
		t.Errorf("the deleted question reads %+v", first)
	}
}

func TestAMessageIsItsAuthorsToEditAndAnEditNotifiesOnlyTheMentionsItAdds(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief := *tests.Staff(t, ctx, models.RoleAdmin)
	bao := tests.AsUser(client, &writer)
	asked := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(bao, pageOf(post), halogentest.NewMessageInput("@Minh, can I cut it?").Mention(reviewer)).AssertCreated())
	notifications := notificationtest.New(client)

	edited := halogentest.ReadDiscussionPosted(t, bao.PatchJSON(pageOf(post)+"/discussion/"+asked.Message.ID, map[string]any{
		"body":     "@Minh, @Linh, can I cut the intro?",
		"mentions": []any{reviewer.ID, chief.ID},
	}).AssertOK())

	if edited.Message.EditedAt == nil || edited.Message.Body == nil || *edited.Message.Body != "@Minh, @Linh, can I cut the intro?" {
		t.Errorf("the edited message reads %+v", edited.Message)
	}
	halogentest.AssertDiscussionNotified(t, notifications, chief)
	halogentest.AssertDiscussionNotNotified(t, notifications, reviewer)
	tests.AsUser(client, &reviewer).PatchJSON(pageOf(post)+"/discussion/"+asked.Message.ID, map[string]any{"body": "Mine now"}).AssertForbidden()
	tests.AsUser(client, &reviewer).DeleteJSON(pageOf(post) + "/discussion/" + asked.Message.ID).AssertForbidden()
}

func TestEachReaderOpensThePostFromTheNotificationThroughThePageTheyReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief := *tests.Staff(t, ctx, models.RoleAdmin)
	notifications := notificationtest.New(client)
	halogentest.PostMessage(tests.AsUser(client, &reviewer), pageOf(post),
		halogentest.NewMessageInput("@Bao, @Linh: the benchmarks stay.").Mention(writer).Mention(chief)).AssertCreated()
	for _, reader := range []*models.User{&writer, &chief} {
		if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, reader); err != nil {
			t.Fatal(err)
		}
	}

	// Bao, a contributor, reaches his post through its edit page alone, and
	// the editor-in-chief through its View page.
	for reader, page := range map[*models.User]string{&writer: pageOf(post) + "/edit", &chief: pageOf(post)} {
		stored := delivered(t, ctx, *reader)
		if len(stored) != 1 || len(stored[0].Actions) == 0 || stored[0].Actions[0].URL == nil || !strings.HasSuffix(*stored[0].Actions[0].URL, page) {
			t.Errorf("%s's notification is %+v, not a link to %s", reader.Name, stored, page)
		}
		tests.AsUser(client, reader).Get(page).AssertOK()
	}
}

func TestAMentionRechecksMembershipBeforeDelivery(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	notifications, emails := notificationtest.New(client), mailtest.New(client)
	halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post),
		halogentest.NewMessageInput("Can you check the benchmarks?").Mention(reviewer)).AssertCreated()
	halogentest.AssertDiscussionNotified(t, notifications, reviewer)

	if removed, err := model.DetachFrom(ctx, &reviewer, "publications", post.PublicationID); err != nil || removed != 1 {
		t.Fatalf("removed %d memberships: %v", removed, err)
	}
	if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, &reviewer); err != nil {
		t.Fatal(err)
	}
	if stored := delivered(t, ctx, reviewer); len(stored) != 0 {
		t.Errorf("the former member got %+v", stored)
	}
	halogentest.AssertDiscussionNotMailed(t, emails, &reviewer)
}

func TestPruneDropsOnlyTheThreadOfTheMissingPost(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	_, reviewer, gone := inReview(t, ctx)
	kept := unpublishedPostOfAnother(t, ctx, models.RoleContributor)
	editor := tests.AsUser(client, &reviewer)
	post := func(record models.Post, body string) string {
		t.Helper()
		response := halogentest.PostMessage(editor, pageOf(record), halogentest.NewMessageInput(body)).AssertCreated()
		return halogentest.ReadDiscussionPosted(t, response).Message.ID
	}
	first := post(gone, "Can we cut the intro?")
	second := post(gone, "Keep the benchmarks.")
	other := post(kept, "Ready for publication.")
	if _, err := db.Table("posts").WhereEq("id", gone.ID).Delete(ctx); err != nil {
		t.Fatal(err)
	}
	const messages = "halogen_discussion_messages"
	client.AssertDatabaseHas(messages, db.Values{"id": first})
	client.AssertDatabaseHas(messages, db.Values{"id": second})

	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseMissing(messages, db.Values{"id": first})
	client.AssertDatabaseMissing(messages, db.Values{"id": second})
	client.AssertDatabaseHas(messages, db.Values{"id": other})
}

func TestAQueuedNotificationToSomeoneWhoLostThePostIsDropped(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief := *tests.Staff(t, ctx, models.RoleAdmin)
	notifications := notificationtest.New(client)
	halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post),
		halogentest.NewMessageInput("Can you both check the table?").Mention(reviewer).Mention(chief)).AssertCreated()

	// The reviewer leaves the desk and freelances before the queue delivers:
	// he no longer reads the post.
	demote(t, ctx, reviewer)
	for _, reader := range []*models.User{&reviewer, &chief} {
		if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, reader); err != nil {
			t.Fatal(err)
		}
	}

	if stored := delivered(t, ctx, reviewer); len(stored) != 0 {
		t.Errorf("the reader who lost the post got %+v", stored)
	}
	if stored := delivered(t, ctx, chief); len(stored) != 1 {
		t.Errorf("the editor-in-chief got %+v", stored)
	}
}

func TestTheEditorsWhomAContributorAsksGetAnEmailToo(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief := *tests.Staff(t, ctx, models.RoleAdmin)
	notifications := notificationtest.New(client)
	emails := mailtest.New(client)
	asked := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post),
		halogentest.NewMessageInput("Can I cut the benchmarks?").Mention(reviewer).Mention(chief)).AssertCreated())

	// The reviewer leaves the desk before the queue delivers, so only the
	// editor-in-chief is mailed, with the link to the post's page that she
	// opens.
	demote(t, ctx, reviewer)
	for _, reader := range []*models.User{&reviewer, &chief} {
		if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, reader); err != nil {
			t.Fatal(err)
		}
	}
	halogentest.AssertDiscussionMailed(t, emails, &chief)
	halogentest.AssertDiscussionNotMailed(t, emails, &reviewer)
	emails.AssertSent(func(email halogen.DiscussionEmail, _ *mail.Email) bool {
		return strings.Contains(email.Title, post.Title) && strings.HasSuffix(email.URL, pageOf(post))
	})

	// A reply rings the writer's bell but mails nobody.
	halogentest.PostMessage(tests.AsUser(client, &chief), pageOf(post), halogentest.NewMessageInput("Keep them.").ReplyTo(asked.Message.ID)).AssertCreated()
	if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, &writer); err != nil {
		t.Fatal(err)
	}
	halogentest.AssertDiscussionNotMailed(t, emails, &writer)
	if stored := delivered(t, ctx, writer); len(stored) != 1 {
		t.Errorf("the writer's bell holds %+v", stored)
	}
}

func TestEachReaderHearsOfAMessageInTheirOwnLanguage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief, colleague := *tests.Staff(t, ctx, models.RoleAdmin), *tests.Hire(t, ctx, models.RoleAdmin, "chief@example.test")
	asked := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post), halogentest.NewMessageInput("Can I cut the benchmarks?")).AssertCreated())

	// The editor-in-chief reads English, and answers two readers of Vietnamese and one of English.
	notifications, emails := notificationtest.New(client), mailtest.New(client)
	halogentest.PostMessage(tests.AsUser(client, &chief), pageOf(post),
		halogentest.NewMessageInput("Keep them.").ReplyTo(asked.Message.ID).Mention(reviewer).Mention(colleague)).AssertCreated()
	for _, reader := range []struct {
		user          models.User
		title, action string
	}{
		{writer, "đã trả lời trong " + post.Title, "Mở"},
		{reviewer, "đã nhắc tới bạn trong " + post.Title, "Mở"},
		{colleague, "mentioned you in " + post.Title, "Open"},
	} {
		if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, &reader.user); err != nil {
			t.Fatal(err)
		}
		stored := delivered(t, ctx, reader.user)
		if len(stored) != 1 || !strings.HasSuffix(stored[0].Title, reader.title) || stored[0].Actions[0].Label != reader.action {
			t.Errorf("%s reads %+v", reader.user.Name, stored)
		}
	}

	for _, mailed := range []struct {
		user          models.User
		title, reason string
	}{
		{reviewer, "đã nhắc tới bạn trong", "Bạn nhận email này vì"},
		{colleague, "mentioned you in", "You get this email because"},
	} {
		emails.AssertSent(func(_ halogen.DiscussionEmail, email *mail.Email) bool {
			return email.HasTo(mailed.user.Email) && strings.Contains(email.Subject, mailed.title) && strings.Contains(email.HTML, mailed.reason)
		})
	}
}

func TestAnEmailWaitingOnTheQueueToSomeoneWhoLostThePostIsDropped(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	chief := *tests.Staff(t, ctx, models.RoleAdmin)
	notifications := notificationtest.New(client)
	emails := mailtest.New(client)
	queued := queuetest.New(client, queuetest.Only(halogen.SendDiscussionEmail[models.User]{}))
	halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post),
		halogentest.NewMessageInput("Can I cut the benchmarks?").Mention(reviewer).Mention(chief)).AssertCreated()
	for _, reader := range []*models.User{&reviewer, &chief} {
		if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, reader); err != nil {
			t.Fatal(err)
		}
	}
	waiting := queued.Pushed[halogen.SendDiscussionEmail[models.User]]()
	if len(waiting) != 2 {
		t.Fatalf("%d of the editors' emails wait on the queue", len(waiting))
	}

	// The reviewer leaves the desk after his bell rang but before the queue
	// sends his email.
	demote(t, ctx, reviewer)
	for _, email := range waiting {
		if err := email.Job.Handle(ctx); err != nil {
			t.Fatal(err)
		}
	}
	halogentest.AssertDiscussionMailed(t, emails, &chief)
	halogentest.AssertDiscussionNotMailed(t, emails, &reviewer)
}

func TestAMessagesMarkdownRunsNoScriptAndDropsAJavaScriptLink(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)

	posted := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post),
		halogentest.NewMessageInput("<script>alert(1)</script>\n\nSee [the draft](javascript:alert(1)) before Friday.")).AssertCreated())

	html := posted.Message.BodyHTML
	if strings.Contains(html, "<script") || !strings.Contains(html, "&lt;script&gt;") {
		t.Errorf("the tag doesn't show as text: %s", html)
	}
	if strings.Contains(html, `href="javascript:`) || !strings.Contains(html, "the draft") || !strings.Contains(html, "before Friday") {
		t.Errorf("the link isn't dropped with its text kept: %s", html)
	}
}

func TestAMessageTellsThePostsOtherBrowsersByItsIDAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)
	broadcasts := broadcasttest.New(client)

	halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post), halogentest.NewMessageInput("Ready for another look.")).AssertCreated()

	halogentest.AssertDiscussionBroadcast(t, broadcasts, "posts", post.ID)
}

func TestThePostsPagesShowItsDiscussionToItsReadersAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)

	edit := tests.AsUser(client, &writer).Get(pageOf(post) + "/edit").AssertOK()
	if url := edit.Prop[string]("discussion.url"); !strings.HasSuffix(url, pageOf(post)+"/discussion") {
		t.Errorf("the edit page's discussion answers at %s", url)
	}
	edit.AssertProp("discussion.canPost", true).AssertProp("discussion.pollingInterval", float64(10))
	viewer := *tests.Staff(t, ctx, models.RoleViewer)
	tests.AsUser(client, &viewer).Get(pageOf(post)).AssertOK().AssertPropMissing("discussion.canPost")
}

func TestTheEditorsPlanAnIssueInItsThread(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	issue, err := model.Query[models.Issue]().WhereEq("publication_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor := *tests.Staff(t, ctx, models.RoleEditor)
	page := "/admin/forge/issues/" + strconv.FormatInt(issue.ID, 10)

	halogentest.PostMessage(tests.AsUser(client, &editor), page, halogentest.NewMessageInput("Lead with the WebAssembly piece?")).AssertCreated()
	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(tests.AsUser(client, &editor), page).AssertOK())
	if last := thread.Messages[len(thread.Messages)-1]; last.IsOwn == nil {
		t.Errorf("the planning thread ends with %+v", last)
	}
}

func TestAReplyLeavesOutWhoMutedTheThreadAndAMentionStillTellsThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	asked := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post), halogentest.NewMessageInput("Can I cut the benchmarks?")).AssertCreated())
	if muted := asked.Message.IsMuted; muted == nil || *muted {
		t.Errorf("a thread starts muted: %v", muted)
	}
	notifications := notificationtest.New(client)
	mute := pageOf(post) + "/discussion/" + asked.Message.ID + "/mute"
	rows := func() int {
		count, err := db.Table("halogen_discussion_mutes").Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return count
	}

	for range 2 {
		tests.AsUser(client, &writer).PostJSON(mute, nil).AssertNoContent()
	}
	if rows() != 1 {
		t.Errorf("muting twice kept %d rows", rows())
	}
	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(tests.AsUser(client, &writer), pageOf(post)))
	if muted := thread.Messages[0].IsMuted; muted == nil || !*muted {
		t.Errorf("the thread reads as %v", muted)
	}

	reply := halogentest.ReadDiscussionPosted(t, halogentest.PostMessage(tests.AsUser(client, &reviewer), pageOf(post), halogentest.NewMessageInput("Keep them.").ReplyTo(asked.Message.ID)).AssertCreated())
	halogentest.AssertDiscussionNotNotified(t, notifications, writer)
	if reply.Message.IsMuted != nil {
		t.Errorf("a reply has a mute of its own: %v", *reply.Message.IsMuted)
	}
	tests.AsUser(client, &writer).PostJSON(pageOf(post)+"/discussion/"+reply.Message.ID+"/mute", nil).AssertNotFound()

	halogentest.PostMessage(tests.AsUser(client, &reviewer), pageOf(post),
		halogentest.NewMessageInput("@Bao, one more thing.").ReplyTo(asked.Message.ID).Mention(writer)).AssertCreated()
	halogentest.AssertDiscussionNotified(t, notifications, writer)

	tests.AsUser(client, &writer).DeleteJSON(mute, nil).AssertNoContent()
	if rows() != 0 {
		t.Errorf("the mute stays after it's taken back: %d rows", rows())
	}
}

func TestWhoTurnedTheEmailsOffStillFindsTheMentionInTheBell(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, reviewer, post := inReview(t, ctx)
	tests.AsUser(client, &reviewer).PutJSON("/admin/forge/profile/discussion-mail", map[string]any{"enabled": false})
	tests.AsUser(client, &reviewer).Get("/admin/forge/profile").AssertOK().AssertInertia("Halogen/Pages/Show").AssertProp("discussionMail.enabled", false)
	notifications := notificationtest.New(client)
	emails := mailtest.New(client)

	halogentest.PostMessage(tests.AsUser(client, &writer), pageOf(post), halogentest.NewMessageInput("@Reviewer, can I cut the intro?").Mention(reviewer)).AssertCreated()
	if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, &reviewer); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertDiscussionNotMailed(t, emails, &reviewer)
	if stored := delivered(t, ctx, reviewer); len(stored) != 1 {
		t.Errorf("the reviewer's bell holds %+v", stored)
	}
}
