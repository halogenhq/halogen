package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The plugins of these tests are fixtures of misuse: plugins that collide,
// that were built for another schema, whose additions don't boot, or that
// loosen the host's security.

type redirects struct {
	schema int
}

func (redirects) ID() string    { return "redirects" }
func (r redirects) Schema() int { return max(r.schema, 1) }
func (r redirects) Register(panel *halogen.Panel[user]) {
	broken := ""
	panel.Resources(panels.NewResource[post]().Policy(open[post]()).
		Form(func(*post) *form.Form { return form.New(form.NewTextInput(&broken)) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }))
	panel.RenderHooks(panels.NewRenderHook(schema.RenderHookBodyEnd, "redirects-banner"))
	panel.ContentSecurityPolicyReportTo("https://reports.example.com/csp")
}

type otherRedirects struct{}

func (otherRedirects) ID() string                    { return "redirects" }
func (otherRedirects) Schema() int                   { return 1 }
func (otherRedirects) Register(*halogen.Panel[user]) {}

type snakePlugin struct{}

func (snakePlugin) ID() string                    { return "Seo_Tools" }
func (snakePlugin) Schema() int                   { return 1 }
func (snakePlugin) Register(*halogen.Panel[user]) {}

func TestAPluginsProblemsNameThePlugin(t *testing.T) {
	panel := halogen.NewPanel("admin", everyone).
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://cdn.example.com").
		ContentSecurityPolicyReportToPanel().
		Plugins(redirects{})

	message := boot(t, panel)
	for _, want := range []string{
		"halogen: the admin panel's redirects plugin's posts resource: its form: the form's component 1: a field of type string isn't a column of post",
		"halogen: the admin panel's redirects plugin's render hook bodyEnd's redirects-banner has no props",
		"halogen: the admin panel: the redirects plugin: it sets ContentSecurityPolicyReportTo, which the panel sets as well",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesPluginsThatCollideOrWereBuiltForAnotherSchema(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Plugins(redirects{schema: 2}, redirects{}, otherRedirects{}, snakePlugin{}))
	for _, want := range []string{
		"the redirects plugin (halogen_test.redirects) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1",
		"the redirects plugin (halogen_test.redirects) is added twice: add it once",
		"the plugins halogen_test.redirects and halogen_test.otherRedirects share the ID redirects: give each its own",
		`the plugin halogen_test.snakePlugin's ID "Seo_Tools" isn't in kebab case`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
	if strings.Contains(message, "posts resource") {
		t.Errorf("a plugin built for another schema added its resource:\n%s", message)
	}
}

type reports struct{ slug string }

func (reports) Component() string                      { return "Reports" }
func (r reports) Slug() string                         { return r.slug }
func (reports) Title(context.Context) string           { return "Reports" }
func (reports) Authorize(context.Context, *user) error { return nil }
func (reports) Props(context.Context, *user, struct{}) (struct{}, error) {
	return struct{}{}, nil
}

func TestAPanelRefusesSlugsThatItsOwnPathsOrAnotherPageTake(t *testing.T) {
	posts := panels.NewResource[post]().Policy(open[post]()).Slug("uploads").
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(posts).Dashboards(panels.NewDashboard[struct{}]("")).CustomPages(
		halogen.NewCustomPage(reports{"uploads"}),
		halogen.NewCustomPage(reports{"logout"}),
		halogen.NewCustomPage(reports{"login/help"}),
		halogen.NewCustomPage(reports{"actions"}),
	))
	for _, want := range []string{
		"halogen: the admin panel's uploads page has the slug uploads of the admin panel's uploads resource, so only one would be reachable: give each its own",
		"halogen: the admin panel's uploads resource has the slug uploads, one of the panel's own paths, whose routes would answer in its place: give it another",
		"halogen: the admin panel's logout page has the slug logout, one of the panel's own paths",
		"halogen: the admin panel's login/help page has the slug login/help, one of the panel's own paths",
		// The home dashboard's actions answer at the panel's root.
		"halogen: the admin panel's actions page has the slug actions, one of the panel's own paths",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

type loosens struct{}

func (loosens) ID() string  { return "loosens" }
func (loosens) Schema() int { return 1 }
func (loosens) Register(panel *halogen.Panel[user]) {
	loosen(panel)
}

func loosen(panel *halogen.Panel[user]) *halogen.Panel[user] {
	return panel.GuestAccess().AllowPublicFilesDisk().WithoutHistoryEncryption().WithoutSessionLock().ContentSecurityPolicyReportOnly()
}

var securitySettings = []string{"GuestAccess", "AllowPublicFilesDisk", "WithoutHistoryEncryption", "WithoutSessionLock", "ContentSecurityPolicyReportOnly"}

func TestAPluginThatLoosensASecuritySettingFailsTheBootWhateverTheHostSets(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Plugins(loosens{}))
	for _, setting := range securitySettings {
		want := "halogen: the admin panel: the loosens plugin: it sets " + setting + ", which only the host may set"
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestTheHostSetsTheSecuritySettingsThatAPluginMayNot(t *testing.T) {
	panel := loosen(halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()))
	if err := panel.Check(); err != nil && strings.Contains(err.Error(), "only the host may set") {
		t.Errorf("the host's own security settings fail the boot:\n%v", err)
	}
}

// bylines words its elements from a catalog of en alone.
var bylines = i18n.NewCatalog("bylines", "desk").Messages("en", []byte(`{"desk": "Desk"}`))

type bylinesPlugin struct{}

func (bylinesPlugin) ID() string                          { return "bylines" }
func (bylinesPlugin) Schema() int                         { return 1 }
func (bylinesPlugin) Register(panel *halogen.Panel[user]) { panel.Catalog(bylines) }

func TestAPluginsCatalogNeedsEnAloneAndReadsInEnWhereItLacksTheLocale(t *testing.T) {
	panel := func() *halogen.Panel[user] {
		return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Locale("vi")
	}
	if err := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Catalog(bylines).Check(); err != nil {
		t.Errorf("an English panel requires another locale: %v", err)
	}
	if err := panel().Plugins(bylinesPlugin{}).Check(); err != nil {
		t.Errorf("a panel in vi refuses a plugin's catalog of en alone: %v", err)
	}
	want := "the bylines catalog has no vi messages, a locale of the panel"
	if err := panel().Catalog(bylines).Plugins(bylinesPlugin{}).Check(); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the application's own catalog boots without vi: %v", err)
	}
	if got := bylines.Label("desk").Message(i18n.WithLocale(context.Background(), "vi")); got != "Desk" {
		t.Errorf("the plugin's label reads %q in vi", got)
	}
}
