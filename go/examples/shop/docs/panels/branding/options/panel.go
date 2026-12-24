// Package admin holds the panel's options for docs/panels/appearance.md, one in
// each function.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Named is the panel of the name sample.
func Named() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/name
		BrandName("Shop")
	//#endregion panels/branding/name
}

// WithLogo is the panel of the logo sample.
func WithLogo() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/logo
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		BrandLogoCollapsed("/logo-mark.svg")
	//#endregion panels/branding/logo
}

// WithIcons is the panel of the browser-icons sample.
func WithIcons() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/browser-icons
		Favicon("/favicon.svg").
		TouchIcon("/apple-touch-icon.png")
	//#endregion panels/branding/browser-icons
}

// Installable is the panel of the manifest sample.
func Installable() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/manifest
		Manifest().
		ThemeColor(halogen.NewThemeColor("#fafaf9").Dark("#10110f"))
	//#endregion panels/branding/manifest
}

// Compact is the panel of the density sample.
func Compact() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/density
		Density(schema.DensityCompact)
	//#endregion panels/branding/density
}

// LightOnly is the panel of the light-only sample.
func LightOnly() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/light-only
		DefaultThemeMode(schema.ThemeModeLight).
		WithoutThemeSwitcher()
	//#endregion panels/branding/light-only
}

// Marked is the panel of the environment-indicator sample.
func Marked() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/environment-indicator
		EnvironmentIndicator()
	//#endregion panels/branding/environment-indicator
}

// WideSidebar is the panel of the sidebar-width sample.
func WideSidebar() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/sidebar-width
		Sidebar(halogen.NewSidebar().Width("18rem").CollapsedWidth("4rem"))
	//#endregion panels/branding/sidebar-width
}

// HiddenSidebar is the panel of the fully-collapsible sample.
func HiddenSidebar() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/fully-collapsible
		Sidebar(halogen.NewSidebar().FullyCollapsible())
	//#endregion panels/branding/fully-collapsible
}

// EarlySidebar is the panel of the sidebar-breakpoint sample.
func EarlySidebar() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/sidebar-breakpoint
		Sidebar(halogen.NewSidebar().Breakpoint(schema.ScreenSizeMD))
	//#endregion panels/branding/sidebar-breakpoint
}
