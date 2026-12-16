package layout

import (
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestTheShellNamesTheTenantWhereThePanelHasItsMenu(t *testing.T) {
	words := func(key string) string { return key }
	for name, test := range map[string]struct {
		menu *schema.TenantMenu
		want string
	}{
		"with the menu":    {menu: &schema.TenantMenu{}, want: "The Forge"},
		"without the menu": {},
	} {
		t.Run(name, func(t *testing.T) {
			panel := schema.Panel{Tenant: schema.NewNullable(schema.PanelTenant{Name: "The Forge", Menu: test.menu})}
			if got := Of("Halogen/Dashboard", map[string]any{"panel": panel}, words).Tenant; got != test.want {
				t.Errorf("the shell names the tenant %q, not %q", got, test.want)
			}
		})
	}
}
