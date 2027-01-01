// Package audience tests the audience desk of The Forge in Go: an issue's
// sections, each block with its own form, the sponsor's logo, its test send,
// and the lock on an issue's form once it has gone out.
package audience

import (
	"context"
	"errors"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A race: the lock's check on the issue as the save first read it sends the issue, since a test runs on one connection.
// The save reads the issue again, locked, inside its transaction, and checks the lock again there.
func contested() *halogen.Panel[models.User] {
	everyone := func(context.Context, *models.User) error { return nil }
	all := func() auth.Ability[models.User] { return everyone }
	each := func(*models.Issue) auth.Ability[models.User] { return everyone }

	return halogen.NewPanel("desk", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(halogen.For[models.User]().NewResource[models.Issue]().
			Slug("contested-issues").
			TenantOwnershipRelationship(func(i *models.Issue) *int64 { return &i.PublicationID }).
			Policy(halogen.Policy[models.Issue, models.User]{ViewAny: all, Create: all, Update: each, Delete: each}).
			FormLockedFunc(func(ctx context.Context, issue *models.Issue) (string, error) {
				sending := *issue
				if err := model.Update(ctx, &sending, db.Values{"status": models.IssueStatusSent}); err != nil {
					return "", err
				}
				if issue.Status == models.IssueStatusSent {
					return "Số bản tin này đã được gửi, nên không thể thay đổi", nil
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
	writer := tests.As(t, client, models.RoleEditor)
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
		AssertProp("resource.form.components.0.heading", "Số bản tin này đã được gửi, nên không thể thay đổi").
		AssertProp("resource.form.components.0.status", "warning").
		AssertProp("resource.form.locked", true)
	halogentest.ReadFormPage(t, writer.Get(edit+"/edit").AssertOK()).
		AssertFormFieldReadOnly("subject").
		AssertFormFieldReadOnly("send_at")

	// A save forced through all the same meets the lock, which the page then
	// shows as a toast.
	writer.WithoutRedirects().From(edit+"/edit").
		WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"subject": "Changed", "status": "draft", "track_opens": false}).
		AssertRedirect(edit + "/edit")
	halogentest.AssertNotified(t, writer.Get(edit+"/edit"), schema.StatusDanger, "Số bản tin này đã được gửi, nên không thể thay đổi")
	if issue := client.Find[models.Issue](sent.ID); issue.Subject != "Sent" {
		t.Errorf("the sent issue is %q", issue.Subject)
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
	editor := tests.As(t, client, models.RoleEditor)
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
		WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"subject": "Changed"}).
		AssertFlash("toasts.0.title", "Số bản tin này đã được gửi, nên không thể thay đổi")
	issue := client.Find[models.Issue](draft.ID)
	if issue.Subject != "Draft" || issue.Status != models.IssueStatusSent {
		t.Errorf("the raced save left the issue %q and %s, not the draft's subject, sent", issue.Subject, issue.Status)
	}
}

// An editor reads an issue as its readers will in their own inbox, its note
// greeting them by their first name. An issue without a section has nothing
// to send, and the writers, who read the newsletter, send no tests.
// It runs in no transaction, so it locks no row.
func TestATestSendMailsTheIssueToTheEditor(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(ctx context.Context, query db.ExecutedQuery) {
			if strings.Contains(query.SQL, "for update") && !db.InTransaction(ctx) {
				t.Errorf("a lock that ends with its statement: %s", query.SQL)
			}
		}
	}))
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	greeting := `<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span>, the release is here.</p>`
	empty := models.Issue{PublicationID: forge.ID, Number: 101, Subject: "Empty"}
	ready := models.Issue{
		PublicationID: forge.ID,
		Number:        102,
		Subject:       "{{ first_name }}, Rust 1.92 lands",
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
	const issues = "/admin/forge/issues"
	view := issues + "/" + strconv.FormatInt(ready.ID, 10)
	editor := tests.Staff(t, ctx, models.RoleEditor)
	minh := tests.As(t, client, models.RoleEditor)
	sent := mailtest.New(client)

	halogentest.ReadList(t, minh.Get(issues).AssertOK().
		AssertProp("resource.table.recordActions.0.name", "send-test-issue")).
		AssertRecordActionEnabled(ready.ID, "send-test-issue").
		AssertRecordActionDisabled(empty.ID, "send-test-issue", "")
	minh.Get(view).AssertOK().
		AssertProp("headerActions.0.name", "send-test-issue").
		AssertProp("headerActions.1.name", "send-issue")

	halogentest.CallAction(minh, issues+"/"+strconv.FormatInt(empty.ID, 10), "send-test-issue", nil).AssertForbidden()
	sent.AssertNothingSent()

	halogentest.CallAction(minh.From(view), view, "send-test-issue", nil).
		AssertRedirect(view).
		AssertFlash("toasts.0.title", "Đã gửi bản thử đến "+editor.Email).
		AssertFlash("toasts.0.status", "success")
	// The subject and the note greet the editor, as they will greet each
	// reader.
	firstName := strings.Fields(editor.Name)[0]
	sent.AssertSent(func(_ admin.IssueEmail, email *mail.Email) bool {
		return email.HasTo(editor.Email) && email.Subject == "[Thử] "+firstName+", Rust 1.92 lands" &&
			strings.Contains(email.HTML, "<p>Hi "+firstName+", the release is here.</p>") &&
			strings.Contains(email.HTML, "<h2>This week</h2>") &&
			strings.Contains(email.Text, "Rust 1.92")
	})

	author := tests.As(t, client, models.RoleAuthor)
	halogentest.ReadList(t, author.Get(issues).AssertOK()).AssertRecordActionHidden(ready.ID, "send-test-issue")
	halogentest.CallAction(author, view, "send-test-issue", nil).AssertForbidden()
	sent.AssertSentTimes[admin.IssueEmail](1)
}

func TestTheEditorPicksTheLeadArticleFromThePostsTable(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		t.Skip("InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits")
	}
	forge := tests.Forge(t, ctx)
	editor := tests.Staff(t, ctx, models.RoleEditor)
	published := time.Now().Add(-time.Hour).UTC()
	post := models.Post{
		PublicationID: forge.ID, UserID: editor.ID, Title: "Ownership, by the numbers", Slug: "ownership-by-the-numbers",
		Visibility: models.VisibilityPublic, Published: true, PublishedAt: &published,
	}
	issue := models.Issue{PublicationID: forge.ID, Number: 104, Subject: "This week", Sections: db.NewJSON([]models.IssueSection{
		{Type: models.IssueSectionHeading, Data: map[string]any{"content": "More"}},
	})}
	if err := errors.Join(model.Create(ctx, &post), model.Create(ctx, &issue)); err != nil {
		t.Fatal(err)
	}
	minh := tests.As(t, client, models.RoleEditor)

	// The lead's record select opens the posts' table while its type is a
	// post, and no table for a meetup.
	form := minh.Get("/admin/forge/issues/" + strconv.FormatInt(issue.ID, 10) + "/edit").AssertOK().Prop[any]("resource.form")
	lead, ok := componentNamed(form, "lead_id")
	if !ok || !reflect.DeepEqual(lead["typeModals"], map[string]any{"post": map[string]any{"tableSelect": true}}) {
		t.Errorf("the lead's record select is %v", lead)
	}
	table := minh.GetJSON("/admin/forge/issues/fields/lead_id/table?parent=post&search=Ownership").AssertOK().JSON[struct {
		Resource struct {
			Slug string `json:"slug"`
		} `json:"resource"`
		Options []map[string]string `json:"options"`
	}]()
	if table.Resource.Slug != "posts" || len(table.Options) != 1 || table.Options[0]["value"] != strconv.FormatInt(post.ID, 10) {
		t.Errorf("the posts' table is %+v", table)
	}
	minh.GetJSON("/admin/forge/issues/fields/lead_id/table?parent=meetup").AssertForbidden()
}

// componentNamed is the component of form named name, wherever its layouts hold it.
func componentNamed(form any, name string) (map[string]any, bool) {
	switch value := form.(type) {
	case map[string]any:
		if value["name"] == name {
			return value, true
		}
		for _, child := range value {
			if found, ok := componentNamed(child, name); ok {
				return found, true
			}
		}
	case []any:
		for _, child := range value {
			if found, ok := componentNamed(child, name); ok {
				return found, true
			}
		}
	}

	return nil, false
}

func TestAnIssueOpensItsEmailWithWhatItLeadsWith(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	editor := tests.Staff(t, ctx, models.RoleEditor)
	published := time.Now().Add(-time.Hour).UTC()
	post := models.Post{
		PublicationID: forge.ID, UserID: editor.ID, Title: "Rust 1.92 in depth", Slug: "rust-192-in-depth", Excerpt: new("What changed, and why."),
		Visibility: models.VisibilityPublic, Published: true, PublishedAt: &published,
	}
	starts := time.Date(2027, time.March, 11, 11, 30, 0, 0, time.UTC)
	meetup := models.Meetup{Title: "Wasm night", StartsAt: starts}
	cancelled := models.Meetup{Title: "Wasm brunch", StartsAt: starts, CancelledAt: &published}
	if err := errors.Join(model.Create(ctx, &post), model.Create(ctx, &meetup), model.Create(ctx, &cancelled)); err != nil {
		t.Fatal(err)
	}
	issue := models.Issue{PublicationID: forge.ID, Number: 103, Subject: "This week", Sections: db.NewJSON([]models.IssueSection{
		{Type: models.IssueSectionHeading, Data: map[string]any{"content": "More"}},
	})}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}
	minh := tests.As(t, client, models.RoleEditor)
	view := "/admin/forge/issues/" + strconv.FormatInt(issue.ID, 10)
	save := func(kind string, id int64) *webtest.Response {
		return minh.From(view+"/edit").WithHeader("If-Match", "*").PatchJSON(view, map[string]any{
			"subject": "This week", "status": "draft", "track_opens": false, "lead_type": kind, "lead_id": id,
		})
	}

	// A meetup that was called off leads nothing.
	minh.GetJSON("/admin/forge/issues/fields/lead_id/options?parent=meetup&search=Wasm").AssertOK().AssertExactJSON([]map[string]any{
		{"value": strconv.FormatInt(meetup.ID, 10), "label": "Wasm night", "description": "Thursday 11 March 2027, 18:30"},
	})
	save("meetup", cancelled.ID).AssertUnprocessable().AssertInvalidMessage("lead_id", "Mở đầu đã chọn không hợp lệ.")

	sent := mailtest.New(client)
	for _, lead := range []struct {
		kind string
		id   int64
		want []string
	}{
		{"meetup", meetup.ID, []string{"<h2>Wasm night</h2>", "Thursday 11 March 2027, 18:30"}},
		{"post", post.ID, []string{`/read/forge/rust-192-in-depth">Rust 1.92 in depth</a></h2>`, "What changed, and why."}},
	} {
		save(lead.kind, lead.id)
		halogentest.CallAction(minh.From(view), view, "send-test-issue", nil).AssertRedirect(view)
		sent.AssertSent(func(_ admin.IssueEmail, email *mail.Email) bool {
			return !slices.ContainsFunc(lead.want, func(want string) bool { return !strings.Contains(email.HTML, want) })
		})
	}
}

func TestThePreheaderKeepsALineInEachLanguageAndTheDeskFindsWhatWaitsForOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	editor := tests.As(t, client, models.RoleEditor)
	lines := func(lines map[string]any) *db.JSON[any] { return new(db.NewJSON[any](lines)) }
	draft := models.Issue{
		PublicationID: forge.ID, Number: 901, Subject: "Admin panels, type-safe", Status: models.IssueStatusDraft,
		Preheader: lines(map[string]any{"en": "Watch the stream again", "vi": "Xem lại buổi phát trực tiếp", "fr": "Revoir le direct"}),
	}
	translated := models.Issue{
		PublicationID: forge.ID, Number: 902, Subject: "WebAssembly beyond the browser", Status: models.IssueStatusDraft,
		Preheader: lines(map[string]any{"en": "Next week in Hanoi", "vi": "Tuần sau tại Hà Nội"}),
	}
	for _, issue := range []*models.Issue{&draft, &translated} {
		if err := model.Create(ctx, issue); err != nil {
			t.Fatal(err)
		}
	}

	// A blank Vietnamese line is removed, and a language that the panel
	// doesn't offer keeps its line.
	edit := "/admin/forge/issues/" + strconv.FormatInt(draft.ID, 10)
	editor.WithoutRedirects().From(edit+"/edit").WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{
		"subject": "Admin panels, type-safe", "status": "draft", "track_opens": false,
		"preheader": map[string]any{"en": "Watch the stream again", "vi": " "},
	}).AssertRedirect(edit + "/edit")
	want := map[string]any{"en": "Watch the stream again", "fr": "Revoir le direct"}
	if saved := client.Find[models.Issue](draft.ID); saved.Preheader == nil || !reflect.DeepEqual(saved.Preheader.V, want) {
		t.Errorf("the preheader is %+v", saved.Preheader)
	}

	keys := func(rows []map[string]any) []float64 {
		var found []float64
		for _, row := range rows {
			if id, _ := row["id"].(float64); id == float64(draft.ID) || id == float64(translated.ID) {
				found = append(found, id)
			}
		}
		return found
	}
	untranslated := editor.Get("/admin/forge/issues?per_page=100&filter%5Bpreheader%5D=vi").AssertOK().Prop[[]map[string]any]("records.data")
	if got := keys(untranslated); !slices.Equal(got, []float64{float64(draft.ID)}) {
		t.Errorf("the issues without a Vietnamese preheader are %v", got)
	}
}

func TestUnscheduledIssuesLeadTheListEitherWay(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	editor := tests.As(t, client, models.RoleEditor)
	monday := time.Date(2027, time.March, 8, 1, 0, 0, 0, time.UTC)
	for _, issue := range []models.Issue{
		{PublicationID: forge.ID, Number: 901, Subject: "Unscheduled", Status: models.IssueStatusDraft},
		{PublicationID: forge.ID, Number: 902, Subject: "Early", Status: models.IssueStatusScheduled, SendAt: &monday},
		{PublicationID: forge.ID, Number: 903, Subject: "Late", Status: models.IssueStatusScheduled, SendAt: new(monday.AddDate(0, 0, 7))},
	} {
		if err := model.Create(ctx, &issue); err != nil {
			t.Fatal(err)
		}
	}
	order := func(sort string) []string {
		var subjects []string
		for _, row := range editor.Get("/admin/forge/issues?per_page=100&sort=" + sort).AssertOK().Prop[[]map[string]any]("records.data") {
			if subject, _ := row["subject"].(string); slices.Contains([]string{"Unscheduled", "Early", "Late"}, subject) {
				subjects = append(subjects, subject)
			}
		}
		return subjects
	}

	if got := order("send_at"); !slices.Equal(got, []string{"Unscheduled", "Early", "Late"}) {
		t.Errorf("sorted by their send time, the issues read %q", got)
	}
	if got := order("-send_at"); !slices.Equal(got, []string{"Unscheduled", "Late", "Early"}) {
		t.Errorf("sorted by their send time descending, the issues read %q", got)
	}
}

func TestIssuesAreCreatedOneAtATime(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleEditor).Get("/admin/forge/issues").AssertOK().
		AssertPropMissing("resource.table.createAnother").
		AssertProp("query.sort.0.name", "number").
		AssertProp("query.sort.0.descending", true)
}
