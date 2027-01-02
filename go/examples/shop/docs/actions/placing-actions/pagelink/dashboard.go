// Package admin holds the action samples for docs/actions/index.md.
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	placing "shop/docs/actions/placing-actions/admin"
	"shop/models"
)

// ArchiveSoldOut is the dashboard's own action, beside the link.
type ArchiveSoldOut = placing.ArchiveSoldOut

var panels = halogen.For[models.User]()

//#region actions/placing-actions/page-link

// ShopDashboard links to the store from its header.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		HeaderActions(
			action.NewPageAction(ArchiveSoldOut{}),
			action.NewPageURLAction("Open the store").
				Icon(schema.IconExternalLink).
				URLFunc(func(context.Context, *models.User) (string, error) {
					return "https://shop.example.com", nil
				}).
				OpenURLInNewTab(),
		)
}

//#endregion actions/placing-actions/page-link
