package halogen

import (
	"errors"
	"net/http"
	"net/http/httptest"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

func TestARunThatDidPartOfItsWorkShowsAWarningThatListsItsSteps(t *testing.T) {
	panel := &panel{}
	if problems := panel.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	ctx := langtest.Words{}.In(t, i18n.English)
	partial := &bind.Partial{
		Completed:  []bind.Step{{Label: i18n.LabelOf("Emailed the readers")}},
		Incomplete: []bind.Step{{Label: i18n.LabelOf("Posted to the partner feed"), Reason: i18n.LabelOf("The feed is down")}},
	}

	body := "Issue 12."
	toast := panel.toastOf(ctx, &bind.Result{Notification: &schema.Notification{Title: "Issue sent.", Body: &body, Status: schema.StatusSuccess}, Partial: partial}).Toast(t.Context())
	if toast.Title != "Issue sent." || toast.Status != schema.StatusWarning || toast.Body == nil ||
		*toast.Body != "Issue 12. Done: Emailed the readers. Not done: Posted to the partner feed (The feed is down)." {
		t.Errorf("the toast is %+v, %v", toast, toast.Body)
	}

	toast = panel.toastOf(ctx, &bind.Result{Partial: &bind.Partial{Incomplete: partial.Incomplete}}).Toast(t.Context())
	if toast.Title != "Done in part" || *toast.Body != "Not done: Posted to the partner feed (The feed is down)." {
		t.Errorf("the panel's toast is %+v, %v", toast, *toast.Body)
	}

	if panel.toastOf(ctx, &bind.Result{Notification: &schema.Notification{Title: "Published."}}) != nil {
		t.Error("a run that did all its work shows the panel's toast")
	}
}

func TestARunThatLeadsWhereThePanelDoesntLinkFails(t *testing.T) {
	panel := &panel{}
	r := web.NewRequest(httptest.NewRequest(http.MethodPost, "/admin/posts/5/actions/pay", nil))
	for _, result := range []*bind.Result{
		{Redirect: "javascript:alert(1)", Leads: bind.LeadsExternal},
		{Redirect: " javascript:alert(1)", Leads: bind.LeadsNewTab},
		{DataErr: errors.New("json: unsupported type: func()")},
	} {
		if res := panel.respond(r, result); res.Status != http.StatusInternalServerError {
			t.Errorf("a run that leads to %q answers %d", result.Redirect, res.Status)
		}
	}
}

func TestARedirectToTheListKeepsTheQueryOfTheListItCameFrom(t *testing.T) {
	const list = "http://localhost/admin/posts"
	for referer, want := range map[string]string{
		"http://localhost/admin/posts?page=2":           list + "?page=2",
		"https://app.test/admin/posts?search=a#top":     list + "?search=a",
		"/admin/posts?tab=pending&search=a":             list + "?tab=pending&search=a",
		"http://localhost/admin/posts?search=a&edit=12": list + "?search=a",
		"http://localhost/admin/posts?create=1":         list,
		"http://localhost/admin/posts":                  list,
		"http://localhost/admin/posts?":                 list,
		"http://localhost/admin/posts/1/edit?tab=2":     list,
		"http://localhost/admin/posts-archive?page=2":   list,
		"http://localhost?admin/posts":                  list,
		"":                                              list,
	} {
		if got := keepListQuery(list, referer); got != want {
			t.Errorf("a run from %q leads to %q, want %q", referer, got, want)
		}
	}
	if got := keepListQuery(list+"?tab=mine", "/admin/posts?page=2"); got != list+"?tab=mine" {
		t.Errorf("a run that leads to a query of its own leads to %q", got)
	}
}
