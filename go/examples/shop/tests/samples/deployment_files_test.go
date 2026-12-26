package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/bootstrap"
	personal "shop/docs/test-and-deploy/personal-data/admin"
	files "shop/docs/test-and-deploy/workers/admin"
)

func TestFileStorage(t *testing.T) {
	panel := files.Panel().Resources(files.Products(), admin.Categories())
	files.LimitUploads(panel)
	files.KeepReports(panel)
	options := bootstrap.Options()
	options.Packages = []laravel.Package{panel}
	laraveltest.New(t, options)
}

func TestThePeriodsOfPersonalData(t *testing.T) {
	halogentest.AssertPanelBoots(t, personal.Panel().Resources(files.Products(), admin.Categories()))
}
