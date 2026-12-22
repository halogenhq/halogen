package scenes

import (
	"path/filepath"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	schemaform "shop/docs/getting-started/how-it-works/schema-and-renderers/admin"
	typedform "shop/docs/getting-started/how-it-works/type-safety/admin"
	customerlist "shop/docs/getting-started/index/admin"
	tutorial "shop/docs/getting-started/tutorial/admin"
	quickstart "shop/docs/getting-started/tutorial/quickstart/admin"
	"shop/tests"
)

type guideScene struct {
	part     string
	resource func() resource
}

// guideScenes are the parts of a resource that Getting Started and the
// tutorial show, by region.
var guideScenes = map[string]guideScene{
	"getting-started/index/1":                             {"table", func() resource { return customerlist.Customers() }},
	"getting-started/quickstart/form":                     {"form", func() resource { return quickstart.Products() }},
	"getting-started/quickstart/table":                    {"table", func() resource { return quickstart.Products() }},
	"getting-started/how-it-works/schema-and-renderers-1": {"form", product(schemaform.ProductForm)},
	"getting-started/how-it-works/type-safety-1":          {"form", product(typedform.ProductForm)},
	"getting-started/tutorial/products-9":                 {"form", func() resource { return tutorial.Products() }},
	"getting-started/tutorial/products-10":                {"form and table", func() resource { return tutorial.Categories() }},
	"getting-started/tutorial-orders/7":                   {"table", func() resource { return tutorial.OrderList() }},
	"getting-started/tutorial-orders/8":                   {"table", func() resource { return tutorial.Customers() }},
	"getting-started/tutorial-orders/view-page-1":         {"infolist", func() resource { return tutorial.Orders() }},
	"getting-started/tutorial-actions/3":                  {"recordActions", func() resource { return tutorial.Orders() }},
	"getting-started/tutorial-actions/5":                  {"toolbarActions", func() resource { return tutorial.Orders() }},
}

func TestEachPreviewedGuideSampleDrawsItsPreview(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	ctx := auth.WithUser(client.Context(), &admin)
	for id, sample := range guideScenes {
		t.Run(id, func(t *testing.T) {
			declared := halogentest.ResourceSchema(t, ctx, sample.resource())
			var scene struct {
				Form     any `json:"form"`
				Infolist any `json:"infolist"`
				Resource struct {
					Form  any            `json:"form"`
					Table map[string]any `json:"table"`
				} `json:"resource"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			switch sample.part {
			case "form":
				compare(t, "form", declared.Form, scene.Form)
			case "infolist":
				compare(t, "infolist", declared.Infolist, scene.Infolist)
			case "recordActions":
				compare(t, "record actions", declared.Table.RecordActions, scene.Resource.Table["recordActions"])
			case "toolbarActions":
				compare(t, "toolbar actions", declared.Table.ToolbarActions, scene.Resource.Table["toolbarActions"])
			case "form and table":
				compare(t, "form", declared.Form, scene.Resource.Form)
				fallthrough
			default:
				compare(t, "table", declared.Table, any(scene.Resource.Table))
			}
		})
	}
}
