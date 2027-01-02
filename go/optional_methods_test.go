package halogen_test

import (
	"context"
	"fmt"
	"runtime"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The declarations of this file have an optional method's name with another signature.

type seeds struct{}

func (seeds) ID() string                       { return "seeds" }
func (seeds) Schema() int                      { return schema.VersionNumber }
func (seeds) Register(*halogen.Panel[staffer]) {}
func (seeds) Install() error                   { return nil }
func (seeds) CheckSettings() string            { return "" }

type countDown struct{}

func (countDown) Name() string            { return "count-down" }
func (countDown) Authorize(staffer) error { return nil }
func (countDown) Handle(context.Context, *staffer, struct{}) (counted, error) {
	return counted{}, nil
}

type guardedSync struct{ syncClippings }

func (guardedSync) Authorize(context.Context, *staffer) error { return nil }

type datedClippings struct{ clippings }

func (datedClippings) Version(clipping) int { return 1 }

// A store may hold a client with a version and a check of its own.
type remoteClippings struct{ clippings }

func (remoteClippings) Version() string    { return "2026-11-04" }
func (remoteClippings) Exists(string) bool { return true }

func TestAnOptionalMethodOfAnotherSignatureStopsTheBoot(t *testing.T) {
	staff := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := func() *halogen.Panel[staffer] {
		return halogen.NewPanel("admin", staff).Renderer(halogentest.NewFixtureRenderer())
	}
	store := func(source halogen.TableSource[clipping, staffer]) *halogen.StoreResource[clipping, staffer] {
		return halogen.NewStoreResource(source, func(c *clipping) *string { return &c.Name }).
			Policy(halogen.Policy[clipping, staffer]{ViewAny: staff}).WithoutCreatePage().WithoutViewPage().WithoutEditPage().
			Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })
	}
	count := 0
	for want, panel := range map[string]*halogen.Panel[staffer]{
		"the admin panel's seeds plugin has an Install method that the panel can't call: give it the signature Install(app *laravel.Registrar) error": panel().Plugins(seeds{}),
		"the admin panel's seeds plugin has a CheckSettings method that the panel can't call: give it the signature CheckSettings() error":            panel().Plugins(seeds{}),
		"its handler count-down has an Authorize method that the panel can't call: give it the signature Authorize(ctx context.Context, user *halogen_test.staffer) error": panel().
			CustomPages(halogen.NewCustomPage(tallyPage{&count}).Handler(countDown{})),
		"datedClippings has a Version method that the panel can't call: give it the signature Version(record *halogen_test.clipping) string": panel().Resources(store(datedClippings{})),
	} {
		if err := panel.Check(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot fails with %v, without %q", err, want)
		}
	}
	if err := panel().Resources(store(remoteClippings{})).Check(); err != nil {
		t.Errorf("a store with a Version of its own fails the boot: %v", err)
	}
}

func TestAnActionOfThePanelsWithAnotherAuthorizeStopsTheBoot(t *testing.T) {
	ran := []string{}
	err := synced(action.NewPanelResourceAction[staffer](guardedSync{syncClippings{&ran}})).Check()
	want := "has an Authorize method that the panel can't call: give it the signature Authorize(ctx context.Context, user *halogen_test.staffer, slug string) error"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot fails with %v, without %q", err, want)
	}
}

// A test that fails keeps its message.
type failingTest struct {
	testing.TB
	message string
}

func (f *failingTest) Helper() {}

func (f *failingTest) Fatalf(format string, values ...any) {
	f.message = fmt.Sprintf(format, values...)
	runtime.Goexit()
}

func failureOf(t *testing.T, assert func(t testing.TB)) string {
	t.Helper()
	test, done := &failingTest{TB: t}, make(chan struct{})
	go func() {
		defer close(done)
		assert(test)
	}()
	<-done

	return test.message
}

func TestAHiddenActionIsOneThatThePanelDeclares(t *testing.T) {
	ran := []string{}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{synced(action.NewPanelResourceAction[staffer](syncClippings{&ran}))}})
	page := client.ActingAs(&staffer{ID: 1}).Get("/admin/clippings").AssertOK()

	want := "the clippings resource declares no action sink: it has edit, sync"
	for _, got := range []string{
		failureOf(t, func(t testing.TB) { halogentest.AssertHeaderActionHidden(t, page, "sink") }),
		failureOf(t, func(t testing.TB) { halogentest.ReadList(t, page).AssertRecordActionHidden("hanoi.png", "sink") }),
		failureOf(t, func(t testing.TB) { halogentest.ReadList(t, page).AssertBulkActionHidden("sink") }),
		failureOf(t, func(t testing.TB) { halogentest.ReadList(t, page).AssertBulkActionNotAllowed("hanoi.png", "sink") }),
	} {
		if got != want {
			t.Errorf("the assertion fails with %q, not %q", got, want)
		}
	}
	halogentest.ReadList(t, page).AssertRecordActionHidden("hanoi.png", "sync").AssertRecordActionHidden("hanoi.png", "delete").AssertBulkActionHidden("sync")
}

func synced(header action.Item) *halogen.Panel[staffer] {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}, versions: map[string]string{}}

	return halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutViewPage().WithoutCreatePage().RecordActions(action.NewEditAction()).ToolbarActions().EditHeaderActions()).
		ResourcesFunc(func(_ halogen.PanelResource[staffer], additions *halogen.ResourceAdditions[staffer]) *halogen.ResourceAdditions[staffer] {
			return additions.AddHeaderAction(header)
		})
}
