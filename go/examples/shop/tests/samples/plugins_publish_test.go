package samples

import (
	"os"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	banner "shop/docs/extending/publish-a-plugin/banner"
	"shop/models"
	"shop/tests"
)

func TestTheBannerShowsTheDeploymentsMessage(t *testing.T) {
	for _, message := range []string{"Back at 9:00.", ""} {
		client := tests.New(t, laraveltest.Env(map[string]string{"MAINTENANCE_BANNER_MESSAGE": message}), withPanel(panel().Plugins(banner.New[models.User]())))
		admin := client.Create(factories.User)
		page := client.ActingAs(&admin).Get("/admin").AssertOK()
		if message == "" {
			page.AssertPropMissing("panel.renderHooks")
			continue
		}
		props := halogentest.AssertRenderHookProps(t, page, "MaintenanceBannerNotice", []byte(`{"type": "object", "required": ["message"]}`))
		if said, ok := props.(map[string]any); !ok || said["message"] != message {
			t.Errorf("the banner receives %v", props)
		}
	}
	halogentest.AssertPluginConforms(t, panel().Plugins(banner.New[models.User]()), "maintenance-banner", os.DirFS(t.TempDir()))
}
