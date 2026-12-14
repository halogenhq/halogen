package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/bootstrap"
	files "shop/docs/deployment/files/admin"
)

func TestFileStorage(t *testing.T) {
	panel := files.Panel().Resources(files.Products(), admin.Categories())
	files.LimitUploads(panel)
	files.KeepReports(panel)
	options := bootstrap.Options()
	options.Packages = []laravel.Package{react.New(), panel}
	laraveltest.New(t, options)
}
