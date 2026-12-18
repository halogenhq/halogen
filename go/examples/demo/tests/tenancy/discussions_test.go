package tenancy

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/notificationtest"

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
	for id, access := range map[string]func() auth.Ability[models.User]{"newsroom": policies.Admin.ViewPanel, "studio": editors} {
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
