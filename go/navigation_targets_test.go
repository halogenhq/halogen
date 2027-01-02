package halogen_test

import (
	"context"
	"errors"
	"net/http"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// lists says which staffers may list them, a policy of the list's own, named after its slug.
func lister(slug string, lists func(*staffer) bool) *halogen.Resource[tag, staffer] {
	allowed := func(context.Context, *staffer) error { return nil }
	all := func() auth.Ability[staffer] { return allowed }
	each := func(*tag) auth.Ability[staffer] { return allowed }
	viewAny := func() auth.Ability[staffer] {
		return func(_ context.Context, u *staffer) error {
			if lists(u) {
				return nil
			}
			return auth.Deny("")
		}
	}

	return halogen.For[staffer]().NewResource[tag]().Slug(slug).
		Policy(halogen.Policy[tag, staffer]{Owner: strings.ToUpper(slug[:1]) + slug[1:] + "Policy", ViewAny: viewAny, Create: all, Update: each, Delete: each}).
		Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
}

func anyone(*staffer) bool { return true }

func admin(u *staffer) bool { return u.ID == 1 }

func sidebar(t *testing.T, configure func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer]) func(id int64) *webtest.Client {
	t.Helper()

	return translatedSidebar(t, langtest.Words{}, configure)
}

func translatedSidebar(t *testing.T, words langtest.Words, configure func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer]) func(id int64) *webtest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[preferences]("Preferences", allowed).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	panel := configure(halogen.NewPanel("admin", allowed).Renderer(renderer), page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}, Translations: words.Files(t)})

	return func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) })
	}
}

// Each item by its slug, or its label outside the panel, with a child after its parent and a ">".
func outline(groups []schema.NavigationGroup) string {
	var lines []string
	for _, group := range groups {
		line := ""
		if group.Label != nil {
			line = *group.Label
		}
		line += ":"
		name := func(item schema.NavigationItem) string {
			if slug, ok := strings.CutPrefix(item.URL, "/admin/"); ok {
				return slug
			}
			return item.Label
		}
		for _, item := range group.Items {
			line += " " + name(item)
			for _, child := range item.Children {
				line += " >" + name(child)
			}
		}
		lines = append(lines, line)
	}

	return strings.Join(lines, " | ")
}

func TestTheNavigationFuncBuildsEachMembersSidebar(t *testing.T) {
	articles := lister("articles", anyone).NavigationIcon("file").NavigationActiveIcon("file-text").
		NavigationBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
			return &schema.NavigationBadge{Label: "3"}, nil
		})
	staff := lister("staff", admin)
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(articles, staff).Pages(preferences).
			NavigationFunc(func(u *staffer) *navigation.Builder {
				builder := navigation.NewBuilder().Items(navigation.NewResourceItem(articles))
				if u.ID == 3 {
					return builder
				}

				return builder.
					Group(navigation.NewGroup("Administration").Icon("settings"),
						navigation.NewResourceItem(staff),
						navigation.NewPageItem(preferences).ParentItem(staff)).
					Group(navigation.NewGroup("Administration").Collapsible(),
						navigation.NewItem("Docs").URL("https://docs.example").VisibleFor(func() auth.Ability[staffer] {
							return func(_ context.Context, u *staffer) error {
								if admin(u) {
									return nil
								}
								return auth.Deny("")
							}
						}))
			})
	})

	for id, want := range map[int64]string{
		1: ": articles | Administration: staff >preferences Docs",
		// Staff is hidden from them, so its child stands in its place.
		2: ": articles | Administration: preferences",
		3: ": articles",
	} {
		page := as(id).Get("/admin/preferences").AssertOK()
		groups := page.Prop[[]schema.NavigationGroup]("panel.navigation")
		if got := outline(groups); got != want {
			t.Errorf("staffer %d's sidebar is %q", id, got)
		}
		if id == 1 {
			if groups[0].Items[0].ActiveIcon != "file-text" || groups[1].Icon != "settings" || groups[1].Collapsible == nil {
				t.Errorf("the sidebar is %+v", groups)
			}
			page.ReloadOnly("navigationBadges").AssertOK().AssertProp("navigationBadges", map[string]any{"/admin/articles": map[string]any{"label": "3"}})
		}
	}
}

func TestABadgeThatFailsIsReportedAndTheOthersShow(t *testing.T) {
	down := errors.New("the count is down")
	failing := func(slug string) *halogen.Resource[tag, staffer] {
		return lister(slug, anyone).NavigationBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) { return nil, down })
	}
	counted := func(slug string) *halogen.Resource[tag, staffer] {
		return lister(slug, anyone).NavigationBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
			return &schema.NavigationBadge{Label: "3"}, nil
		})
	}
	website := halogen.NewCluster("Website")
	as := sidebar(t, func(panel *halogen.Panel[staffer], prefs halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(failing("articles"), counted("staff"), failing("redirects").Cluster(website), counted("tags").Cluster(website)).
			Pages(prefs.(*halogen.Page[preferences, staffer]).Cluster(website))
	})

	page := as(1).Get("/admin/website/preferences").AssertOK()
	for prop, badged := range map[string]string{"navigationBadges": "/admin/staff", "subNavigationBadges": "/admin/website/tags"} {
		page.ReloadOnly(prop).AssertOK().AssertProp(prop, map[string]any{badged: map[string]any{"label": "3"}}).AssertReported(down)
	}
}

func TestABuiltItemOfAResourceThatThePanelDoesntRegisterFailsTheRequest(t *testing.T) {
	outside := lister("outside", anyone)
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Pages(preferences).NavigationFunc(func(*staffer) *navigation.Builder {
			return navigation.NewBuilder().Items(navigation.NewResourceItem(outside))
		})
	})

	as(1).Get("/admin/preferences").AssertStatus(http.StatusInternalServerError)
}

func TestThePanelsItemOfAResourceShowsInItsPlaceWithItsOwnSettings(t *testing.T) {
	articles := lister("articles", anyone)
	tags := lister("tags", anyone)
	staff := lister("staff", admin).WithoutNavigation()
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(articles, staff, tags).Pages(preferences).
			NavigationItems(
				navigation.NewItem("Docs").URL("https://docs.example"),
				navigation.NewResourceItem(tags).ParentItem(articles),
				navigation.NewResourceItem(staff).Group("Administration"),
			)
	})

	for id, want := range map[int64]string{
		1: ": articles >tags preferences Docs | Administration: staff",
		2: ": articles >tags preferences Docs",
	} {
		if got := outline(as(id).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")); got != want {
			t.Errorf("staffer %d's sidebar is %q", id, got)
		}
	}
}

func TestAPagesItemTakesAParentAndAnActiveIcon(t *testing.T) {
	as := sidebar(t, func(panel *halogen.Panel[staffer], page halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		count := 0
		articles := lister("articles", admin)
		own := halogen.NewPage[preferences]("Own", staffersOnly).NavigationIcon("star").NavigationActiveIcon("star-off").NavigationParentItem(articles)
		tally := halogen.NewCustomPage(tallyPage{&count}).NavigationIcon("file").NavigationActiveIcon("file-text").NavigationParentItem(page)
		reports := halogen.For[staffer]().NewDashboard[struct{}]("reports").Title("Reports").NavigationIcon("file").NavigationActiveIcon("file-text").NavigationParentItem(articles)

		return panel.Resources(articles).Pages(page, own).CustomPages(tally).Dashboards(reports).AssetModules(testModule(halogentest.NewFixtureRenderer()).Pages("Tally"))
	})

	groups := as(1).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")
	if got, want := outline(groups), ": articles >own >reports preferences >tally"; got != want {
		t.Errorf("the sidebar is %q, want %q", got, want)
	}
	icons := map[string]schema.Icon{}
	for _, item := range groups[0].Items {
		for _, child := range item.Children {
			icons[child.URL] = child.ActiveIcon
		}
	}
	for url, want := range map[string]schema.Icon{"/admin/own": "star-off", "/admin/tally": "file-text", "/admin/reports": "file-text"} {
		if icons[url] != want {
			t.Errorf("the active icon of %s is %q, want %q", url, icons[url], want)
		}
	}
	// A user who doesn't see the parent sees its items in its place.
	if got, want := outline(as(2).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")), ": preferences >tally own reports"; got != want {
		t.Errorf("the sidebar is %q, want %q", got, want)
	}
}

func TestThePanelsItemsOfResourcesAndPagesKeepToRegisteredTargetsAndOneLevel(t *testing.T) {
	resource := func(slug string) *halogen.Resource[tag, user] {
		return panels.NewResource[tag]().Slug(slug).
			Policy(open[tag]()).
			Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	}
	top := resource("top")
	middle := resource("middle").NavigationParentItem(top)
	outside := resource("outside")
	page := halogen.NewPage[preferences]("Preferences", func() auth.Ability[user] { return everyone() }).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })

	message := boot(t, halogen.NewPanel("admin", everyone).
		Resources(top, middle).
		Pages(page).
		NavigationItems(
			navigation.NewResourceItem(outside),
			navigation.NewResourceItem(top).Group("Newsroom"),
			navigation.NewResourceItem(top),
			navigation.NewPageItem(page).ParentItem(page),
			navigation.NewItem("Reports").URL("/reports").ParentItem(middle),
		))
	for _, want := range []string{
		"a navigation item names the outside resource, which the panel doesn't register",
		"two navigation items name the top resource: keep one",
		"the preferences page's item is under itself",
		"the middle resource's item is under the top resource's, which is in another group",
		"the Reports navigation item is under the middle resource's, which is itself under another",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAGroupDeclaredTwiceMergesItsSettings(t *testing.T) {
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(lister("articles", anyone).NavigationGroup("Desk")).Pages(preferences).
			NavigationGroups(navigation.NewGroup("Desk").Collapsible()).
			NavigationGroups(navigation.NewGroup("Desk").Icon("newspaper").Collapsed())
	})

	groups := as(1).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")
	desk := slices.IndexFunc(groups, func(group schema.NavigationGroup) bool { return group.Label != nil && *group.Label == "Desk" })
	if desk < 0 || slices.ContainsFunc(groups[desk+1:], func(group schema.NavigationGroup) bool { return group.Label != nil && *group.Label == "Desk" }) {
		t.Fatalf("the sidebar doesn't hold Desk once: %q", outline(groups))
	}
	if got := groups[desk]; got.Icon != "newspaper" || got.Collapsible == nil || !*got.Collapsible || got.Collapsed == nil || !*got.Collapsed {
		t.Errorf("Desk is %+v", got)
	}
}

func TestAGroupIsMatchedByItsEnglishAndHeadedInTheRequestsLanguage(t *testing.T) {
	words := langtest.Words{"Newsroom": "Tòa soạn"}
	newsroom := i18n.LabelOf("Newsroom")
	headings := func(declared bool) []string {
		as := translatedSidebar(t, words, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
			panel = panel.Locale("vi").
				Resources(lister("articles", anyone).NavigationGroup(newsroom)).Pages(preferences).
				NavigationItems(navigation.NewItem("Style guide").URL("/style").Group(newsroom))
			if declared {
				panel = panel.NavigationGroups(navigation.NewGroup(newsroom).Icon("newspaper"))
			}
			return panel
		})
		groups := as(1).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")
		var labels []string
		for _, group := range groups {
			if group.Label != nil {
				labels = append(labels, *group.Label+"/"+string(group.Icon))
			}
		}
		return labels
	}
	if got := headings(true); !slices.Equal(got, []string{"Tòa soạn/newspaper"}) {
		t.Errorf("the declared group's headings are %q", got)
	}
	if got := headings(false); !slices.Equal(got, []string{"Tòa soạn/"}) {
		t.Errorf("a group that the panel doesn't declare is headed %q", got)
	}
}

func TestAResourceInAClusterLivesUnderItsPathAndAnItemLeadsToTheCluster(t *testing.T) {
	website := halogen.NewCluster("Website").NavigationIcon("globe")
	redirects := lister("redirects", admin).Cluster(website)
	articles := lister("articles", anyone)
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(articles, redirects).Pages(preferences).
			NavigationFunc(func(*staffer) *navigation.Builder {
				return navigation.NewBuilder().Items(navigation.NewResourceItem(articles)).
					Group(navigation.NewGroup("Administration"), navigation.NewClusterItem(website))
			})
	})

	page := as(1).Get("/admin/preferences").AssertOK()
	if got := outline(page.Prop[[]schema.NavigationGroup]("panel.navigation")); got != ": articles | Administration: website" {
		t.Errorf("the admin's sidebar is %q", got)
	}
	as(1).Get("/admin/redirects").AssertNotFound()
	as(1).WithoutRedirects().Get("/admin/website").AssertRedirect("/admin/website/redirects")
	as(2).Get("/admin/website/redirects").AssertForbidden()
	if got := outline(as(2).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")); got != ": articles" {
		t.Errorf("a staffer who may open no member sees %q", got)
	}
}

func TestTheSidebarPutsItsResourcesFirstThenItsPagesAsThePanelAddedThemUnderTheirSort(t *testing.T) {
	website := halogen.NewCluster("Website").NavigationIcon("globe")
	desk := halogen.For[staffer]().NewDashboard[struct{}]("desk").Title("Desk")
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Pages(preferences).Dashboards(desk).
			Resources(lister("redirects", anyone).Cluster(website), lister("articles", anyone), lister("tags", anyone).NavigationSort(1))
	})

	// The cluster comes where its first member was added, after the pages that came before it.
	if got := outline(as(1).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")); got != ": tags articles preferences desk website" {
		t.Errorf("the sidebar is %q", got)
	}
}

func TestAPlacementFilesUnderItsGroupOrInTheApplicationsClusterWithoutTheGroup(t *testing.T) {
	var grouped, clustered halogen.Placement
	grouped.NavigationGroup("Operations")
	clustered.NavigationGroup("Operations").Cluster(halogen.NewCluster("Website"))
	jobs, batches := lister("jobs", anyone).Placement(&grouped), lister("batches", anyone).Placement(&clustered)
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	queues := halogen.NewPage[preferences]("Queues", allowed).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) }).
		Placement(&clustered)
	as := sidebar(t, func(panel *halogen.Panel[staffer], preferences halogen.PanelPage[staffer]) *halogen.Panel[staffer] {
		return panel.Resources(jobs, batches).Pages(preferences, queues)
	})

	groups := as(1).Get("/admin/preferences").AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation")
	got := outline(groups)
	if !slices.Contains(strings.Split(got, " | "), "Operations: jobs") || !strings.Contains(got, "website") || strings.Contains(got, "batches") || strings.Contains(got, "queues") {
		t.Errorf("the sidebar is %q", got)
	}
	as(1).WithoutRedirects().Get("/admin/website").AssertRedirect("/admin/website/batches")
	as(1).Get("/admin/batches").AssertNotFound()
	as(1).Get("/admin/website/queues").AssertOK()
	as(1).Get("/admin/queues").AssertNotFound()
}

func TestTheBootRefusesWhatAClustersSubNavigationHasNoPlaceFor(t *testing.T) {
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	newPanel := func() *halogen.Panel[staffer] { return halogen.NewPanel("admin", allowed) }
	desk := halogen.NewCluster("Desk")
	newQueues := func() *halogen.Page[preferences, staffer] {
		return halogen.NewPage[preferences]("Queues", allowed).
			Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	}
	queues, inDeskPage := newQueues(), func() *halogen.Page[preferences, staffer] { return newQueues().Cluster(desk) }
	articles, inDesk := lister("articles", anyone), lister("articles", anyone).Cluster(desk)
	for want, panel := range map[string]*halogen.Panel[staffer]{
		`halogen: the desk/articles resource joins the admin panel's cluster "Desk" and the navigation group "Reading": a member of a cluster shows in the cluster's sub-navigation`: newPanel().
			Resources(lister("articles", anyone).Cluster(desk).NavigationGroup("Reading")),
		`halogen: the desk/queues page joins the admin panel's cluster "Desk" and the navigation group "Reading"`: newPanel().
			Pages(queues.Cluster(desk).NavigationGroup("Reading")),
		`halogen: the trends dashboard joins the admin panel's cluster "Desk" and the navigation group "Reading"`: newPanel().
			Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("trends").Cluster(desk).NavigationGroup("Reading")),
		`halogen: the desk/tags resource joins the admin panel's cluster "Desk", whose sub-navigation doesn't nest: drop its parent, the articles resource`: newPanel().
			Resources(articles, lister("tags", anyone).Cluster(desk).NavigationParentItem(articles)),
		`halogen: the desk/articles resource joins the admin panel's cluster "Desk", whose sub-navigation keeps its items' icons: drop its NavigationActiveIcon`: newPanel().
			Resources(lister("articles", anyone).Cluster(desk).NavigationActiveIcon("file-text")),
		`halogen: the desk/queues page joins the admin panel's cluster "Desk", whose sub-navigation doesn't nest: drop its parent, the articles resource`: newPanel().
			Resources(articles).Pages(inDeskPage().NavigationParentItem(articles)),
		`halogen: the desk/queues page joins the admin panel's cluster "Desk", whose sub-navigation keeps its items' icons: drop its NavigationActiveIcon`: newPanel().
			Pages(inDeskPage().NavigationActiveIcon("file-text")),
		`halogen: a navigation item names the desk/articles resource, which joins the cluster "Desk" and shows in its sub-navigation: name the cluster with navigation.NewClusterItem`: newPanel().
			Resources(inDesk).NavigationItems(navigation.NewResourceItem(inDesk)),
		`halogen: the tags resource's item is under the desk/articles resource's, which joins the cluster "Desk" and shows in its sub-navigation: nest it under another item`: newPanel().
			Resources(inDesk, lister("tags", anyone).NavigationParentItem(inDesk)),
	} {
		if err := panel.Check(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error %v doesn't say %q", err, want)
		}
	}
}

func TestTheBootRefusesAHomeDashboardInAClusterAndTwoClustersAtOneSlug(t *testing.T) {
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	for want, panel := range map[string]*halogen.Panel[staffer]{
		"a home dashboard cannot join a cluster": halogen.NewPanel("admin", allowed).
			Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("").Cluster(halogen.NewCluster("Desk"))),
		`halogen: the admin panel's clusters "Desk" and "Desk" share the slug "desk": give one another`: halogen.NewPanel("admin", allowed).
			Resources(lister("articles", anyone).Cluster(halogen.NewCluster("Desk")), lister("redirects", anyone).Cluster(halogen.NewCluster("Desk"))),
		`halogen: the admin panel's cluster "Desk" has the slug "Desk", which isn't in kebab case: set one with Slug, such as "desk"`: halogen.NewPanel("admin", allowed).
			Resources(lister("articles", anyone).Cluster(halogen.NewCluster("Desk").Slug("Desk"))),
	} {
		if err := panel.Check(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error %v doesn't say %q", err, want)
		}
	}
}
