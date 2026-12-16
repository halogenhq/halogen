package admin

//#region upgrade/0-4/panel
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel sends staff a code that lasts five minutes, and shows images from the shop's CDN.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication[models.User]().
			Email(accounts.NewEmailAuthentication().CodeExpiry(5*time.Minute))).
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://cdn.shop.example.com")
}

//#endregion upgrade/0-4/panel
