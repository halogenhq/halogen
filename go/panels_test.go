package halogen_test

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

func TestTwoPanelsOfOneUserServeTheirOwnRoutesSideBySide(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	staff := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer)
	writers := halogen.NewPanel("write", func() auth.Ability[member] {
		return func(_ context.Context, m *member) error { return auth.Allow(m.ID == 2) }
	}).Renderer(renderer)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{staff, writers}})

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

func TestTwoPanelsWithOneIDOrOnePathOnOneHostAreRefused(t *testing.T) {
	panel := func(id string) *halogen.Panel[member] {
		return halogen.NewPanel(id, func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())
	}
	for name, test := range map[string]struct {
		panels []laravel.Package
		want   string
	}{
		"one ID":   {[]laravel.Package{panel("admin"), panel("admin")}, "halogen: two panels have the ID admin: give each its own"},
		"one path": {[]laravel.Package{panel("admin"), panel("staff").Path("/admin")}, "halogen: the panels admin and staff are both at /admin: give each its own path or domain"},
		"one host": {
			[]laravel.Package{panel("staff").Path("/").Domain("admin.example.com"), panel("readers").Path("/").Domain("Admin.Example.com")},
			"halogen: the panels staff and readers are both at / on admin.example.com: give each its own path or domain",
		},
	} {
		t.Run(name, func(t *testing.T) {
			_, err := laravel.New(laravel.Options{Packages: test.panels})
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the application starts with %v, not a refusal that names %q", err, test.want)
			}
		})
	}
}

// The application's own route named login, whose form returns a guest to the page that they asked for.
func magazineLogin(route *routing.Router, _ *config.Config) {
	route.Get("/login", func(*web.Request) *web.Response { return web.Text("The magazine's login") }).Name("login")
	route.Post("/login", func(*web.Request) *web.Response { return auth.RedirectIntended("/") })
}

func TestAPanelWithoutLoginSendsGuestsToTheApplicationsLogin(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("write", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).WithoutLogin()
	client := laraveltest.New(t, laravel.Options{
		Routes:   laravel.Routes{Web: magazineLogin},
		Packages: []laravel.Package{panel},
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

// FindForSocialLogin finds no user: a panel that offers a social login to
// the users requires it.
func (user) FindForSocialLogin(context.Context, *social.Profile) (*user, error) { return nil, nil }

func TestAPasskeyLoginNeedsPasskeysAndALoginPage(t *testing.T) {
	message := boot(t, halogen.NewPanel("write", everyone).WithoutLogin().PasskeyLogin())
	for _, want := range []string{
		"halogen: the write panel has a passkey login and no login page, where its button shows: drop WithoutLogin",
		"halogen: the write panel has a passkey login but no passkeys, which users add on their profile",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelWithoutLoginRefusesALoginPageOrASocialLogin(t *testing.T) {
	message := boot(t, halogen.NewPanel("write", everyone).WithoutLogin().
		Login(accounts.NewLogin[struct{}]()).
		SocialLogin(accounts.NewProvider("github")))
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
	message := boot(t, halogen.NewPanel("admin", everyone).TopNavigation().WithoutTopbar().WithoutNavigation())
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
		halogen.NewPanel("admin", everyone).TopNavigation(),
		halogen.NewPanel("admin", everyone).WithoutNavigation(),
		halogen.NewPanel("admin", everyone).WithoutTopbar(),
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
	articles := lister("articles", anyone).ModelLabel(words.Label("article")).PluralModelLabel(words.Label("articles")).NavigationLabel(words.Label("articles"))
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Locale("vi").Catalog(words).Resources(articles).Pages(preferences).
			NavigationItems(navigation.NewItem(words.Label("docs")).URL("https://docs.example"))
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

// A plugin's catalog ships English alone, and the application gives it Vietnamese in the panel, as Laravel keeps a
// package's translations in lang/vendor.
func TestAPanelsCatalogTranslationsGiveAPluginsCatalogTheRequestsLocale(t *testing.T) {
	words := i18n.NewCatalog("newsroom", "article", "articles", "docs").
		Messages("en", []byte(`{"article": "article", "articles": "Articles", "docs": "Docs"}`))
	articles := lister("articles", anyone).ModelLabel(words.Label("article")).PluralModelLabel(words.Label("articles")).NavigationLabel(words.Label("articles"))
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Locale("vi").Catalog(words).
			CatalogTranslations(words, "vi", []byte(`{"articles": "Bài báo", "docs": "Tài liệu"}`)).
			CatalogTranslations(words, "vi", []byte(`{"article": "bài báo"}`)).
			Resources(articles).Pages(preferences).
			NavigationItems(navigation.NewItem(words.Label("docs")).URL("https://docs.example"))
	})

	var labels []string
	for _, group := range as(1).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation") {
		for _, item := range group.Items {
			labels = append(labels, item.Label)
		}
	}
	if !slices.Contains(labels, "Bài báo") || !slices.Contains(labels, "Tài liệu") {
		t.Errorf("the sidebar reads %q", labels)
	}
}

func TestAPanelRefusesCatalogTranslationsThatCheckNothing(t *testing.T) {
	words := i18n.NewCatalog("newsroom", "docs").Messages("en", []byte(`{"docs": "Docs"}`))
	unregistered := i18n.NewCatalog("redirects", "links").Messages("en", []byte(`{"links": "Links"}`))
	err := boot(t, halogen.NewPanel("admin", everyone).
		Locales("en", "vi").
		Catalog(words).
		CatalogTranslations(words, "vi", []byte(`{"doc": "Tài liệu"}`)).
		CatalogTranslations(unregistered, "vi", []byte(`{"links": "Liên kết"}`)))
	for _, want := range []string{
		`the panel's vi translations of the newsroom catalog name keys that it doesn't declare: "doc"`,
		`the newsroom catalog's vi messages lack "docs"`,
		`the redirects catalog's vi translations are for a catalog that the panel doesn't register: add it with Catalog`,
	} {
		if !strings.Contains(err, want) {
			t.Errorf("the boot doesn't say %s:\n%s", want, err)
		}
	}
}

func TestACustomPageShowsInTwoPanelsWithEachOnesOptions(t *testing.T) {
	count := 2
	words := i18n.NewCatalog("portal", "tally", "count").
		Messages("en", []byte(`{"tally": "Word count", "count": "Count"}`))
	renderer := halogentest.NewFixtureRenderer()
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	staff := halogen.NewPanel("admin", allowed).Renderer(renderer).
		CustomPages(halogen.NewCustomPage(tallyPage{&count}).NavigationGroup("Desk")).
		AssetModules(testModule(renderer).Pages("Tally"))
	writers := halogen.NewPanel("write", allowed).Renderer(renderer).Catalog(words).
		CustomPages(halogen.NewCustomPage(tallyPage{&count}).Title(words.Label("tally")).NavigationLabel(words.Label("count")).
			NavigationBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
				return &schema.NavigationBadge{Label: "2"}, nil
			})).
		AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{staff, writers}})
	as := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })

	sidebar := func(page *webtest.Response) schema.NavigationItem {
		groups := page.Prop[[]schema.NavigationGroup]("panel.navigation")
		if len(groups) != 1 || len(groups[0].Items) != 1 {
			t.Fatalf("the sidebar is %+v", groups)
		}
		return groups[0].Items[0]
	}
	admin := as.Get("/admin/tally").AssertOK().AssertProp("title", "Tally")
	if item := sidebar(admin); item.Label != "Tally" {
		t.Errorf("the staff's item is %+v", item)
	}
	portal := as.Get("/write/tally").AssertOK().AssertProp("title", "Word count").AssertProp("panel.hasNavigationBadges", true)
	if item := sidebar(portal); item.Label != "Count" || item.URL != "/write/tally" {
		t.Errorf("the writers' item is %+v", item)
	}
	portal.ReloadOnly("navigationBadges").AssertOK().AssertProp("navigationBadges", map[string]any{"/write/tally": map[string]any{"label": "2"}})
}

func TestASchemaPagesItemTakesItsOwnLabelAndBadge(t *testing.T) {
	as := sidebar(t, func(panel *halogen.Panel[staffer], prefs halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		page := prefs.(*halogen.Page[preferences, staffer]).NavigationLabel("My preferences").
			NavigationBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
				return &schema.NavigationBadge{Label: "new"}, nil
			})
		return panel.Pages(page)
	})

	page := as(1).Get("/admin/preferences").AssertOK().AssertProp("panel.hasNavigationBadges", true)
	if got := outline(page.Prop[[]schema.NavigationGroup]("panel.navigation")); got != ": preferences" {
		t.Errorf("the sidebar is %q", got)
	}
	if label := page.Prop[[]schema.NavigationGroup]("panel.navigation")[0].Items[0].Label; label != "My preferences" {
		t.Errorf("the page's item reads %q", label)
	}
	page.ReloadOnly("navigationBadges").AssertOK().AssertProp("navigationBadges", map[string]any{"/admin/preferences": map[string]any{"label": "new"}})
}

func TestPanelsOnTwoHostsShareAPathAndNameTheirHost(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	staff := halogen.NewPanel("staff", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).Path("/").Domain("admin.example.com")
	readers := halogen.NewPanel("readers", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).Path("/").Domain("readers.example.com")
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{staff, readers}})

	if got := client.Route("halogen.staff.login"); got != "http://admin.example.com/login" {
		t.Errorf("the staff's login is at %s", got)
	}
	guest := client.NewBrowser().WithoutRedirects()
	guest.Get("http://admin.example.com/login").AssertOK().AssertProp("panel.path", "")
	guest.Get("http://readers.example.com/login").AssertOK().AssertProp("panel.loginUrl", "http://readers.example.com/login")
	guest.Get("http://readers.example.com/").AssertRedirect("http://readers.example.com/login")
	guest.Get("/login").AssertNotFound()
}

func TestAPanelAtARootResetsAPasswordOnItsOwnHost(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("desk", readers).Renderer(renderer).Path("/").Domain("desk.example.com").PasswordReset().ContentSecurityPolicyReportToPanel()
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).NewBrowser().WithoutRedirects()

	login := guest.Get("http://desk.example.com/login").AssertOK().AssertProp("requestPasswordResetUrl", "http://desk.example.com/forgot-password")
	if policy := login.Header.Get("Content-Security-Policy"); !strings.Contains(policy, "http://desk.example.com/csp-reports") {
		t.Errorf("the policy reports elsewhere: %s", policy)
	}
	guest.Get("http://desk.example.com/forgot-password").AssertOK().AssertProp("url", "http://desk.example.com/forgot-password")
}

func TestAPanelOnAHostOfItsOwnLinksItsPagesThereFromAnyHost(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	write := halogen.NewPanel("write", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).Domain("write.example.com")
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{write}})

	client.NewBrowser().WithoutRedirects().Get("http://write.example.com/write").AssertRedirect("http://write.example.com/write/login")
	client.NewBrowser().Get("/write/login").AssertNotFound()
	if got := client.Route("halogen.write.dashboard"); got != "http://write.example.com/write" {
		t.Errorf("the dashboard is at %s", got)
	}
}

func TestADomainThatIsntAHostIsRefused(t *testing.T) {
	for _, domain := range []string{"", "https://write.example.com", "write.example.com/admin", "write.example.com:8080", "{panel}.example.com"} {
		message := boot(t, halogen.NewPanel("write", everyone).Domain(domain))
		if want := fmt.Sprintf("halogen: the write panel: its domain %q isn't a host, such as write.example.com", domain); !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func marked(name string) web.Middleware {
	return web.MiddlewareFunc(func(r *web.Request, next web.Next) *web.Response {
		return next(r).WithHeader(name, "yes")
	})
}

func TestThePanelsMiddlewareRunsOnEveryRouteAndItsAuthMiddlewareOnMembersRoutes(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("write", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		Middleware(marked("X-Panel"), middleware.CacheHeaders{Private: true, NoCache: true}).
		AuthMiddleware(marked("X-Member"), middleware.CacheHeaders{Private: true, NoStore: true})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.NewBrowser().Get("/write/login").AssertOK().
		AssertHeader("X-Panel", "yes").
		AssertHeaderMissing("X-Member").
		AssertHeader("Cache-Control", "private, no-cache")
	client.ActingAs(&member{ID: 1}).Get("/write").AssertOK().
		AssertHeader("X-Panel", "yes").
		AssertHeader("X-Member", "yes").
		AssertHeader("Cache-Control", "private, no-store")
}

type byline struct {
	Email string `json:"email"`
}

func TestTheSignUpPageAnswersAtItsRouteSlug(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	register := func(context.Context, byline, string) (*member, error) { return &member{ID: 9}, nil }
	panel := halogen.NewPanel("write", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		Registration(accounts.NewRegistration(func(b *byline) *form.Form { return form.New(form.NewTextInput(&b.Email)) }, register)).
		RegistrationRouteSlug("sign-up")
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	guest := client.NewBrowser()
	guest.Get("/write/sign-up").AssertOK().AssertProp("url", "http://example.com/write/sign-up")
	guest.Get("/write/register").AssertNotFound()
	guest.Get("/write/login").AssertOK().AssertProp("registrationUrl", "http://example.com/write/sign-up")
	if message := boot(t, halogen.NewPanel("write", everyone).RegistrationRouteSlug("sign up")); !strings.Contains(message, `the login page's slug "sign up" isn't one path segment`) {
		t.Errorf("the boot error doesn't refuse the slug:\n%s", message)
	}
}

// CanImpersonate lets every member act as another, as a panel's
// Impersonation needs.
func (member) CanImpersonate() bool { return true }

type guardedDesk struct{}

func (guardedDesk) Component() string                        { return "Desk" }
func (guardedDesk) Slug() string                             { return "desk" }
func (guardedDesk) Title(context.Context) string             { return "Desk" }
func (guardedDesk) Authorize(context.Context, *member) error { return nil }

func (guardedDesk) Props(ctx context.Context, _ *member, _ struct{}) (map[string]string, error) {
	return map[string]string{}, accounts.RequirePasswordConfirmation(ctx)
}

func TestATestStartsWithAConfirmedPasswordOrAnImpersonation(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		PasswordConfirmation(time.Hour).
		Impersonation().
		CustomPages(halogen.NewCustomPage(guardedDesk{})).
		AssetModules(testModule(renderer).Pages("Desk"))
	admin, author := &member{ID: 1}, &member{ID: 3}

	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	client.ActingAs(admin).WithoutRedirects().Get("/admin/desk").AssertRedirect("/admin/confirm-password")
	halogentest.WithPasswordConfirmed(client.ActingAs(admin), admin).Get("/admin/desk").AssertOK()
	client.ActingAs(author).WithoutRedirects().Get("/admin/desk").AssertRedirect("/admin/confirm-password")
	client.TravelTo(client.Now().Add(2 * time.Hour))
	client.ActingAs(admin).WithoutRedirects().Get("/admin/desk").AssertRedirect("/admin/confirm-password")

	impersonated := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	page := halogentest.ImpersonatedBy(impersonated.ActingAs(author), "/admin", admin, author).Get("/admin").AssertOK()
	if stop := page.Prop[schema.Auth]("auth").Impersonation; stop == nil || stop.StopURL != "http://example.com/admin/impersonation" {
		t.Errorf("the impersonation's banner is %+v", stop)
	}
	halogentest.AssertNotImpersonating(t, impersonated.ActingAs(admin).Get("/admin").AssertOK())
}

func TestATranslatedModelLabelNeedsItsPluralAndItsNavigationLabel(t *testing.T) {
	words := i18n.NewCatalog("newsroom", "article", "articles").Messages("en", []byte(`{"article": "article", "articles": "Articles"}`))
	for _, test := range []struct {
		resource *halogen.Resource[tag, staffer]
		want     string
	}{
		{lister("articles", anyone).ModelLabel(words.Label("article")), "its model label from a catalog derives no plural: give PluralModelLabel too"},
		{lister("articles", anyone).PluralModelLabel(words.Label("articles")), "its plural model label from a catalog derives no navigation label: give NavigationLabel too"},
	} {
		if err := hooks(test.resource).Boot(); err == nil || !strings.Contains(err.Error(), test.want) {
			t.Errorf("the boot error doesn't say %q:\n%v", test.want, err)
		}
	}
	if err := hooks(lister("articles", anyone).ModelLabel(words.Label("article")).PluralModelLabel("articles")).Boot(); err != nil {
		t.Errorf("a plural in words boots with %v", err)
	}
}

func TestPageTitlesClustersGroupsAndMenuItemsReadACatalogInTheRequestsLocale(t *testing.T) {
	words := i18n.NewCatalog("newsroom", "desk", "website", "settings", "help").
		Messages("en", []byte(`{"desk": "Desk", "website": "Website", "settings": "Settings", "help": "Help"}`)).
		Messages("vi", []byte(`{"desk": "Bàn biên tập", "website": "Trang web", "settings": "Cài đặt", "help": "Trợ giúp"}`))
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	website := halogen.NewCluster(words.Label("website"))
	settings := halogen.NewPage[preferences](words.Label("settings"), allowed).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) }).
		Cluster(website)
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Locale("vi").Catalog(words).
			NavigationGroups(navigation.NewGroup(words.Label("desk"))).
			Resources(lister("articles", anyone).NavigationGroup(words.Label("desk"))).
			Pages(preferences, settings).
			UserMenuItems(navigation.NewMenuItem(words.Label("help")).URL("https://help.example"))
	})

	page := as(1).Get("/admin/website/settings").AssertOK().
		AssertProp("page.title", "Cài đặt").
		AssertProp("breadcrumbs.0.title", "Trang web")
	groups := page.Prop[[]schema.NavigationGroup]("panel.navigation")
	var labels []string
	for _, group := range groups {
		if group.Label != nil {
			labels = append(labels, *group.Label)
		}
		for _, item := range group.Items {
			labels = append(labels, item.Label)
		}
	}
	for _, want := range []string{"Bàn biên tập", "Trang web"} {
		if !slices.Contains(labels, want) {
			t.Errorf("the sidebar reads %q, without %q", labels, want)
		}
	}
	if menu := page.Prop[schema.UserMenu]("panel.userMenu"); !strings.Contains(fmt.Sprint(menu), "Trợ giúp") {
		t.Errorf("the user menu is %+v", menu)
	}
}
