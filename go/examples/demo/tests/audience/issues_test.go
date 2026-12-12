// Package audience tests the audience desk of The Forge in Go: an issue's
// sections, each block with its own form, the sponsor's logo, and the lock on
// an issue's form once it has gone out.
package audience

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// contested is a panel of a race: its issues' form locks once an issue is
// sent, and the lock's check on the issue as the save first read it sends
// the issue, as a send that races the save would, since a test runs on one
// connection. The save reads the issue again, locked, inside its
// transaction, and checks the lock again there.
func contested() *halogen.Panel[models.User] {
	everyone := func(context.Context, *models.User) error { return nil }
	all := func() auth.Ability[models.User] { return everyone }
	each := func(*models.Issue) auth.Ability[models.User] { return everyone }

	return halogen.NewPanel("desk", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(halogen.NewResource[models.Issue, models.User]().
			Slug("contested-issues").
			TenantOwnershipRelationship(func(i *models.Issue) *int64 { return &i.PublicationID }).
			Policy(halogen.Policy[models.Issue, models.User]{ViewAny: all, Create: all, Update: each, Delete: each}).
			FormLockedFunc(func(ctx context.Context, issue *models.Issue) (string, error) {
				sending := *issue
				if err := model.Update(ctx, &sending, db.Values{"status": models.IssueStatusSent}); err != nil {
					return "", err
				}
				if issue.Status == models.IssueStatusSent {
					return "This issue has been sent, so it can't change.", nil
				}
				return "", nil
			}).
			Form(func(i *models.Issue) *form.Form {
				return form.New(form.NewTextInput(&i.Subject).Required())
			}).
			Table(func(i *models.Issue) *table.Table {
				return table.New(table.NewTextColumn(&i.Subject))
			}))
}

func TestASentIssueChangesNoMore(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := editor(t, client)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	sent := models.Issue{PublicationID: forge.ID, Number: 100, Subject: "Sent", Status: models.IssueStatusSent}
	if err := model.Create(ctx, &sent); err != nil {
		t.Fatal(err)
	}
	edit := "/admin/forge/issues/" + strconv.FormatInt(sent.ID, 10)

	// The edit page shows the sent issue read-only, under the reason, and
	// offers no save to press, nor its shortcut.
	writer.Get(edit+"/edit").AssertOK().
		AssertProp("resource.form.components.0.component", "Callout").
		AssertProp("resource.form.components.0.heading", "This issue has been sent, so it can't change.").
		AssertProp("resource.form.components.0.status", "warning").
		AssertProp("resource.form.locked", true)
	halogentest.ReadFormPage(t, writer.Get(edit+"/edit").AssertOK()).
		AssertFormFieldReadOnly("subject").
		AssertFormFieldReadOnly("send_at")

	// A save forced through all the same meets the lock, which the page then
	// shows as a toast.
	writer.WithoutRedirects().From(edit+"/edit").
		PatchJSON(edit, map[string]any{"subject": "Changed", "status": "draft", "track_opens": false}).
		AssertRedirect(edit + "/edit")
	halogentest.AssertNotified(t, writer.Get(edit+"/edit"), schema.StatusDanger, "This issue has been sent, so it can't change.")
	if issue, err := model.Find[models.Issue](ctx, sent.ID); err != nil || issue.Subject != "Sent" {
		t.Errorf("the sent issue is %q (%v)", issue.Subject, err)
	}

	// A draft opens as it always does.
	draft := models.Issue{PublicationID: forge.ID, Number: 101, Subject: "Draft", Status: models.IssueStatusDraft}
	if err := model.Create(ctx, &draft); err != nil {
		t.Fatal(err)
	}
	writer.Get("/admin/forge/issues/"+strconv.FormatInt(draft.ID, 10)+"/edit").AssertOK().
		AssertProp("resource.form.components.0.component", "Wizard").
		AssertPropMissing("resource.form.locked")
}

func TestASaveChecksTheLockAgainOnceItHoldsTheIssue(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, contested())
	}))
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	draft := models.Issue{PublicationID: forge.ID, Number: 100, Subject: "Draft", Status: models.IssueStatusDraft}
	if err := model.Create(ctx, &draft); err != nil {
		t.Fatal(err)
	}

	edit := "/desk/forge/contested-issues/" + strconv.FormatInt(draft.ID, 10)
	editor.From(edit+"/edit").
		PatchJSON(edit, map[string]any{"subject": "Changed"}).
		AssertFlash("toasts.0.title", "This issue has been sent, so it can't change.")
	issue, err := model.Find[models.Issue](ctx, draft.ID)
	if err != nil {
		t.Fatal(err)
	}
	if issue.Subject != "Draft" || issue.Status != models.IssueStatusSent {
		t.Errorf("the raced save left the issue %q and %s, not the draft's subject, sent", issue.Subject, issue.Status)
	}
}
