package scenes

import (
	"path/filepath"
	"testing"

	"shop/database/factories"
	"shop/tests"
)

// formPageScenes are the forms that pages of Shop's own panel serve, by the
// page's URL.
var formPageScenes = map[string]string{
	"panels/pages/1": "/admin/store/settings",
}

func TestEachPreviewedFormPageDrawsItsPreview(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	for id, url := range formPageScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				Form any `json:"form"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			compare(t, "form", client.ActingAs(&admin).Get(url).AssertOK().Prop[any]("page.form"), scene.Form)
		})
	}
}
