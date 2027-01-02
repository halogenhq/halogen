package halogen_test

import (
	"context"
	"fmt"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

type lotProps struct {
	Lot      int64  `json:"lot"`
	WeighURL string `json:"weighUrl"`
	NextURL  string `json:"nextUrl"`
}

// Nobody opens lot 9, and the guest opens lot 1 alone.
type lotPage struct{ slug string }

func (lotPage) Component() string { return "Tally" }
func (p lotPage) Slug() string    { return p.slug }

func (lotPage) Title(ctx context.Context) string {
	lot, _ := halogen.PathValue[int64](ctx, "lot")

	return fmt.Sprintf("Lot %d", lot)
}

func (lotPage) Authorize(ctx context.Context, u *staffer) error {
	lot, err := halogen.PathValue[int64](ctx, "lot")
	if err != nil {
		return err
	}

	return auth.Allow(lot != 9 && (u.ID == 1 || lot == 1))
}

func (p lotPage) Props(ctx context.Context, _ *staffer, _ struct{}) (lotProps, error) {
	lot, err := halogen.PathValue[int64](ctx, "lot")
	if err != nil {
		return lotProps{}, err
	}
	weigh, err := halogen.HandlerURL(ctx, p, weighLot{})
	if err != nil {
		return lotProps{}, err
	}
	next, err := halogen.PageURL(ctx, p, "lot", lot+1)

	return lotProps{Lot: lot, WeighURL: weigh, NextURL: next}, err
}

type weighLot struct{}

func (weighLot) Name() string { return "weigh" }

func (weighLot) Handle(ctx context.Context, _ *staffer, _ struct{}) (counted, error) {
	lot, err := halogen.PathValue[int64](ctx, "lot")

	return counted{Total: int(lot)}, err
}

type sealLot struct{ sealed *int64 }

func (sealLot) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Seal")
}

func (sealLot) Authorize(context.Context, *staffer) error { return nil }

func (s sealLot) Handle(ctx context.Context, _ *staffer, _ struct{}) (*action.Result, error) {
	lot, err := halogen.PathValue[int64](ctx, "lot")
	*s.sealed = lot

	return action.Success("Sealed"), err
}

func lotPanel() *halogen.Panel[staffer] {
	renderer := halogentest.NewFixtureRenderer()

	return halogen.NewPanel("admin", staffersOnly).Renderer(renderer).AssetModules(testModule(renderer).Pages("Tally"))
}

func lotClient(t *testing.T, panel *halogen.Panel[staffer]) func(id int64) *webtest.Client {
	t.Helper()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	return func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) })
	}
}

func TestACustomPageReadsTheValueInItsAddress(t *testing.T) {
	count, sealed := 4, int64(0)
	as := lotClient(t, lotPanel().CustomPages(
		halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewPageAction(resetTally{&count})).Handler(countUp{&count}),
		halogen.NewCustomPage(lotPage{"tally/{lot}"}).Handler(weighLot{}).
			HeaderActions(action.NewPageAction(sealLot{&sealed}), action.NewPageAction(printTally{&count}), manual()),
		halogen.NewCustomPage(lotPage{"tally/{lot}/scale"}).Handler(weighLot{}).HeaderActions(action.NewPageAction(sealLot{&sealed})),
	))

	page := as(1).Get("/admin/tally/7").AssertOK().
		AssertInertia("Tally").
		AssertProp("title", "Lot 7").
		AssertProp("props", map[string]any{"lot": 7, "weighUrl": "http://example.com/admin/tally/7/weigh", "nextUrl": "http://example.com/admin/tally/8"}).
		AssertProp("breadcrumbs", []any{map[string]any{"title": "Tally", "url": "/admin/tally"}, map[string]any{"title": "Lot 7"}})
	items := page.Prop[[]schema.NavigationGroup]("panel.navigation")
	if len(items) != 1 || len(items[0].Items) != 1 || items[0].Items[0].ActivePattern != "/admin/tally*" {
		t.Errorf("the sidebar is %+v", items)
	}
	as(1).Get("/admin/tally/7/scale").AssertOK().AssertProp("breadcrumbs.0.title", "Tally")

	as(1).PostJSON("/admin/tally/7/weigh", map[string]any{}).AssertOK().AssertJSON(map[string]any{"total": 7})
	as(1).PostJSON("/admin/tally/7/scale/weigh", map[string]any{}).AssertOK().AssertJSON(map[string]any{"total": 7})
	as(1).WithoutRedirects().PostJSON("/admin/tally/7/actions/seal-lot", map[string]any{}).AssertRedirect("/admin/tally/7")
	if sealed != 7 {
		t.Errorf("the action sealed lot %d", sealed)
	}
	link := as(1).WithoutRedirects().PostJSON("/admin/tally/7/actions/print-tally", map[string]any{}).Header.Get("Location")
	as(1).Get(strings.Replace(link, "/tally/7/", "/tally/8/", 1)).AssertForbidden()
	as(1).Get(link).AssertOK().AssertDownload("tally.txt")
	for _, name := range []string{"manual", "archive"} {
		as(1).PostJSON("/admin/tally/7/actions/"+name, map[string]any{}).AssertNotFound()
	}

	sealed = 0
	for _, address := range []string{"/admin/tally/seven", "/admin/tally/null", "/admin/tally/1.5"} {
		as(1).Get(address).AssertNotFound()
		as(1).PostJSON(address+"/weigh", map[string]any{}).AssertNotFound()
		as(1).PostJSON(address+"/actions/seal-lot", map[string]any{}).AssertNotFound()
	}
	as(2).Get("/admin/tally/1").AssertOK()
	for id, address := range map[int64]string{1: "/admin/tally/9", 2: "/admin/tally/7"} {
		as(id).Get(address).AssertForbidden()
		as(id).PostJSON(address+"/weigh", map[string]any{}).AssertForbidden()
		as(id).PostJSON(address+"/actions/seal-lot", map[string]any{}).AssertForbidden()
	}
	if sealed != 0 {
		t.Errorf("a refused run sealed lot %d", sealed)
	}
}

func TestACustomPageWithAValueKeepsToItsCluster(t *testing.T) {
	count := 4
	desk := halogen.NewCluster("Desk")
	as := lotClient(t, lotPanel().CustomPages(
		halogen.NewCustomPage(tallyPage{&count}).Cluster(desk),
		halogen.NewCustomPage(lotPage{"tally/{lot}"}).Cluster(desk).Handler(weighLot{}),
	))

	as(1).Get("/admin/desk/tally/7").AssertOK().
		AssertProp("props.nextUrl", "http://example.com/admin/desk/tally/8").
		AssertProp("props.weighUrl", "http://example.com/admin/desk/tally/7/weigh").
		AssertProp("breadcrumbs", []any{
			map[string]any{"title": "Desk", "url": "/admin/desk"}, map[string]any{"title": "Tally", "url": "/admin/desk/tally"}, map[string]any{"title": "Lot 7"},
		}).
		AssertProp("subNavigation.0.isActive", true).
		AssertPropMissing("subNavigation.1")
}

type lotPhoto struct {
	Photo *string `json:"photo"`
}

type photographLot struct{}

func (photographLot) Definition(d *action.Definition[struct{}, lotPhoto]) *action.Definition[struct{}, lotPhoto] {
	return d.Schema(func(in *lotPhoto) []form.Component { return []form.Component{form.NewFileUpload(&in.Photo)} })
}

func (photographLot) Authorize(context.Context, *staffer) error { return nil }

func (photographLot) Handle(context.Context, *staffer, lotPhoto) (*action.Result, error) {
	return nil, nil
}

type countLot struct{}

func (countLot) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Queued()
}

func (countLot) Authorize(context.Context, *staffer) error { return nil }

func (countLot) Handle(context.Context, *staffer, struct{}) (*action.Result, error) { return nil, nil }

func TestTheBootRefusesAnAddressThatAPageCantHave(t *testing.T) {
	page := func(slug string) *halogen.CustomPage[staffer] { return halogen.NewCustomPage(lotPage{slug}) }
	for want, panel := range map[string]*halogen.Panel[staffer]{
		"its slug {lot} starts with a value":                       lotPanel().CustomPages(page("{lot}")),
		"its slug lots/{lot}/{lot} names the value {lot} twice":    lotPanel().CustomPages(page("lots/{lot}/{lot}")),
		"its slug lots/{lot:code} reads a model's field":           lotPanel().CustomPages(page("lots/{lot:code}")),
		"its slug lots/{lot?} names a value {lot?}, which isn't":   lotPanel().CustomPages(page("lots/{lot?}")),
		"its slug lots/{tenant} names a value {tenant}, which the": lotPanel().CustomPages(page("lots/{tenant}")),
		"page is under the articles resource, whose records take that path: make it a page of the record with NewRecordPage": lotPanel().
			Resources(lister("articles", anyone)).CustomPages(page("articles/{lot}")),
		"lots/{lot} page and its lots/{code} page answer one address": lotPanel().CustomPages(page("lots/{code}"), page("lots/{lot}")),
		"lots/new/{lot} page and its lots/{lot}/log page answer one address": lotPanel().
			CustomPages(page("lots/{lot}/log"), page("lots/new/{lot}")),
		"its slug lots/{lot} holds a value, which an item in the sidebar has none of: drop NavigationIcon": lotPanel().
			CustomPages(page("lots/{lot}").NavigationIcon("file")),
		"its header actions hold the photograph-lot action, whose modal uploads files": lotPanel().
			CustomPages(page("lots/{lot}").HeaderActions(action.NewPageAction(photographLot{}))),
		"its header actions hold the count-lot action, which runs on the queue": lotPanel().
			CustomPages(page("lots/{lot}").HeaderActions(action.NewPageAction(countLot{}))),
	} {
		if err := panel.Check(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error %v doesn't say %q", err, want)
		}
	}
	if err := lotPanel().CustomPages(page("lots/{lot}"), page("lots/new"), page("lots/{lot}/log")).Check(); err != nil {
		t.Errorf("a fixed segment beside a value stops the boot: %v", err)
	}
}
