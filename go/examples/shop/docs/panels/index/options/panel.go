// Package admin holds the panel's options for docs/panels/index.md, one in
// each function.
package admin

import (
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Registered is the panel of the register sample.
func Registered() *halogen.Panel[models.User] {
	//#region panels/index/register
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Dashboards(ShopDashboard()).
		Resources(Orders()).
		Pages(SettingsPage())
	//#endregion panels/index/register
}

// AtStaff is the panel of the path sample.
func AtStaff() *halogen.Panel[models.User] {
	//#region panels/index/path
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Path("/staff")
	//#endregion panels/index/path
}

// WithHomeURL is the panel of the home-url sample.
func WithHomeURL() *halogen.Panel[models.User] {
	//#region panels/index/home-url
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		HomeURL("https://shop.example.com")
	//#endregion panels/index/home-url
}

// Announced is the panel of the on-boot sample.
func Announced() *halogen.Panel[models.User] {
	//#region panels/index/on-boot
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		OnBoot(func(panel halogen.PanelInfo) error {
			fmt.Println("The panel is ready at", panel.Path)

			return nil
		})
	//#endregion panels/index/on-boot
}

// WithErrorPages is the panel of the without-error-notifications sample.
func WithErrorPages() *halogen.Panel[models.User] {
	//#region panels/index/without-error-notifications
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		WithoutErrorNotifications()
	//#endregion panels/index/without-error-notifications
}
