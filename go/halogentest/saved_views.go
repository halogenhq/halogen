package halogentest

import (
	"encoding/json/v2"
	"net/http"
	"net/url"
	"slices"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// View is a view of a list that SaveView saves, as the list's Views menu
// sends it.
type View struct {
	// Name is the view's name.
	Name string
	// Query is the list's query string that the view keeps, such as
	// group=stage&filter[category]=4.
	Query string
	// Layout is how the view lays the table's columns out, or nil for none.
	Layout *schema.TableLayout
	// Shared shares the view with the team.
	Shared bool
	// IsDefault makes the view the user's default of the list.
	IsDefault bool
}

// SaveView saves view as one of the user's views of the list from browser,
// which goes back to the list.
func (r Resource) SaveView(t testing.TB, browser *webtest.Client, view View) *webtest.Response {
	t.Helper()

	return r.send(t, browser, http.MethodPost, r.url+"/saved-views", map[string]any{
		"name":      view.Name,
		"query":     view.Query,
		"layout":    view.Layout,
		"shared":    view.Shared,
		"isDefault": view.IsDefault,
	})
}

// UpdateView changes the user's view id from browser: each member of
// changes, of name, query, layout, shared and isDefault.
func (r Resource) UpdateView(t testing.TB, browser *webtest.Client, id string, changes map[string]any) *webtest.Response {
	t.Helper()

	return r.send(t, browser, http.MethodPatch, r.url+"/saved-views/"+url.PathEscape(id), changes)
}

// DeleteView deletes the user's view id from browser.
func (r Resource) DeleteView(t testing.TB, browser *webtest.Client, id string) *webtest.Response {
	t.Helper()
	response := browser.WithHeader("Accept", "application/json").Delete(r.url + "/saved-views/" + url.PathEscape(id))
	checkResponse(t, response)

	return response
}

// SavedViews returns the list's Views menu that response, a list page,
// shows: the user's views and those that others share, with whether the
// user may share theirs. It fails t for a list without a Views menu.
func SavedViews(t testing.TB, response *webtest.Response) schema.SavedViews {
	t.Helper()
	p := listPage(t, response)
	var views *schema.SavedViews
	if err := json.Unmarshal(p.Props["savedViews"], &views); err != nil || views == nil {
		t.Fatalf("expected the list to have a Views menu, but its savedViews is %s", p.Props["savedViews"])
	}

	return *views
}

// SavedView returns the view of the list's Views menu named name, which
// response, a list page, shows.
func SavedView(t testing.TB, response *webtest.Response, name string) schema.SavedView {
	t.Helper()
	views := SavedViews(t, response).Views
	i := slices.IndexFunc(views, func(view schema.SavedView) bool { return view.Name == name })
	if i < 0 {
		t.Fatalf("expected the Views menu to hold %q, but it holds %v", name, viewNames(views))
	}

	return views[i]
}

// AssertSavedViewMissing asserts that the list's Views menu, which
// response, a list page, shows, holds no view named name.
func AssertSavedViewMissing(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if views := SavedViews(t, response).Views; slices.ContainsFunc(views, func(view schema.SavedView) bool { return view.Name == name }) {
		t.Fatalf("expected the Views menu to leave out %q, but it holds %v", name, viewNames(views))
	}
}

// viewNames returns the names of views.
func viewNames(views []schema.SavedView) []string {
	names := make([]string, len(views))
	for i, view := range views {
		names[i] = view.Name
	}

	return names
}
