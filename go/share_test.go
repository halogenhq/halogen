package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"
)

type tag struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func TestAnItemUnderAnotherResourcesKeepsToItsGroupAndOneLevel(t *testing.T) {
	resource := func() *halogen.Resource[tag, user] {
		return panels.NewResource[tag]().
			Policy(open[tag]()).
			Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	}
	outside := resource().Slug("outside")
	top := resource().Slug("top").NavigationGroup("Newsroom")
	middle := resource().Slug("middle").NavigationGroup("Newsroom").NavigationParentItem(top)
	below := resource().Slug("below").NavigationGroup("Newsroom").NavigationParentItem(middle)
	astray := resource().Slug("astray").NavigationParentItem(top)
	unregistered := resource().Slug("unregistered").NavigationParentItem(outside)

	message := boot(t, halogen.NewPanel("admin", everyone).
		NavigationItems(navigation.NewItem("Analytics")).
		Resources(top, middle, below, astray, unregistered))
	for _, want := range []string{
		"the below resource's item is under the middle resource's, which is itself under another",
		"the astray resource's item is under the top resource's, which is in another group",
		"the unregistered resource's item is under the outside resource's, which the panel doesn't register",
		"the Analytics navigation item leads nowhere",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
