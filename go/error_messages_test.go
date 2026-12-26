package halogen_test

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// Sold out is for the user, and the order is for the developer who reads the log.
var errSoldOut = fmt.Errorf("reserving stock for order 42: %w", web.Errorf(http.StatusConflict, "Sold out"))

type reserve struct{ failure error }

func (reserve) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d
}

func (reserve) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (r reserve) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return nil, r.failure
}

func TestAnActionsErrorTellsTheUserWhatItsAuthorWroteForThem(t *testing.T) {
	failing := func(failure error) *laraveltest.Client {
		store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hue.png"}}}, versions: map[string]string{"hue.png": "1"}}
		renderer := halogentest.NewFixtureRenderer()
		panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
			Renderer(renderer).
			Resources(clippingResource(store).WithoutViewPage().WithoutCreatePage().
				RecordActions(action.NewEditAction(), action.NewRecordAction(reserve{failure})).EditHeaderActions())

		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.Env(map[string]string{"APP_DEBUG": "false"}))
	}
	const run = "/admin/clippings/hue.png/actions/reserve"

	conflict := failing(errSoldOut).ActingAs(&staffer{ID: 1}).From("/admin/clippings").PostJSON(run, map[string]any{}).AssertOK()
	halogentest.AssertNotified(t, conflict, schema.StatusDanger, "Sold out")

	failed := failing(errors.New("the stock_levels table is locked")).ActingAs(&staffer{ID: 1}).From("/admin/clippings").PostJSON(run, map[string]any{})
	failed.AssertStatus(http.StatusInternalServerError)
	if body := failed.Body; strings.Contains(body, "stock_levels") {
		t.Errorf("the answer tells the server's error: %s", body)
	}
}

func titled(field *string) *form.TextInput { return form.NewTextInput(field) }

func TestEachBootProblemStartsWithTheLineThatDeclaresItsBuilder(t *testing.T) {
	outside := ""
	posts := panels.NewResource[post]().Policy(open[post]()).
		Form(func(*post) *form.Form { return form.New(form.NewSection("Post").Schema(titled(&outside))) }).
		Table(func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).Filters(table.NewSelectFilter(&outside)).
				Tabs(table.NewTab(""))
		})
	entries := panels.NewResource[entry]().Slug("Entries").Policy(open[entry]()).
		Table(func(e *entry) *table.Table {
			return table.New(table.NewTextColumn(&e.Title), table.NewTextColumn(&outside))
		})
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(posts, entries).
		NavigationItems(navigation.NewItem(""))

	lines := strings.Split(boot(t, panel), "\n")
	places := make([]string, len(lines))
	for i, line := range lines {
		place, _, _ := strings.Cut(strings.TrimPrefix(line, "laravel: the package *halogen.Panel[halogenhq.dev/halogen_test.user]: "), ": halogen: ")
		places[i] = place
	}
	want := []string{"go/error_messages_test.go:82", "go/error_messages_test.go:65", "go/error_messages_test.go:73", "go/error_messages_test.go:72", "go/error_messages_test.go:77", "go/error_messages_test.go:75"}
	if !slices.Equal(places, want) {
		t.Errorf("the problems start at %v, not %v:\n%s", places, want, strings.Join(lines, "\n"))
	}
}

type page struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	Body  string `json:"body"`
}

func TestAPanelNamesEachValueThatItsEnumDoesntHave(t *testing.T) {
	posts := panels.NewResource[page]().Policy(open[page]()).MaxContentWidth("7xll").
		Form(func(p *page) *form.Form {
			return form.New(form.NewSection("Post").Schema(form.NewTextInput(&p.Title).HiddenOn("edti"), form.NewTextarea(&p.Body).VisibleOn("creat")))
		}).
		Infolist(func(p *page) *infolist.Infolist {
			return infolist.New(infolist.NewTextEntry(&p.Title).Alignment("centre"))
		}).
		Table(func(p *page) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).Alignment("rihgt").VisibleFrom("mdd")).Density("compactt").FiltersLayout("dropdow").SearchMode("trigrams")
		}).
		RecordActions(action.NewEditAction().Size("smm"), action.NewDeleteAction().ModalWidth("4xll"))
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Density("confortable").
		DefaultThemeMode("drak").
		NotificationsPosition("top-edn").
		Sidebar(halogen.NewSidebar().Breakpoint("lgg")).
		RenderHooks(panels.NewRenderHook("sidebarEnd", "Clock").Props(nil)).
		Resources(posts)

	message := boot(t, panel)
	for _, want := range []string{
		`the title TextInput: "edti" isn't a schema.Operation: did you mean "edit"?`,
		`the body Textarea: "creat" isn't a schema.Operation: did you mean "create"?`,
		`the title TextEntry: "centre" isn't a schema.Alignment: did you mean "center"?`,
		`the title TextColumn: "rihgt" isn't a schema.Alignment, which is one of start, center, end`,
		`the title TextColumn: "mdd" isn't a schema.ContainerSize`,
		`"compactt" isn't a schema.TableDensity`,
		`"trigrams" isn't a schema.SearchMode: did you mean "trigram"?`,
		`"dropdow" isn't a schema.FiltersLayout: did you mean "dropdown"?`,
		`"7xll" isn't a schema.Width`,
		`"smm" isn't a schema.ActionSize`,
		`"4xll" isn't a schema.Width`,
		`"confortable" isn't a schema.Density: did you mean "comfortable"?`,
		`"drak" isn't a schema.ThemeMode: did you mean "dark"?`,
		`"top-edn" isn't a schema.NotificationsPosition: did you mean "top-end"?`,
		`"lgg" isn't a schema.ScreenSize`,
		`"sidebarEnd" isn't a schema.RenderHook: did you mean "sidebarNavEnd"?`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the problems don't say %s:\n%s", want, message)
		}
	}
}
