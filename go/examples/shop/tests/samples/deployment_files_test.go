package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"shop/admin"
	"shop/bootstrap"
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
