package tenancy

import (
	"context"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A page's discussion under two titles and on two fixture panels, /newsroom
// and /studio, which the editors alone open. The magazine discusses its posts
// and issues, and no page.

type board struct {
	Note string `json:"note"`
}

func withBoards(_ testing.TB, options *laravel.Options) {
	renderer := halogentest.NewFixtureRenderer()
	editors := func() auth.Ability[models.User] {
		return func(_ context.Context, user *models.User) error { return auth.Allow(user.Role.CanEdit()) }
	}
	options.Packages = append(options.Packages, renderer)
	for id, access := range map[string]func() auth.Ability[models.User]{"newsroom": policies.ViewPanel, "studio": editors} {
		options.Packages = append(options.Packages, halogen.NewPanel(id, access).
			Renderer(renderer).
			Tenant[models.Publication]().
			DatabaseNotifications(admin.Notifications).
			Discussions(admin.Discussions).
			Pages(halogen.NewPage[board]("Board", access).
				Form(func(b *board) *form.Form { return form.New(form.NewTextInput(&b.Note)) }).
				Discussions()))
	}
}

func TestAPagesDiscussionIsOneThreadForEachTitle(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withBoards))
	editor := tests.As(t, client, models.RoleEditor)
	bodies := map[string]string{"/newsroom/forge/board": "The cover is late", "/newsroom/anvil/board": "Off to the printer"}
	for page, body := range bodies {
		halogentest.PostPageMessage(editor, page, halogentest.NewMessageInput(body)).AssertCreated()
	}

	for page, body := range bodies {
		response := halogentest.PageDiscussion(editor, page).AssertOK()
		if thread := halogentest.ReadDiscussionThread(t, response); len(thread.Messages) != 1 || !strings.Contains(response.Body, body) {
			t.Errorf("the thread of %s reads %+v", page, thread.Messages)
		}
	}
}

func TestEachPanelDeliversItsOwnDiscussionsNotificationsUnderTheTitle(t *testing.T) {
	for _, panel := range []string{"newsroom", "studio"} {
		client := tests.New(t, laraveltest.OptionFunc(withBoards))
		ctx := client.Context()
		notifications := notificationtest.New(client)
		reader := tests.Staff(t, ctx, models.RoleAdmin)
		page := "/" + panel + "/forge/board"

		halogentest.PostPageMessage(tests.As(t, client, models.RoleEditor), page, halogentest.NewMessageInput("Can you check the layout?").Mention(reader)).AssertCreated()
		if err := halogentest.DeliverDiscussionNotification(t, ctx, notifications, reader); err != nil {
			t.Fatal(err)
		}
		rows, err := db.Table("notifications").WhereEq("user_id", reader.ID).Pluck[db.JSON[schema.Notification]](ctx, "data")
		if err != nil {
			t.Fatal(err)
		}
		var urls []string
		for _, row := range rows {
			for _, action := range row.V.Actions {
				if action.URL != nil {
					urls = append(urls, *action.URL)
				}
			}
		}
		if len(urls) != 1 || !strings.HasSuffix(urls[0], page) {
			t.Errorf("the %s panel's notification leads to %v, not %s", panel, urls, page)
		}
	}
}

func TestAPanelNotifiesUnderItsOwnAccessRule(t *testing.T) {
	for panel, notified := range map[string]bool{"newsroom": true, "studio": false} {
		client := tests.New(t, laraveltest.OptionFunc(withBoards))
		notifications := notificationtest.New(client)
		writer := tests.Staff(t, client.Context(), models.RoleAuthor)

		halogentest.PostPageMessage(tests.As(t, client, models.RoleEditor), "/"+panel+"/forge/board", halogentest.NewMessageInput("Who has the proofs?").Mention(writer)).AssertCreated()
		if notified {
			halogentest.AssertDiscussionNotified(t, notifications, writer)
		} else {
			halogentest.AssertDiscussionNotNotified(t, notifications, writer)
		}
	}
}

// The queue's worker has no request: the job finds the title, the language of the asker and the provider of the panel,
// whose words the demo's script says, by itself.
func TestTheAssistantAnswersUnderTheTitleAndInTheLanguageOfItsQuestion(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// Minh reads Vietnamese.
	editor := tests.Staff(t, ctx, models.RoleEditor)
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post, err := model.Query[models.Post]().WhereEq("publication_id", anvil.ID).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	queued, notifications := queuetest.New(client, queuetest.Only(halogen.AnswerDiscussion[models.User]{})), notificationtest.New(client)
	minh := tests.AsUser(client, editor)
	page := "/admin/anvil/posts/" + strconv.FormatInt(post.ID, 10)
	halogentest.PostMessage(minh, strings.Replace(page, "anvil", "forge", 1), halogentest.NewMessageInput("@Assistant?").AsksAssistant()).AssertNotFound()
	halogentest.PostMessage(minh, page, halogentest.NewMessageInput("@Trợ lý Ở đây còn gì chưa xong?").AsksAssistant()).AssertCreated()
	halogentest.AssertAssistantAsked(t, queued, "posts", post.ID, editor)

	client.Attempt(queued.Pushed[halogen.AnswerDiscussion[models.User]]()[0].Job).AssertSucceeded()

	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(minh, page).AssertOK())
	answer := thread.Messages[1]
	if answer.Body == nil || *answer.Body != "Không có tin nhắn nào ở đây đang hỏi." || answer.Answer.Read == nil || !slices.Contains(answer.Answer.Read.Fields, "Tiêu đề") {
		t.Errorf("the answer reads %+v", answer)
	}
	halogentest.AssertDiscussionNotifiedWhere(t, notifications, *editor, func(n schema.Notification) bool {
		return strings.Contains(n.Title, "Trợ lý") && strings.HasSuffix(*n.Actions[0].URL, page)
	})
}
