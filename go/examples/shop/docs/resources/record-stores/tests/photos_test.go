// Package tests holds the store's test of the Go edition's page "Build a
// resource over other data" (docs/go/resources/record-stores.md).
package tests

//#region resources/record-stores/4
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/resources/record-stores/stores"
	"shop/tests"
)

func TestThePhotoStoreConforms(t *testing.T) {
	client := tests.New(t, laraveltest.FakeDisk("public"))
	ctx := client.Context()
	public := client.Disk("public")
	for path, contents := range map[string]string{
		"products/aria-front.jpg": "the front",
		"products/aria-side.jpg":  "the right",
		"products/nova-front.jpg": "the speaker",
		"logo.svg":                "the shop's logo",
	} {
		if err := public.Put(ctx, path, []byte(contents)); err != nil {
			t.Fatal(err)
		}
	}
	admin := client.Create(factories.User)

	fixtures := halogentest.NewStoreFixtures(&admin, func(p *stores.ProductPhoto) *string { return &p.Name },
		"aria-front.jpg", "aria-side.jpg", "nova-front.jpg").
		Search("aria", "aria-front.jpg", "aria-side.jpg").
		Sort(func(p *stores.ProductPhoto) *int64 { return &p.Size }).
		Outside("../logo.svg")
	halogentest.AssertStoreConforms(t, ctx, stores.ProductPhotos{}, fixtures)
}

//#endregion resources/record-stores/4
