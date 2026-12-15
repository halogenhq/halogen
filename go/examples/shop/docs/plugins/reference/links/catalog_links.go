// Package plugins holds the Catalog links plugin of the Go edition's page
// "Plugin registration and lifecycle" (docs/go/plugins/reference.md).
package plugins

//#region plugins/reference/1
import (
	"context"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Storefront is where the shop's storefront lives, which the deploy sets.
type Storefront struct {
	URL string
}

// CatalogLinks links the panel to the shop's storefront.
type CatalogLinks struct {
	group string
}

// NewCatalogLinks returns the plugin, whose link leads the sidebar.
func NewCatalogLinks() *CatalogLinks {
	return &CatalogLinks{}
}

// NavigationGroup files the Storefront link under the panel's sidebar
// group of label.
func (c *CatalogLinks) NavigationGroup(label string) *CatalogLinks {
	c.group = label

	return c
}

func (*CatalogLinks) ID() string { return "catalog-links" }

func (*CatalogLinks) Schema() int { return 1 }

// Install reads the storefront's URL from STOREFRONT_URL.
func (*CatalogLinks) Install(app *laravel.Registrar) error {
	app.Services(&Storefront{URL: app.Env().String("STOREFRONT_URL", "https://shop.example")})

	return nil
}

func (c *CatalogLinks) Register(panel *halogen.Panel[models.User]) {
	storefront := navigation.NewItem[models.User]("Storefront").
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return laravel.ServicesOf[*Storefront](ctx).URL, nil
		}).
		Icon(schema.IconStore).
		OpenURLInNewTab()
	if c.group != "" {
		storefront.Group(c.group)
	}
	panel.NavigationItems(storefront)
}

// Panel files the link under the catalog's group.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(NewCatalogLinks().NavigationGroup("Catalog"))
}

//#endregion plugins/reference/1
