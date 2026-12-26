package samples

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	compiled "shop/docs/extending/themes/compiled"
	layered "shop/docs/extending/themes/layered"
	own "shop/docs/extending/themes/own"
	"shop/tests"
)

func TestAPanelLinksItsThemeModuleAfterTheRenderersStylesheet(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = layered.Panel()
	}))
	page := client.Get("/admin/login").AssertOK().Body
	renderers, theme := strings.Index(page, "/vendor/halogen-react/app.css"), strings.Index(page, "/vendor/acme-halogen-soft-theme/theme.css")
	if renderers < 0 || theme < renderers {
		t.Errorf("the page links the renderer's stylesheet at %d and the theme at %d", renderers, theme)
	}
	client.Get("/vendor/acme-halogen-soft-theme/theme.css").AssertOK().AssertSee("--radius: 0.75rem")
}

func TestThePanelTakesAThemeThatTheApplicationCompiles(t *testing.T) {
	halogentest.AssertPanelBoots(t, compiled.Panel())
}

func TestThePanelTakesAStylesheetOfTheApplication(t *testing.T) {
	halogentest.AssertPanelBoots(t, own.Panel())
}
