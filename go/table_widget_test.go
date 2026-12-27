package halogen

import (
	"context"
	"encoding/json/jsontext"
	"maps"
	"net/http"
	"net/http/httptest"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// rawQuery is the table widget's own query string, on the panel's home.
func widgetRequest(rawQuery string) *web.Request {
	request := web.NewRequest(httptest.NewRequest(http.MethodGet, "/admin?"+rawQuery, nil))

	return request.WithContext(auth.WithUser(request.Context(), &storyUser{ID: 1}))
}

func TestATableWidgetOfAModelThatThePanelHasNoResourceOfIsNotFound(t *testing.T) {
	panel := &panel{id: "admin"}

	_, err := panel.tableData(widgetRequest(""), reflect.TypeFor[story](), bind.TableDefaults{})
	if status := web.StatusOf(err); status != http.StatusNotFound {
		t.Errorf("the table widget fails with %d (%v), not 404", status, err)
	}
}

func TestATableWidgetIsForbiddenToAUserWhomItsResourceDoesntLetListItsRecords(t *testing.T) {
	denied := func() auth.Ability[storyUser] {
		return func(context.Context, *storyUser) error { return auth.Deny("Only editors list stories.") }
	}
	stories := &resource{model: rows.ModelOf[story](), records: tableRecords{}, users: users.Of[storyUser](), labels: labelsOf("Story"), policy: policyOf(Policy[story, storyUser]{ViewAny: denied})}
	panel := &panel{id: "admin", resources: []*resource{stories}}

	_, err := panel.tableData(widgetRequest(""), reflect.TypeFor[story](), bind.TableDefaults{})
	if status := web.StatusOf(err); status != http.StatusForbidden {
		t.Errorf("the table widget fails with %d (%v), not 403", status, err)
	}
}

func TestATableWidgetsPageSizeIsOneThatItsTableOffers(t *testing.T) {
	if err := checkPerPage(25, []int64{10, 25, 50}, "comments"); err != nil {
		t.Errorf("a size that the table offers fails: %v", err)
	}
	err := checkPerPage(5, []int64{10, 25, 50}, "comments")
	if err == nil || !strings.Contains(err.Error(), "TableWidget.PerPage(5) isn't a page size of the comments table, which offers [10 25 50]") {
		t.Errorf("a size that the table doesn't offer fails with %v", err)
	}
}

func TestATableWidgetsFiltersGiveWayToThoseThatItsQueryStringSets(t *testing.T) {
	filters := map[string]schema.FilterValue{"status": {Value: "open"}, "mine": {Value: "1"}}
	for _, test := range []struct {
		query string
		want  []string
	}{
		{"", []string{"mine", "status"}},
		{"page=2&sort=-created_at&tab=approved", []string{"mine", "status"}},
		{"filter%5Bauthor%5D=3", nil},
		{"tab=approved&filter%5Bauthor%5D%5B%5D=3", nil},
	} {
		got := slices.Sorted(maps.Keys(unaskedFilters(filters, test.query)))
		if !slices.Equal(got, test.want) {
			t.Errorf("?%s leaves the widget's filters %v, not %v", test.query, got, test.want)
		}
	}
}

func TestATableWidgetsTabGoesInTheQueryStringAsAClickOnItSendsIt(t *testing.T) {
	for raw, want := range map[string]string{"": "tab=pending", "page=2": "page=2&tab=pending"} {
		if got := withQuery(widgetRequest(raw), "tab", "pending").URL.RawQuery; got != want {
			t.Errorf("?%s opens the tab with ?%s, not ?%s", raw, got, want)
		}
	}
}

func TestATableWidgetShowsAColumnThatItNamesAndTheListHides(t *testing.T) {
	list := []schema.Column{{Component: "TextColumn", Props: map[string]jsontext.Value{
		"name": jsontext.Value(`"submitted_at"`), "toggleable": jsontext.Value("true"), "toggledHiddenByDefault": jsontext.Value("true"),
	}}}

	kept := keepColumns(list, []string{"submitted_at"})
	want := map[string]jsontext.Value{"name": jsontext.Value(`"submitted_at"`), "toggleable": jsontext.Value("true")}
	if len(kept) != 1 || !reflect.DeepEqual(kept[0].Props, want) {
		t.Errorf("the widget keeps %v, not a column of %v", kept, want)
	}
	if _, ok := list[0].Props["toggledHiddenByDefault"]; !ok {
		t.Error("the widget changed the list's own column")
	}
}

func TestATableWidgetKeepsItsColumnsInItsOwnOrder(t *testing.T) {
	column := func(name string) schema.Column {
		return schema.Column{Component: "TextColumn", Props: map[string]jsontext.Value{"name": jsontext.Value(`"` + name + `"`)}}
	}
	columns := []schema.Column{column("title"), column("author"), column("created_at")}

	kept := keepColumns(columns, []string{"created_at", "title", "missing"})
	var names []string
	for _, column := range kept {
		names = append(names, string(column.Props["name"]))
	}
	if want := []string{`"created_at"`, `"title"`}; !slices.Equal(names, want) {
		t.Errorf("the widget keeps the columns %v, not %v", names, want)
	}
}
