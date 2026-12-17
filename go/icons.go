package halogen

import (
	"maps"

	"halogenhq.dev/halogen/schema"
)

// Icons replaces the icons that the panel shows of its own, by the place
// they show in, with Lucide's, an icon set's or one that the panel's asset
// module registers, as Filament's FilamentIcon::register does:
//
//	halogen.NewPanel("admin", policies.ViewPanel).Icons(map[schema.IconAlias]schema.Icon{
//		schema.IconAliasDashboardNavigationItem: "anvil",
//		schema.IconAliasTablesSearchField:       "text-search",
//	})
//
// A later call adds to the earlier ones, and replaces an alias that they
// set. The panel's own icons win over its icon sets'.
func (p *Panel[U]) Icons(icons map[schema.IconAlias]schema.Icon) *Panel[U] {
	if p.engine.shell.brand.Icons == nil {
		p.engine.shell.brand.Icons = map[schema.IconAlias]schema.Icon{}
	}
	maps.Copy(p.engine.shell.brand.Icons, icons)

	return p
}
