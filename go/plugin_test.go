package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The plugins of these tests are fixtures of misuse: plugins that collide,
// that were built for another schema, or whose additions don't boot.

type redirects struct {
	schema int
}

func (redirects) ID() string    { return "redirects" }
func (r redirects) Schema() int { return max(r.schema, 1) }
func (r redirects) Register(panel *halogen.Panel[user]) {
	broken := ""
	panel.Resources(halogen.NewResource[post, user]().Policy(open[post]()).
		Form(func(*post) *form.Form { return form.New(form.NewTextInput(&broken)) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }))
	panel.RenderHooks(halogen.NewRenderHook[user](schema.RenderHookBodyEnd, "redirects-banner"))
	panel.ContentSecurityPolicy(func(*halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
		return &halogen.ContentSecurityPolicy{}
	})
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
	panel := halogen.NewPanel("admin", everyone()).
		ContentSecurityPolicy(func(csp *halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
			return csp.Add(halogen.DirectiveImgSrc, "https://cdn.example.com")
		}).
		Plugins(redirects{})

	message := boot(t, panel)
	for _, want := range []string{
		"halogen: the admin panel's redirects plugin's posts resource: its form: the form's component 1: a field of type string isn't a column of post",
		"halogen: the admin panel's redirects plugin's render hook bodyEnd's redirects-banner has no props",
		"halogen: the admin panel: the redirects plugin: its ContentSecurityPolicy drops a source that an earlier call allowed",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesPluginsThatCollideOrWereBuiltForAnotherSchema(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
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

// reports is a custom page of the fixtures, whose slug collides.
type reports struct{ slug string }

func (reports) Component() string                      { return "Reports" }
func (r reports) Slug() string                         { return r.slug }
func (reports) Title(context.Context) string           { return "Reports" }
func (reports) Authorize(context.Context, *user) error { return nil }
func (reports) Props(context.Context, *user, struct{}) (struct{}, error) {
	return struct{}{}, nil
}

func TestAPanelRefusesSlugsThatItsOwnPathsOrAnotherPageTake(t *testing.T) {
	posts := halogen.NewResource[post, user]().Policy(open[post]()).Slug("uploads").
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(posts).CustomPages(
		halogen.NewCustomPage(reports{"uploads"}),
		halogen.NewCustomPage(reports{"logout"}),
		halogen.NewCustomPage(reports{"login/help"}),
	))
	for _, want := range []string{
		"halogen: the admin panel's uploads page has the slug uploads of the admin panel's uploads resource, so only one would be reachable: give each its own",
		"halogen: the admin panel's uploads resource has the slug uploads, one of the panel's own paths, whose routes would answer in its place: give it another",
		"halogen: the admin panel's logout page has the slug logout, one of the panel's own paths",
		"halogen: the admin panel's login/help page has the slug login/help, one of the panel's own paths",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
