package panel

import (
	"context"
	"strings"
	"testing"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/process"
	"go.laravel.com/processtest"

	"halogenhq.dev/halogen/schema"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

func TestADraftPublishedAsItsWriterClearsTheirDraftsStays(t *testing.T) {
	// The editor's change is committed, so it is undone once the client has
	// rolled back what it holds.
	cleanup := func() {}
	t.Cleanup(func() { cleanup() })
	client := tests.New(t)
	ctx := client.Context()
	if db.From(ctx).Dialect() == db.SQLite {
		t.Skip("each client's SQLite database is in memory, on one connection")
	}
	conn, err := db.Open(db.Config{URL: config.From(ctx).Database.URL}, bootstrap.Options().Drivers...)
	if err != nil {
		t.Fatal(err)
	}
	editor := conn.Context(context.Background())
	author := tests.Staff(t, ctx, models.RoleAuthor)
	draft, err := model.Query[models.Post]().WhereEq("publication_id", tests.Forge(t, ctx).ID).
		WhereEq("user_id", author.ID).WhereEq("published", false).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	row := func() *db.Query { return db.Table("posts").WhereEq("id", draft.ID) }
	cleanup = func() {
		if _, err := row().Update(editor, db.Values{"published": false}); err != nil {
			t.Error(err)
		}
		_ = conn.Close()
	}

	holds, published := make(chan struct{}), make(chan error, 1)
	go func() {
		published <- db.Transaction(editor, func(ctx context.Context) error {
			defer close(holds)
			if _, err := row().Update(ctx, db.Values{"published": true}); err != nil {
				return err
			}
			holds <- struct{}{}
			time.Sleep(500 * time.Millisecond)
			return nil
		})
	}()
	<-holds
	client.ActingAs(author).WithoutRedirects().From("/admin/forge").
		PostJSON("/admin/forge/user-menu/actions/clear-my-drafts", map[string]any{}).
		AssertRedirect("/admin/forge")
	if err := <-published; err != nil {
		t.Fatal(err)
	}

	if exists, err := model.Query[models.Post]().WhereEq("id", draft.ID).Exists(ctx); err != nil || !exists {
		t.Errorf("%s, published meanwhile, is gone: %v", draft.Title, err)
	}
	// MySQL's and MariaDB's transaction reads the draft as it was before the editor's, so the count leaves it out.
	if left, err := model.Query[models.Post]().WhereEq("publication_id", draft.PublicationID).
		Where("id", "!=", draft.ID).WhereEq("user_id", author.ID).WhereEq("published", false).Count(ctx); err != nil || left != 0 {
		t.Errorf("%d drafts are left: %v", left, err)
	}
}

func TestAnEditorKeepsNoDraftsToClear(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)

	menu := editor.Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
	for _, group := range menu.Groups {
		for _, item := range group {
			if item.Action != nil {
				t.Errorf("an editor's user menu offers %s", item.Action.Name)
			}
		}
	}
	editor.PostJSON("/admin/forge/user-menu/actions/clear-my-drafts", map[string]any{}).AssertForbidden()
	editor.PostJSON("/admin/forge/user-menu/actions/nope", map[string]any{}).AssertNotFound()
}

func TestTheUserMenuLinksWritersToTheContributorPortal(t *testing.T) {
	client := tests.New(t)

	for role, linked := range map[models.Role]bool{models.RoleAuthor: true, models.RoleContributor: true, models.RoleEditor: false, models.RoleModerator: false, models.RoleViewer: false} {
		menu := tests.As(t, client, role).Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu")
		// The label is in each member's language, so the link is found by where it leads.
		shown := false
		for _, group := range menu.Groups {
			for _, item := range group {
				if item.URL != nil && strings.HasSuffix(*item.URL, "/write") {
					shown = true
				}
			}
		}
		if shown != linked {
			t.Errorf("the %s's user menu links the portal: %t", role, shown)
		}
	}
}

func TestAVisitorPutsThePublicDemoBackToItsSeed(t *testing.T) {
	t.Setenv("DEMO_RESET_COMMAND", "/app/bin/reset-demo")
	client := tests.New(t)
	tests.Grant(t, client.Context(), "ResetDemo::authorize")
	processes := processtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)

	var reset *schema.MenuItem
	for _, group := range editor.Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu").Groups {
		for _, item := range group {
			if item.Action != nil && item.Action.Name == "reset-demo" {
				reset = &item
			}
		}
	}
	if reset == nil || reset.Label != "Đặt lại bản demo" || reset.Color != schema.ColorDanger {
		t.Fatalf("the user menu offers %+v", reset)
	}

	editor.WithoutRedirects().From("/admin/forge").
		PostJSON("/admin/forge/user-menu/actions/reset-demo", map[string]any{}).
		AssertRedirect("/admin")
	processes.AssertRanWhere(func(cmd *process.Command) bool {
		return cmd.String() == "/app/bin/reset-demo" && cmd.Timeout == 5*time.Minute
	})
}

func TestADeploymentWithoutAResetCommandOffersNoReset(t *testing.T) {
	client := tests.New(t)
	processes := processtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)

	for _, group := range editor.Get("/admin/forge").AssertOK().Prop[schema.UserMenu]("panel.userMenu").Groups {
		for _, item := range group {
			if item.Action != nil && item.Action.Name == "reset-demo" {
				t.Errorf("the user menu offers %s", item.Action.Name)
			}
		}
	}
	editor.From("/admin/forge").PostJSON("/admin/forge/user-menu/actions/reset-demo", map[string]any{}).AssertNotFound()
	processes.AssertNothingRan()
}
