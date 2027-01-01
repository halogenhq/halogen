package halogen_test

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"sync"
	"testing"
	"testing/fstest"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/queue"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// Two panels add it with values of their own, and it installs its migration and its configuration once.
type library struct {
	limit    int
	installs *int
	booted   *halogen.PanelInfo
	// What each panel's value read of the deployment as it booted.
	boots *[]string
	// The panel and the plugin's limit that each of its jobs read.
	jobs *[]string
}

// It reads the panel whose request dispatched it, and that panel's plugin.
type libraryJob struct{}

func (libraryJob) Handle(ctx context.Context) error {
	plugin, err := halogen.PluginOf[*library](ctx)
	if err != nil {
		return err
	}
	panel := halogen.For[member]().CurrentPanel(ctx)
	if panel == nil {
		return errors.New("the job has no current panel")
	}
	*plugin.jobs = append(*plugin.jobs, fmt.Sprintf("%s %d", panel.ID(), plugin.limit))
	return nil
}

// It keeps its jobs until the worker takes them, which then run with the context that their payload carries alone.
type heldQueue struct {
	mu       sync.Mutex
	payloads [][]byte
}

func (q *heldQueue) Push(_ context.Context, _ string, payload []byte, _ time.Duration) error {
	q.mu.Lock()
	defer q.mu.Unlock()
	q.payloads = append(q.payloads, payload)
	return nil
}

func (q *heldQueue) Reserve(context.Context, []string) (queue.Reserved, error) {
	q.mu.Lock()
	defer q.mu.Unlock()
	if len(q.payloads) == 0 {
		return nil, nil
	}
	job := heldJob{q.payloads[0]}
	q.payloads = q.payloads[1:]
	return job, nil
}

func (q *heldQueue) Clear(context.Context, string) (int64, error) {
	q.mu.Lock()
	defer q.mu.Unlock()
	cleared := int64(len(q.payloads))
	q.payloads = nil
	return cleared, nil
}

type heldJob struct{ payload []byte }

func (heldJob) Queue() string                                        { return "default" }
func (j heldJob) Payload() []byte                                    { return j.payload }
func (heldJob) Attempts() int                                        { return 1 }
func (heldJob) Renew(context.Context) (bool, error)                  { return true, nil }
func (heldJob) Delete(context.Context) (bool, error)                 { return true, nil }
func (heldJob) Release(context.Context, time.Duration) (bool, error) { return true, nil }

type libraryConfig struct{ status int }

func (*library) ID() string  { return "library" }
func (*library) Schema() int { return schema.VersionNumber }
func (s *library) Register(panel *halogen.Panel[member]) {
	panel.Routes(func(route *routing.Router) {
		route.Get("/library", func(r *web.Request) *web.Response {
			plugin, err := halogen.PluginOf[*library](r)
			if err != nil {
				return web.JSON(err.Error())
			}
			return web.JSON([]int{plugin.limit, laravel.ServicesOf[*libraryConfig](r).status})
		})
		route.Get("/library/job", func(r *web.Request) *web.Response {
			if _, err := queue.Dispatch(r, libraryJob{}); err != nil {
				return web.Fail(err)
			}
			return web.JSON(true)
		})
	})
}
func (s *library) Install(app *laravel.Registrar) error {
	*s.installs++
	app.Services(&libraryConfig{status: app.Env().Int("LIBRARY_STATUS", 301)})
	app.Migrations(db.Migration{Name: "2026_12_13_000000_create_libraries_table", Run: func(context.Context) error { return nil }})
	app.Jobs(libraryJob{})
	return nil
}
func (s *library) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	if s.booted != nil {
		*s.booted = panel
	}
	if s.boots != nil {
		*s.boots = append(*s.boots, panel.ID+" "+app.Env().String("LIBRARY_STATUS", "301"))
	}
	return nil
}

func TestAPluginInstallsOnceWithEachPanelsOwnValue(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	installs := 0
	var booted halogen.PanelInfo
	var boots []string
	options := laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
			ContentLocale("zh_TW", "Chinese").
			Plugins(&library{limit: 3, installs: &installs, booted: &booted, boots: &boots}),
		halogen.NewPanel("write", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
			Plugins(&library{limit: 5, installs: &installs, boots: &boots}),
	}}
	client := laraveltest.New(t, options)
	if installs != 1 {
		t.Errorf("the plugin installed %d times in one application", installs)
	}
	// The value that didn't install boots with the deployment's settings too.
	if !slices.Equal(boots, []string{"admin 301", "write 301"}) {
		t.Errorf("the panels' values booted with %v", boots)
	}
	client.Get("/admin/library").AssertOK().AssertJSON([]int{3, 301})
	client.Get("/write/library").AssertOK().AssertJSON([]int{5, 301})
	outside, err := halogen.PluginOf[*library](client.Context())
	if err != nil || outside.limit != 3 {
		t.Errorf("outside a request, PluginOf reads %v, %v: want the first panel's", outside, err)
	}
	if _, err := halogen.PluginOf[*reportsPlugin](client.Context()); err == nil {
		t.Error("PluginOf finds a plugin that no panel added")
	}
	if booted.ID != "admin" || booted.Renderer == nil || booted.Renderer.Bundle().ID != "fixture" || booted.Locale != "en" || !booted.HasPlugin("library") || booted.HasTenancy() {
		t.Errorf("the plugin's boot read %+v", booted)
	}
	if content := booted.ContentLocales; len(content) != 1 || content[0].Code != "zh-TW" || content[0].Label.English() != "Chinese" {
		t.Errorf("the plugin's boot read the content locales %+v", content)
	}

	migrations, err := laravel.Migrations(options)
	if err != nil {
		t.Fatal(err)
	}
	if !slices.ContainsFunc(migrations, func(m db.Migration) bool { return m.Name == "2026_12_13_000000_create_libraries_table" }) {
		t.Error("the plugin's migration isn't the application's")
	}
	if installs != 2 {
		t.Errorf("collecting the migrations installed the plugin %d times in all, want once more", installs)
	}
}

func TestAJobReadsThePanelWhoseRequestDispatchedItAndItsPlugin(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	allow := func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }
	var jobs []string
	options := laravel.Options{
		Packages: []laravel.Package{
			halogen.NewPanel("admin", allow).Renderer(renderer).Plugins(&library{limit: 3, installs: new(int), jobs: &jobs}),
			halogen.NewPanel("write", allow).Renderer(renderer).Plugins(&library{limit: 5, installs: new(int), jobs: &jobs}),
		},
		QueueConnections: map[string]queue.Connection{"held": {Driver: &heldQueue{}}},
	}
	client := laraveltest.New(t, options, laraveltest.Queue("held"))

	client.Get("/write/library/job").AssertOK()
	if len(jobs) != 0 {
		t.Fatalf("the job ran as the request dispatched it: %v", jobs)
	}
	// The worker's job has no request: the write panel and its plugin, not the first panel's.
	client.Command("queue:work --stop-when-empty").AssertSuccessful()
	if !slices.Equal(jobs, []string{"write 5"}) {
		t.Errorf("the job read %v, want the write panel and its plugin's limit 5", jobs)
	}
}

// Its deployment's settings don't hold.
type failingInstall struct{}

func (failingInstall) ID() string                      { return "failing" }
func (failingInstall) Schema() int                     { return schema.VersionNumber }
func (failingInstall) Register(*halogen.Panel[member]) {}
func (failingInstall) Install(*laravel.Registrar) error {
	return errors.New("FAILING_KEY isn't set")
}

func TestAPluginsInstallErrorStopsTheApplication(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).Plugins(failingInstall{}),
	}})
	if want := "halogen: the admin panel's failing plugin: FAILING_KEY isn't set"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the application starts without %q: %v", want, err)
	}
}

func TestAPanelKnowsItsPlugins(t *testing.T) {
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Plugins(&library{installs: new(int)})
	if !panel.HasPlugin[*library]() || panel.HasPlugin[failingInstall]() {
		t.Error("HasPlugin doesn't tell the panel's plugins")
	}
	if ids := panel.PluginIDs(); !slices.Equal(ids, []string{"library"}) {
		t.Errorf("PluginIDs is %v", ids)
	}
}

// It sets settings of one value.
type house struct{ id string }

func (h house) ID() string { return h.id }
func (house) Schema() int  { return schema.VersionNumber }
func (house) Register(panel *halogen.Panel[user]) {
	panel.Density(schema.DensityCompact).BrandName("House").
		Colors(halogen.NewColors().Primary("#0055aa"))
}

func TestAPluginAddsToTheHostsSettingsAndNeverOverwritesThem(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Density(schema.DensityComfortable).
		Plugins(house{"house"}, house{"brand"}).BrandName("The Forge"))
	for _, want := range []string{
		"halogen: the admin panel: the house plugin: it sets Density, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own",
		"halogen: the admin panel: the brand plugin: it sets Colors, which the house plugin sets as well: keep one, by configuring one plugin without its own",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
	if strings.Contains(message, "the house plugin: it sets BrandName") {
		t.Errorf("a setting that the host sets after the plugin is the plugin's problem:\n%s", message)
	}
}

func TestAPluginsModuleNamesItsRendererByID(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	module := func(target halogen.ModuleTarget) *halogen.AssetModule {
		return halogen.NewEmbeddedAssetModule(target, "banner", fstest.MapFS{"banner.js": {Data: []byte("export {};\n")}}, "banner.js").
			Components("BannerNotice").Schema(schema.VersionNumber)
	}
	panel := halogen.NewPanel("admin", everyone).Renderer(renderer).
		Plugins(banner{[]*halogen.AssetModule{module(halogen.RendererID("fixture")), module(halogen.RendererID("other"))}})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	if modules := client.Get("/admin/login").AssertOK().Prop[[]schema.AssetModule]("panel.assetModules"); len(modules) != 1 || !strings.Contains(modules[0].URL, "/vendor/banner/banner.js?id=") {
		t.Errorf("the panel loads the modules %v, want the one for its renderer alone", modules)
	}

	err := halogen.NewPanel("admin", everyone).Renderer(renderer).
		Plugins(banner{[]*halogen.AssetModule{module(halogen.RendererID("Re act"))}}).Check()
	if want := `the asset module banner/banner.js is written for the renderer "Re act", which isn't a renderer's ID`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
	}
}
