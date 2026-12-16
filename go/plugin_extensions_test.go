package halogen_test

import (
	"context"
	"errors"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

type reportsPlugin struct {
	calls  *[]string
	module *halogen.AssetModule
}

func (reportsPlugin) ID() string  { return "reports" }
func (reportsPlugin) Schema() int { return schema.VersionNumber }
func (p reportsPlugin) Register(panel *halogen.Panel[member]) {
	if p.module != nil {
		panel.AssetModules(p.module)
	}
	panel.Routes(func(route *routing.Router) {
		route.Get("/status", func(*web.Request) *web.Response { return web.JSON(true) })
	}).AuthenticatedRoutes(func(route *routing.Router) {
		route.Get("/reports", func(*web.Request) *web.Response { return web.JSON(true) })
	})
}
func (p reportsPlugin) CheckSettings() error {
	if p.calls == nil {
		return errors.New("missing reports settings")
	}
	return nil
}
func (p reportsPlugin) Boot(_ *laravel.Registrar, panel halogen.PanelInfo) error {
	*p.calls = append(*p.calls, "reports"+panel.Path)
	return nil
}

func TestPluginBootAndPanelExtensions(t *testing.T) {
	var calls []string
	client := languagesClient(t, func(p *halogen.Panel[member]) *halogen.Panel[member] {
		return p.BrandName("The Forge").OnBoot(func(panel halogen.PanelInfo) error {
			calls = append(calls, panel.BrandName)
			return nil
		}).Plugins(reportsPlugin{calls: &calls}).Stylesheet("https://styles.example.org/print.css").
			Stylesheet("https://styles.example.org/print.css").
			ContentSecurityPolicy(halogen.DirectiveStyleSrc, "https://styles.example.org")
	})
	if !slices.Equal(calls, []string{"reports/admin", "The Forge"}) {
		t.Fatalf("boot order: %v", calls)
	}
	body := client.Get("/admin/login").AssertOK().Body
	if strings.Count(body, "https://styles.example.org/print.css") != 1 || strings.Index(body, "app.css") >= strings.Index(body, "https://styles.example.org/print.css") {
		t.Fatal("missing or misplaced panel stylesheet")
	}
	client.Get("/admin/status").AssertOK().AssertJSON(true)
	client.WithoutRedirects().Get("/admin/reports").AssertRedirect("/admin/login")
	client.ActingAs(&member{ID: 1}).Get("/admin/reports").AssertOK().AssertJSON(true)
}

func TestPluginSettingsStylesheetsAndBundleAreCheckedTogether(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	module := testModule(renderer).Components("BannerNotice").Schema(schema.VersionNumber + 1)
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		Plugins(reportsPlugin{module: module}).
		Stylesheet("https://styles.example.org/print.css").Stylesheet("/../private.css")
	err := panel.Check()
	for _, want := range []string{"missing reports settings", "style-src", "/../private.css", "asset module", "lists version 2"} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("missing %q in %v", want, err)
		}
	}
}

// Its Boot has 0.3's signature.
type staleBootPlugin struct{}

func (staleBootPlugin) ID() string                      { return "stale" }
func (staleBootPlugin) Schema() int                     { return schema.VersionNumber }
func (staleBootPlugin) Register(*halogen.Panel[member]) {}
func (staleBootPlugin) Boot(halogen.PanelInfo) error    { return nil }

func TestABootThatThePanelCantCallStopsTheBoot(t *testing.T) {
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Plugins(staleBootPlugin{})
	want := "the admin panel's stale plugin has a Boot method that the panel can't call: give it the signature Boot(app *laravel.Registrar, panel halogen.PanelInfo) error"
	if err := panel.Check(); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the panel checks %v, want %q", err, want)
	}
}
