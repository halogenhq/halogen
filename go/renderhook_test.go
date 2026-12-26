package halogen

import (
	"context"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

func TestARenderHookWithoutAComponentOrPropsStopsTheBoot(t *testing.T) {
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).RenderHooks(
		For[storyUser]().NewRenderHook(schema.RenderHookSidebarNavEnd, " ").Props(map[string]int{"count": 1}),
		For[storyUser]().NewRenderHook(schema.RenderHookBodyEnd, "forge-banner"),
		For[storyUser]().NewRenderHook(schema.RenderHookBodyEnd, "forge-clock").Props(func() {}),
		For[storyUser]().NewRenderHook("", "forge-shortcuts").Props(nil),
	)

	var message strings.Builder
	for _, problem := range panel.engine.renderHookProblems() {
		message.WriteString(problem.Error() + "\n")
	}
	for _, want := range []string{
		"render hook sidebarNavEnd has no component",
		"render hook bodyEnd's forge-banner has no props",
		"render hook bodyEnd: its props don't encode as JSON",
		"render hook  has no place in the layout: name one of schema.RenderHook's constants",
	} {
		if !strings.Contains(message.String(), want) {
			t.Errorf("the problems don't say %q:\n%s", want, message.String())
		}
	}
}

func TestAGuestSeesOnlyTheDocumentsAndTheGuestFormsPublicHooks(t *testing.T) {
	never := func() auth.Ability[storyUser] {
		return func(context.Context, *storyUser) error { return auth.Deny("No.") }
	}
	computed := func(context.Context, *storyUser, HookPage) (any, error) { return 1, nil }
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).RenderHooks(
		For[storyUser]().NewRenderHook(schema.RenderHookLoginFormAfter, "forge-help").Props("Ask the desk."),
		For[storyUser]().NewRenderHook(schema.RenderHookSidebarNavEnd, "forge-deadlines").Props(nil),
		For[storyUser]().NewRenderHook(schema.RenderHookBodyEnd, "forge-clock").PropsFunc(computed),
		For[storyUser]().NewRenderHook(schema.RenderHookHeadEnd, "forge-secret").Props(nil).VisibleFor(never),
	)

	guest, err := panel.engine.visibleHooks(context.Background(), "login", false)
	if err != nil {
		t.Fatal(err)
	}
	if len(guest) != 1 || guest[0].Component != "forge-help" {
		t.Errorf("a guest sees %+v", guest)
	}
	if key := panel.engine.renderHooks[2].item.PropsKey; key == nil || *key != "2" || string(panel.engine.renderHooks[2].item.Props) != "null" {
		t.Errorf("the computed hook's props are %s under %v", panel.engine.renderHooks[2].item.Props, key)
	}
}

// It serves the panel's hooks the page of the story it shows.
type storyPage struct {
	panel   *panel
	stories *resource
}

func (s storyPage) Register(app *laravel.Registrar) error {
	app.Bare(func(route *routing.Router, _ *config.Config) {
		route.Middleware(inertia.Middleware{}).Get("/stories/42", func(r *web.Request) *web.Response {
			if err := s.panel.enterRecord(r, schema.PageComponentResourcesView, s.stories, &story{ID: 42}); err != nil {
				return web.Fail(err)
			}

			return inertia.Render("Story")
		})
	})

	return nil
}

func TestARecordPageGivesItsHooksTheRecordsKey(t *testing.T) {
	page := func(_ context.Context, _ *storyUser, page HookPage) (any, error) { return page, nil }
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).RenderHooks(
		For[storyUser]().NewRenderHook(schema.RenderHookPageHeaderHeadingAfter, "forge-reviewers").PropsFunc(page),
		For[storyUser]().NewRenderHook(schema.RenderHookContentAfter, "forge-reviewers").PropsFunc(page),
		For[storyUser]().NewRenderHook(schema.RenderHookContentBefore, "forge-reviewers").PropsFunc(page).Pages(schema.PageComponentResourcesEdit),
	)
	stories := &resource{model: rows.ModelOf[story](), records: tableRecords{}, users: users.Of[storyUser](), resolved: resolution{keyColumn: "id"}, labels: labelsOf("Story")}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{storyPage{panel.engine, stories}}})

	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &storyUser{ID: 1}) })

	editor.WithHeader("X-Inertia", "true").Get("/stories/42").AssertOK().
		AssertProp("pageHookProps", map[string]any{"0": map[string]any{"Resource": "stories", "RecordKey": 42}}).
		AssertPropMissing("renderHookProps").
		ReloadOnly("renderHookProps").
		AssertProp("renderHookProps", map[string]any{"1": map[string]any{"Resource": "stories", "RecordKey": 42}})
}

func TestAPagesPathNamesTheResourceOfItsHooks(t *testing.T) {
	stories := &resource{labels: labelsOf("Story")}
	remarks := &resource{labels: labelsOf("Remark"), nested: &nesting{parent: stories}}
	photos := &resource{labels: Labels{Slug: "library/photos"}}
	panel := &panel{resources: []*resource{stories, remarks, photos}}
	for _, page := range []struct{ path, resource, at string }{
		{"stories/42/edit", "stories", "stories"},
		{"stories/42/remarks", "remarks", "stories/42/remarks"},
		{"stories/a%2Fb/remarks/7", "remarks", "stories/a%2Fb/remarks"},
		{"library/photos/create", "library/photos", "library/photos"},
		{"settings", "", ""},
		{"remarks", "", ""},
	} {
		place := panel.hookPlace(page.path)
		if place.page != (HookPage{Resource: page.resource}) || place.path != page.at {
			t.Errorf("the page at %s is %+v, not of %q at %q", page.path, place, page.resource, page.at)
		}
		paths, _ := panel.hookPaths(&renderHook{resources: []*resource{remarks}}, page.path)
		if on := page.resource == "remarks"; slices.Contains(paths, place.path) != on {
			t.Errorf("a hook of the remarks is on %v, for the page at %s", paths, page.path)
		}
	}
}

func TestARenderHooksComputedPropsReadACatalogsLabelsInTheRequestsLocale(t *testing.T) {
	catalog := langtest.Words{"Download the :count products": "Tải :count sản phẩm"}
	words := map[string]any{"download": i18n.LabelOf("Download the :count products")}
	computed := func(context.Context, *storyUser, HookPage) (any, error) { return words, nil }
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).RenderHooks(
		For[storyUser]().NewRenderHook(schema.RenderHookSidebarNavEnd, "stock-alerts-notice").PropsFunc(computed),
		For[storyUser]().NewRenderHook(schema.RenderHookBodyEnd, "stock-alerts-banner").Props(words),
	)
	panel.engine.renderHooks[0].item.PropsKey = new("0")

	if got := string(panel.engine.renderHooks[1].item.Props); got != `{"download":"Download the :count products"}` {
		t.Errorf("the props that the hook sets once are %s", got)
	}
	props, err := panel.engine.computeHookProps(auth.WithUser(catalog.In(t, "vi"), &storyUser{}), false, hookPlace{})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(props["0"]); got != `{"download":"Tải :count sản phẩm"}` {
		t.Errorf("the props that the hook computes in vi are %s", got)
	}
}
