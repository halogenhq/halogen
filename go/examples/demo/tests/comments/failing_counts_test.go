package comments

import (
	"context"
	"errors"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

var errCount = errors.New("the count is down")

func counting(label string, badge *schema.NavigationBadge, err error) *action.ResourceURLAction {
	return action.NewResourceURLAction(label).
		URLFunc(func(context.Context, *models.User) (string, error) { return "/fixture", nil }).
		CountBadgeFunc(func(context.Context, *models.User) (*schema.NavigationBadge, error) { return badge, err })
}

func TestACountThatFailsIsReportedAndLeftOut(t *testing.T) {
	names := func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }
	comments := panels.NewResource[models.Comment]().WithoutTenantScope().Policy(open[models.Comment]()).Table(names)
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).Tabs(
				table.NewTab("all").BadgeCount(),
				table.NewTab("broken").BadgeCount().QueryFunc(func(context.Context, *model.Builder[models.Post], *models.User) (*model.Builder[models.Post], error) {
					return nil, errCount
				}),
			)
		}).
		IndexHeaderActions(counting("Down", nil, errCount), counting("Up", &schema.NavigationBadge{Label: "3"}, nil)).
		RelationManagers(panels.NewRelationManager(func(p *models.Post) *[]models.Comment { return &p.Comments }).
			Table(names).
			BadgeFunc(func(context.Context, *models.Post) (*schema.NavigationBadge, error) { return nil, errCount }))
	admin := tests.As(t, fixture(t, posts, comments), models.RoleAdmin)

	list := admin.Get("/fixture/posts").AssertOK()
	list.ReloadOnly("actionBadges").AssertOK().
		AssertProp("actionBadges", map[string]any{"up": map[string]any{"label": "3"}}).AssertReported(errCount)
	list.ReloadOnly("tabCounts").AssertOK().AssertProp("tabCounts", nil).AssertReported(errCount)
	admin.Get("/fixture/posts/1").AssertOK().ReloadOnly("relationManagerBadges").AssertOK().
		AssertProp("relationManagerBadges", map[string]any{}).AssertReported(errCount)
}
