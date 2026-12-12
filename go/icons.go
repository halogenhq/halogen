package halogen

import (
	"maps"

	"halogenhq.dev/halogen/schema"
)

// IconAlias is a place where the panel shows an icon of its own, such as
// its dashboard's item in the sidebar, whose icon Panel.Icons replaces.
type IconAlias = schema.IconAlias

// The places where the panel shows an icon of its own.
const (
	IconAliasDashboardNavigationItem               = schema.IconAliasDashboardNavigationItem
	IconAliasSidebarGroupCollapseButton            = schema.IconAliasSidebarGroupCollapseButton
	IconAliasTopbarOpenDatabaseNotificationsButton = schema.IconAliasTopbarOpenDatabaseNotificationsButton
	IconAliasThemeSwitcherLightButton              = schema.IconAliasThemeSwitcherLightButton
	IconAliasThemeSwitcherDarkButton               = schema.IconAliasThemeSwitcherDarkButton
	IconAliasThemeSwitcherSystemButton             = schema.IconAliasThemeSwitcherSystemButton
	IconAliasUserMenuLogoutButton                  = schema.IconAliasUserMenuLogoutButton
	IconAliasTablesSearchField                     = schema.IconAliasTablesSearchField
	IconAliasTablesFiltersTriggerButton            = schema.IconAliasTablesFiltersTriggerButton
	IconAliasCreateAction                          = schema.IconAliasCreateAction
	IconAliasViewAction                            = schema.IconAliasViewAction
	IconAliasEditAction                            = schema.IconAliasEditAction
	IconAliasDeleteAction                          = schema.IconAliasDeleteAction
	IconAliasAttachAction                          = schema.IconAliasAttachAction
	IconAliasDetachAction                          = schema.IconAliasDetachAction
	IconAliasAssociateAction                       = schema.IconAliasAssociateAction
	IconAliasDissociateAction                      = schema.IconAliasDissociateAction
	IconAliasExportAction                          = schema.IconAliasExportAction
	IconAliasImportAction                          = schema.IconAliasImportAction
	IconAliasRestoreAction                         = schema.IconAliasRestoreAction
	IconAliasForceDeleteAction                     = schema.IconAliasForceDeleteAction
)

// Icons replaces the icons that the panel shows of its own, by the place
// they show in, with lucide's or a custom element's that the panel's asset
// module registers, as Filament's FilamentIcon::register does:
//
//	halogen.NewPanel("admin", policies.ViewPanel()).Icons(map[halogen.IconAlias]schema.Icon{
//		halogen.IconAliasDashboardNavigationItem: "anvil",
//		halogen.IconAliasTablesSearchField:       "text-search",
//	})
//
// A later call adds to the earlier ones, and replaces an alias that they set.
func (p *Panel[U]) Icons(icons map[IconAlias]schema.Icon) *Panel[U] {
	if p.shell.brand.Icons == nil {
		p.shell.brand.Icons = map[IconAlias]schema.Icon{}
	}
	maps.Copy(p.shell.brand.Icons, icons)

	return p
}
