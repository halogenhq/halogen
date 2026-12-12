package admin

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/bootstrap"
)

func TestFileStorage(t *testing.T) {
	panel := Panel().Resources(Products(), admin.Categories())
	LimitUploads(panel)
	KeepReports(panel)
	options := bootstrap.Options()
	options.Packages = []laravel.Package{react.New(), panel}
	laraveltest.New(t, options)
}
