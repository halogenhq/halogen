package halogen_test

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestThePanelAsksBeforeUnsavedChangesAreLostUnlessItSaysOtherwise(t *testing.T) {
	login := func(panel *halogen.Panel[reader]) *webtest.Response {
		panel.Renderer(halogentest.NewFixtureRenderer())
		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Client.NewBrowser().Get("/admin/login").AssertOK()
	}

	login(halogen.NewPanel("admin", readers)).AssertPropMissing("panel.withoutUnsavedChangesAlerts")
	login(halogen.NewPanel("admin", readers).WithoutUnsavedChangesAlerts()).AssertProp("panel.withoutUnsavedChangesAlerts", true)
}
