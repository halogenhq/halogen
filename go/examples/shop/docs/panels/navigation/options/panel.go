// Package admin holds the panel's options for docs/panels/navigation.md, one in
// each function.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// FoldedCatalog is the panel of the collapsed-group sample.
func FoldedCatalog() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/collapsed-group
		NavigationGroups(navigation.NewGroup(catalog).Icon(schema.IconStore).Collapsed())
	//#endregion panels/navigation/collapsed-group
}

// TopMenus is the panel of the top-navigation sample.
func TopMenus() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/top-navigation
		Resources(Orders()).
		TopNavigation()
	//#endregion panels/navigation/top-navigation
}

// SidebarAlone is the panel of the without-topbar sample.
func SidebarAlone() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/without-topbar
		WithoutTopbar()
	//#endregion panels/navigation/without-topbar
}

// TopbarAlone is the panel of the without-navigation sample.
func TopbarAlone() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/without-navigation
		WithoutNavigation()
	//#endregion panels/navigation/without-navigation
}

// MenuInSidebar is the panel of the user-menu-position sample.
func MenuInSidebar() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/user-menu-position
		UserMenuPosition(schema.UserMenuPositionSidebar)
	//#endregion panels/navigation/user-menu-position
}

// WithoutMenu is the panel of the without-user-menu sample.
func WithoutMenu() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/without-user-menu
		WithoutUserMenu()
	//#endregion panels/navigation/without-user-menu
}
