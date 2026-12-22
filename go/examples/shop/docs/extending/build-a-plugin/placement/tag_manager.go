// Package plugins contains the examples for docs/plugins/build-a-plugin.md.
package plugins

//#region extending/build-a-plugin/placement
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// TagManager lists the shop's tags where the panel places them.
type TagManager struct {
	placement halogen.Placement
}

// NewTagManager returns the plugin.
func NewTagManager() *TagManager { return &TagManager{} }

// Cluster puts the tags in cluster.
func (t *TagManager) Cluster(cluster *halogen.Cluster) *TagManager {
	t.placement.Cluster(cluster)

	return t
}

// NavigationGroup puts the tags under the sidebar group of label.
func (t *TagManager) NavigationGroup(label string) *TagManager {
	t.placement.NavigationGroup(label)

	return t
}

func (*TagManager) ID() string { return "tag-manager" }

func (*TagManager) Schema() int { return 1 }

func (t *TagManager) Register(panel *halogen.Panel[models.User]) {
	panel.
		Resources(tags().Placement(&t.placement)).
		NavigationItems(navigation.NewItem("Tag guide").
			URL("https://shop.example/tag-guide").
			Group(t.placement.SidebarGroup()))
}

func tags() *halogen.Resource[models.Tag, models.User] {
	return panels.NewResource[models.Tag]().
		Policy(halogen.Policy[models.Tag, models.User]{
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required(),
				form.NewTextInput(&t.Slug).Required(),
			)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(table.NewTextColumn(&t.Name))
		})
}

//#endregion extending/build-a-plugin/placement

var panels = halogen.For[models.User]()
