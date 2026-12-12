package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func colored(color schema.Color, icon schema.Icon) *halogen.Resource[book, user] {
	return halogen.NewResource[book, user]().
		Policy(open[book]()).
		Table(func(b *book) *table.Table {
			return table.New(table.NewTextColumn(&b.Title).Color(color).Icon(icon))
		})
}

func TestAPanelRefusesAColorItDoesntRegisterAndAnIconItCantDraw(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Colors(halogen.NewColors().Register("teal", "#0d9488")).
		Resources(colored(schema.CustomColor("plum"), "not-a-lucide-icon")))
	for _, want := range []string{
		`the admin panel's books resource names the color plum, which the panel doesn't register: add it to the panel's colors, as NewColors().Register("plum", "#0d9488")`,
		`the admin panel's books resource names the icon "not-a-lucide-icon", which isn't one of Lucide 1.85.0's`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}

	message = boot(t, halogen.NewPanel("admin", everyone()).Resources(colored("custom:Plum", "custom:Shop Mark")))
	for _, want := range []string{
		`the admin panel's books resource names the color custom:Plum, whose name isn't in kebab case: name it with schema.CustomColor`,
		`the admin panel's books resource names the custom icon "Shop Mark", whose name isn't in kebab case: name it with schema.CustomIcon`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelDrawsItsRegisteredColorsLucidesIconsAndCustomOnes(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Colors(halogen.NewColors().Register("teal", "#0d9488")).
		Icons(map[halogen.IconAlias]schema.Icon{halogen.IconAliasDashboardNavigationItem: schema.CustomIcon("shop-mark")}).
		Resources(colored(schema.CustomColor("teal"), "book-open")))
	for _, refused := range []string{"names the color", "names the icon", "names the custom icon"} {
		if strings.Contains(message, refused) {
			t.Errorf("the boot error %s:\n%s", refused, message)
		}
	}
}
