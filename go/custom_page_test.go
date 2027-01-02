package halogen_test

import (
	"context"
	"io"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// The pages of these tests are fixtures: a tally that an editor counts up
// by a handler and resets by a header action, and pages declared wrong.

type staffer struct {
	ID    int64  `json:"id"`
	Email string `json:"email"`
}

func (s staffer) AuthIdentifier() string  { return strconv.FormatInt(s.ID, 10) }
func (staffer) AuthPassword() string      { return "" }
func (staffer) AuthRememberToken() string { return "" }

type tallyProps struct {
	Count int `json:"count"`
	Step  int `json:"step"`
}

type tallyQuery struct {
	Step int `json:"step"`
}

type tallyPage struct{ count *int }

func (tallyPage) Component() string            { return "Tally" }
func (tallyPage) Slug() string                 { return "tally" }
func (tallyPage) Title(context.Context) string { return "Tally" }
func (tallyPage) Authorize(_ context.Context, u *staffer) error {
	return auth.Allow(u.Email != "guest@example.com")
}

func (t tallyPage) Props(_ context.Context, _ *staffer, query tallyQuery) (tallyProps, error) {
	return tallyProps{Count: *t.count, Step: max(query.Step, 1)}, nil
}

type countInput struct {
	By int `json:"by"`
}

func (in *countInput) Rules() validation.Rules {
	return validation.For(in, rule.Field(&in.By, rule.Required, rule.Min(1)))
}

type counted struct {
	Total int `json:"total"`
}

type countUp struct{ count *int }

func (countUp) Name() string { return "count-up" }

func (countUp) Authorize(_ context.Context, u *staffer) error {
	return auth.Allow(u.ID != 2)
}

func (c countUp) Handle(_ context.Context, _ *staffer, input countInput) (counted, error) {
	*c.count += input.By

	return counted{Total: *c.count}, nil
}

type resetTally struct{ count *int }

func (r resetTally) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Reset").CountBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
		if *r.count == 0 {
			return nil, nil
		}
		return &schema.NavigationBadge{Label: strconv.Itoa(*r.count)}, nil
	})
}

func (resetTally) Authorize(context.Context, *staffer) error { return nil }

func (r resetTally) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	*r.count = 0

	return action.Success("Reset."), nil
}

type printTally struct{ count *int }

func (printTally) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Downloads().RateLimit(rate.PerDay(2))
}

func (printTally) Authorize(context.Context, *staffer) error { return nil }

func (p printTally) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	if *p.count == 0 {
		return action.Danger("Nothing to print."), nil
	}

	return action.Download("tally.txt", func(w io.Writer) error {
		_, err := io.WriteString(w, strconv.Itoa(*p.count))
		return err
	}), nil
}

func tallyClient(t *testing.T, count *int) (*laraveltest.Client, func(who staffer) *webtest.Client) {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).CustomPages(
		halogen.NewCustomPage(tallyPage{count}).
			NavigationIcon("calculator").
			MaxContentWidth(schema.WidthFull).
			HeaderActions(action.NewPageAction(resetTally{count}), action.NewPageAction(printTally{count})).
			Handler(countUp{count}),
	).AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	return client, func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) })
	}
}

func TestACustomPageRendersItsPropsForTheQueryString(t *testing.T) {
	count := 4
	_, as := tallyClient(t, &count)

	page := as(staffer{ID: 1}).Get("/admin/tally?step=3").AssertOK().
		AssertInertia("Tally").
		AssertProp("title", "Tally").
		AssertProp("maxContentWidth", "full").
		AssertProp("props", map[string]any{"count": 4, "step": 3}).
		AssertProp("headerActions.0.name", "reset-tally").
		AssertProp("actionStates", map[string]any{"reset-tally": map[string]any{}, "print-tally": map[string]any{}})
	items := page.Prop[[]schema.NavigationGroup]("panel.navigation")
	if len(items) != 1 || len(items[0].Items) != 1 || items[0].Items[0].URL != "/admin/tally" || items[0].Items[0].Icon != "calculator" {
		t.Errorf("the sidebar is %+v", items)
	}
	// A step that isn't a number shows the first.
	as(staffer{ID: 1}).Get("/admin/tally?step=many").AssertOK().AssertProp("props.step", 1)

	as(staffer{ID: 1, Email: "guest@example.com"}).Get("/admin/tally").AssertStatus(http.StatusForbidden)
}

func TestAHeadersBadgeLoadsAfterItsCustomPage(t *testing.T) {
	count := 4
	_, as := tallyClient(t, &count)

	page := as(staffer{ID: 1}).Get("/admin/tally").AssertOK().
		AssertProp("headerActions.0.countBadge", true).
		AssertPropMissing("actionBadges").
		AssertDeferredIn("default", "actionBadges")
	page.ReloadOnly("actionBadges").AssertProp("actionBadges", map[string]any{"reset-tally": map[string]any{"label": "4"}})
	count = 0
	page.ReloadOnly("actionBadges").AssertProp("actionBadges", map[string]any{})
}

func TestACustomPagesHandlerAnswersItsOutputUnderBothAuthorizations(t *testing.T) {
	count := 4
	_, as := tallyClient(t, &count)
	editor := as(staffer{ID: 1})

	editor.PostJSON("/admin/tally/count-up", map[string]any{"by": 2}).AssertOK().AssertJSON(map[string]any{"total": 6})
	editor.PostJSON("/admin/tally/count-up", map[string]any{"by": 0}).AssertStatus(http.StatusUnprocessableEntity).AssertJSONPath("errors.by", []string{"The by field must be at least 1."})
	editor.PostJSON("/admin/tally/count-down", map[string]any{"by": 1}).AssertNotFound()
	as(staffer{ID: 2}).PostJSON("/admin/tally/count-up", map[string]any{"by": 1}).AssertForbidden()
	as(staffer{ID: 1, Email: "guest@example.com"}).PostJSON("/admin/tally/count-up", map[string]any{"by": 1}).AssertForbidden()
	if count != 6 {
		t.Errorf("the tally is %d", count)
	}
}

// The page, its header action and its handler go by their own types, whose Authorize each is.
func TestACustomPagesAbilitiesGoByTheirTypes(t *testing.T) {
	count := 0
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(renderer).CustomPages(
		halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewPageAction(resetTally{&count})).Handler(countUp{&count}),
	).AssetModules(testModule(renderer).Pages("Tally"))
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	var listed []string
	for _, ability := range panel.Abilities(t.Context()) {
		if ability.Subject == halogen.AbilitySubjectPage && ability.Slug == "tally" {
			listed = append(listed, ability.Name)
		}
	}
	if want := []string{"TallyPage::authorize", "ResetTally::authorize", "CountUp::authorize"}; !slices.Equal(listed, want) {
		t.Errorf("the page lists %v, want %v", listed, want)
	}
}

func TestACustomPagesHeaderActionRunsAtThePage(t *testing.T) {
	count := 4
	_, as := tallyClient(t, &count)

	as(staffer{ID: 1}).WithoutRedirects().WithHeader("Referer", "/admin/tally").
		PostJSON("/admin/tally/actions/reset-tally", map[string]any{}).
		AssertRedirect("/admin/tally")
	if count != 0 {
		t.Errorf("the tally is %d", count)
	}
	as(staffer{ID: 1}).PostJSON("/admin/tally/actions/archive", map[string]any{}).AssertNotFound()
}

func manual() *action.PageURLAction {
	return action.NewPageURLAction("Manual").OpenURLInNewTab().
		URLFunc(func(_ context.Context, u *staffer) (string, error) {
			if u.ID == 3 {
				return "javascript:alert(1)", nil
			}
			return "https://example.com/manual", nil
		}).
		VisibleFor(func() auth.Ability[staffer] {
			return func(_ context.Context, u *staffer) error { return auth.Allow(u.ID != 2) }
		})
}

func TestAPagesHeaderLinksAlone(t *testing.T) {
	count := 4
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(renderer).
		CustomPages(halogen.NewCustomPage(tallyPage{&count}).HeaderActions(manual(), action.NewActionGroup(action.NewPageAction(resetTally{&count}), manual().Label("More")))).
		AssetModules(testModule(renderer).Pages("Tally"))
	if err := panel.Check(); err == nil || !strings.Contains(err.Error(), "its header actions hold the manual action twice: show it once") {
		t.Errorf("the boot error is %v", err)
	}

	panel = halogen.NewPanel("admin", staffersOnly).Renderer(renderer).
		CustomPages(halogen.NewCustomPage(tallyPage{&count}).HeaderActions(manual(), action.NewPageAction(resetTally{&count}))).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("reports").Title("Reports").HeaderActions(action.NewActionGroup(manual()))).
		Pages(halogen.NewPage[greeting]("Greetings", staffersOnly).HeaderActions(manual())).
		AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	as := func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) })
	}
	link := map[string]any{"url": "https://example.com/manual"}

	page := as(1).Get("/admin/tally").AssertOK().
		AssertProp("headerActions.0.name", "manual").
		AssertProp("headerActions.0.openUrlInNewTab", true).
		AssertProp("actionStates", map[string]any{"manual": link, "reset-tally": map[string]any{}})
	page.AssertPropMissing("headerActions.0.resourceAction")
	as(1).Get("/admin/reports").AssertOK().AssertProp("dashboard.headerActions.0.group.0.name", "manual").AssertProp("actionStates.manual", link)
	as(1).Get("/admin/greetings").AssertOK().AssertProp("page.headerActions.0.name", "manual").AssertProp("actionStates.manual", link)
	for _, id := range []int64{2, 3} {
		as(id).Get("/admin/tally").AssertOK().AssertProp("actionStates", map[string]any{"reset-tally": map[string]any{}})
	}
	for _, path := range []string{"tally", "reports", "greetings"} {
		as(1).PostJSON("/admin/"+path+"/actions/manual", map[string]any{}).AssertNotFound()
	}
}

func TestAURLActionKeepsToTheHeaderThatItIsDeclaredFor(t *testing.T) {
	count := 0
	link := func(context.Context, *staffer) (string, error) { return "/", nil }
	for want, panel := range map[string]*halogen.Panel[staffer]{
		"its header actions hold the pending action, whose URL isn't a page's: declare it with action.NewPageURLAction": halogen.NewPanel("admin", staffersOnly).
			CustomPages(halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewResourceURLAction("Pending").URLFunc(link))),
		"its list's header actions hold the manual action, which opens a URL from a page's header": halogen.NewPanel("admin", staffersOnly).
			Resources(lister("articles", anyone).IndexHeaderActions(manual())),
		"its record actions hold the manual action, which opens a URL from a page's header": halogen.NewPanel("admin", staffersOnly).
			Resources(lister("articles", anyone).RecordActions(manual())),
	} {
		if err := panel.Check(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error %v doesn't say %q", err, want)
		}
	}
}

// The application has no database, so a download that opened the panel's transaction would fail.
func TestACustomPagesDownloadRunsOnceAtItsLinkForItsUser(t *testing.T) {
	count := 4
	_, as := tallyClient(t, &count)
	link := func() string {
		return as(staffer{ID: 1}).WithoutRedirects().WithHeader("Referer", "/admin/tally").
			PostJSON("/admin/tally/actions/print-tally", map[string]any{}).AssertStatus(http.StatusFound).Header.Get("Location")
	}

	first := link()
	as(staffer{ID: 2}).Get(first).AssertNotFound()
	as(staffer{ID: 1, Email: "guest@example.com"}).Get(first).AssertForbidden()
	as(staffer{ID: 1}).Get(strings.Replace(first, "signature=", "signature=0", 1)).AssertForbidden()
	if file := as(staffer{ID: 1}).Get(first).AssertOK().AssertDownload("tally.txt"); string(file.Body) != "4" {
		t.Errorf("the file reads %q", file.Body)
	}
	as(staffer{ID: 1}).Get(first).AssertNotFound()

	count = 0
	as(staffer{ID: 1}).WithoutRedirects().WithHeader("Referer", "/admin/tally").Get(link()).AssertRedirect("/admin/tally")
	as(staffer{ID: 1}).Get(link()).AssertStatus(http.StatusTooManyRequests)
}

type misnamed struct{}

func (misnamed) Component() string                                 { return "Halogen/Tally" }
func (misnamed) Slug() string                                      { return "Tally_Page" }
func (misnamed) Title(context.Context) string                      { return "Tally" }
func (misnamed) Authorize(context.Context, *staffer) error         { return nil }
func (misnamed) Props(context.Context, *staffer, int) (int, error) { return 0, nil }

type namedActions struct{ countUp }

func (namedActions) Name() string { return "actions" }

type badlyNamed struct{ countUp }

func (badlyNamed) Name() string { return "Count_Up" }

type pingPartners struct {
	calls   *int
	outside bool
}

func (p pingPartners) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	if p.outside {
		return d.WithoutDatabaseTransactions()
	}

	return d.Name("ping-in-a-transaction")
}

func (pingPartners) Authorize(context.Context, *staffer) error { return nil }

func (p pingPartners) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	*p.calls++

	return action.Success("The partners answered."), nil
}

// The application has no database, so an action that takes the panel's
// transaction fails before it runs.
func TestAnActionRunsOutsideThePanelsTransactionWhenItSaysSo(t *testing.T) {
	count, calls := 0, 0
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(renderer).
		DatabaseTransactions().
		CustomPages(halogen.NewCustomPage(tallyPage{&count}).HeaderActions(
			action.NewPageAction(pingPartners{calls: &calls, outside: true}),
			action.NewPageAction(pingPartners{calls: &calls}),
		)).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(pingPartners{calls: &calls, outside: true}))).
		AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	as := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).WithoutRedirects()

	for want, url := range []string{"/admin/tally/actions/ping-partners", "/admin/user-menu/actions/ping-partners"} {
		as.WithHeader("Referer", "/admin/tally").PostJSON(url, map[string]any{}).AssertRedirect("/admin/tally")
		if calls != want+1 {
			t.Errorf("after %s the partners were called %d times", url, calls)
		}
	}
	as.PostJSON("/admin/tally/actions/ping-in-a-transaction", map[string]any{}).AssertStatus(http.StatusInternalServerError)
	if calls != 2 {
		t.Errorf("the action ran in a transaction that can't open: %d calls", calls)
	}
}

func TestACustomPagesMistakesStopTheBoot(t *testing.T) {
	count := 0
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).CustomPages(
		halogen.NewCustomPage(misnamed{}),
		halogen.NewCustomPage(tallyPage{&count}).
			Handler(countUp{&count}).
			Handler(countUp{&count}).
			Handler(namedActions{}).
			Handler(badlyNamed{}),
	)}})
	if err == nil {
		t.Fatal("the application started")
	}
	message := err.Error()
	for _, want := range []string{
		"halogen: the admin panel's Tally_Page page: its query string's parameters, of type int, aren't a struct: take struct{} for none",
		`halogen: the admin panel's Tally_Page page: its slug "Tally_Page" isn't in kebab case`,
		"halogen: the admin panel's Tally_Page page: its component Halogen/Tally is in Halogen's own Halogen/ namespace",
		"halogen: the admin panel's tally page: its handler count-up is added twice: add it once",
		"halogen: the admin panel's tally page: its handler name actions is the header actions' path",
		`halogen: the admin panel's tally page: its handler name "Count_Up" isn't one kebab-case path segment`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
