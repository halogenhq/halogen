package halogen_test

import (
	"context"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	factors "halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

func TestTwoPanelsOfOneUserServeTheirOwnRoutesSideBySide(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	staff := halogen.NewPanel("admin", func(context.Context, *member) error { return nil }).Renderer(renderer)
	writers := halogen.NewPanel("write", func(_ context.Context, m *member) error { return auth.Allow(m.ID == 2) }).Renderer(renderer)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer, staff, writers}})

	for name, path := range map[string]string{"halogen.admin.login": "/admin/login", "halogen.write.login": "/write/login", "halogen.write.logout": "/write/logout"} {
		if got := client.Route(name); !strings.HasSuffix(got, path) {
			t.Errorf("the route %s leads to %s, not %s", name, got, path)
		}
	}
	guest := client.NewBrowser()
	guest.Get("/admin/login").AssertOK().AssertProp("panel.path", "/admin")
	guest.Get("/write/login").AssertOK().AssertProp("panel.path", "/write")
	client.ActingAs(&member{ID: 1}).Get("/admin").AssertOK()
	client.ActingAs(&member{ID: 1}).Get("/write").AssertForbidden()
	client.ActingAs(&member{ID: 2}).Get("/write").AssertOK().AssertProp("panel.path", "/write")
}

func TestTheFrameworkRefusesTwoPanelsWithOneIDOrOnePath(t *testing.T) {
	panel := func(id string) *halogen.Panel[member] {
		return halogen.NewPanel(id, func(context.Context, *member) error { return nil }).Renderer(halogentest.NewFixtureRenderer())
	}
	for name, test := range map[string]struct {
		panels []laravel.Package
		want   string
	}{
		"one ID":   {[]laravel.Package{panel("admin"), panel("admin")}, "halogen-admin is already taken by another package"},
		"one path": {[]laravel.Package{panel("admin"), panel("staff").Path("/admin")}, "/admin/login"},
	} {
		t.Run(name, func(t *testing.T) {
			_, err := laravel.New(laravel.Options{Packages: append([]laravel.Package{halogentest.NewFixtureRenderer()}, test.panels...)})
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the application starts with %v, not a refusal that names %q", err, test.want)
			}
		})
	}
}

// magazineLogin is an application's own login page, the route named login,
// whose form returns a guest to the page that they asked for.
func magazineLogin(route *routing.Router, _ *config.Config) {
	route.Get("/login", func(*web.Request) *web.Response { return web.Text("The magazine's login") }).Name("login")
	route.Post("/login", func(*web.Request) *web.Response { return auth.RedirectIntended("/") })
}

func TestAPanelWithoutLoginSendsGuestsToTheApplicationsLogin(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("write", func(context.Context, *member) error { return nil }).Renderer(renderer).WithoutLogin()
	client := laraveltest.New(t, laravel.Options{
		Routes:   laravel.Routes{Web: magazineLogin},
		Packages: []laravel.Package{renderer, panel},
	})

	guest := client.NewBrowser().WithoutRedirects()
	guest.Get("/write/login").AssertNotFound()
	guest.Get("/write").AssertRedirect("/login")
	// The application's login returns the guest under the framework's own
	// intended key.
	guest.Post("/login", nil).AssertRedirectContains("/write")
	guest.WithHeader("X-Inertia", "true").Get("/write").AssertConflict().AssertHeaderContains("X-Inertia-Location", "/write")
	guest.GetJSON("/write").AssertUnauthorized()
}

func TestAPanelWithoutLoginRefusesALoginPageOrASocialLogin(t *testing.T) {
	lookup := func(context.Context, *social.Profile) (*user, error) { return nil, nil }
	message := boot(t, halogen.NewPanel("write", everyone()).WithoutLogin().
		Login(halogen.NewAccountPage[struct{}]()).
		SocialLogin(lookup, factors.NewProvider("github")))
	for _, want := range []string{
		"halogen: the write panel has a Login page and WithoutLogin, which leaves it no login page to show: drop one of them",
		"halogen: the write panel has a social login and no login page, where its buttons show: drop WithoutLogin",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesALayoutThatLeavesAPartNoPlace(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).TopNavigation().WithoutTopbar().WithoutNavigation())
	for _, want := range []string{
		"halogen: the admin panel: it has TopNavigation and WithoutTopbar, but the top navigation shows in the topbar",
		"halogen: the admin panel: it has TopNavigation and WithoutNavigation: drop one of them",
		"halogen: the admin panel: it has WithoutNavigation and WithoutTopbar, which leave its user menu no place: keep one of the sidebar and the topbar",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
	for _, panel := range []*halogen.Panel[user]{
		halogen.NewPanel("admin", everyone()).TopNavigation(),
		halogen.NewPanel("admin", everyone()).WithoutNavigation(),
		halogen.NewPanel("admin", everyone()).WithoutTopbar(),
	} {
		if message := boot(t, panel); strings.Contains(message, "no place") || strings.Contains(message, "drop one of them") || strings.Contains(message, "shows in the topbar") {
			t.Errorf("the panel refuses a layout that leaves every part a place:\n%s", message)
		}
	}
}

func TestAResourcesLabelsReadACatalogInTheRequestsLocale(t *testing.T) {
	words := i18n.NewCatalog("newsroom", "article", "articles", "docs").
		Messages("en", []byte(`{"article": "article", "articles": "Articles", "docs": "Docs"}`)).
		Messages("vi", []byte(`{"article": "bài báo", "articles": "Bài báo", "docs": "Tài liệu"}`))
	articles := lister("articles", anyone).ModelLabel(words.Label("article")).NavigationLabel(words.Label("articles"))
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Locale("vi").Translations("vi", []byte(vietnamese)).Catalog(words).Resources(articles).Pages(preferences).
			NavigationItems(navigation.NewItem[staffer](words.Label("docs")).URL("https://docs.example"))
	})

	page := as(1).Get("/admin/preferences").AssertOK()
	var labels []string
	for _, group := range page.Prop[[]schema.NavigationGroup]("panel.navigation") {
		for _, item := range group.Items {
			labels = append(labels, item.Label)
		}
	}
	if !slices.Contains(labels, "Bài báo") || !slices.Contains(labels, "Tài liệu") {
		t.Errorf("the sidebar reads %q", labels)
	}
	if creatable := page.Prop[[]schema.CreatableResource]("panel.creatableResources"); len(creatable) != 1 || creatable[0].ModelLabel != "bài báo" {
		t.Errorf("the palette creates %+v", creatable)
	}
	if labels := articles.Labels(); labels.ModelLabel != "article" || labels.In(i18n.WithLocale(context.Background(), "vi")).NavigationLabel != "Bài báo" {
		t.Errorf("the resource's labels are %+v at boot", labels)
	}
}
