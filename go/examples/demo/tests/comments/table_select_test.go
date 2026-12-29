package comments

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/tests"
)

func optionLabels(table schema.SelectTable) []string {
	var labels []string
	for _, option := range table.Options {
		labels = append(labels, option.Label)
	}

	return labels
}

func TestASelectsTableLeavesOutTheRecordBeingEdited(t *testing.T) {
	client := fixture(t, forgeSections(panels.NewResource[models.Category]()).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required(), form.NewSelect(&c.ParentID).Relationship(&c.Parent, &c.Parent.Name).IgnoreRecord().TableSelect())
		}).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
	editor := tests.As(t, client, models.RoleEditor)

	offered := halogentest.ReadSelectTable(t, editor.GetJSON("/fixture/categories/fields/parent_id/table?record=news"))
	if labels := optionLabels(offered); slices.Contains(labels, "News") || !slices.Contains(labels, "Opinion") {
		t.Errorf("the table for News offers %v", labels)
	}
}

type oldestPosts struct{}

func (oldestPosts) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Post], error) {
	return widgets.NewTableWidget[models.Post](), nil
}

// The rows of records as the page's JSON holds them, whose signed URLs lose what tells one signature from another.
func cellsOf(t *testing.T, records any) []map[string]any {
	t.Helper()
	encoded, err := json.Marshal(records)
	if err != nil {
		t.Fatal(err)
	}
	var page struct {
		Data []map[string]any `json:"data"`
	}
	if err := json.Unmarshal(encoded, &page); err != nil {
		t.Fatal(err)
	}
	for _, row := range page.Data {
		if cover, ok := row["cover"].(string); ok {
			row["cover"], _, _ = strings.Cut(cover, "?")
		}
	}

	return page.Data
}

func TestARecordsCellsReadTheSameWhereverItsTableShows(t *testing.T) {
	posts := panels.NewResource[models.Post]().Policy(open[models.Post]()).WithoutCreatePage().
		Form(func(p *models.Post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name))
		}).
		Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
			return query.WhereEq("publication_id", 1)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.ID).Sortable(),
				table.NewTextColumn(&p.Title).IconFunc(func(p *models.Post) schema.Icon {
					if p.Featured {
						return schema.IconPin
					}
					return ""
				}),
				table.NewTextColumn(&p.User.Name).URLToRelated(),
				table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, &p.Category.Name),
				table.NewCountTextColumn(&p.Comments),
				table.NewImageColumn(&p.Cover).Alt("Cover").Disk("local"),
			).DefaultSort(&p.ID, table.SortDirectionAsc)
		})
	comments := panels.NewResource[models.Comment]().Policy(open[models.Comment]()).
		Form(func(c *models.Comment) *form.Form {
			return form.New(form.NewSelect(&c.PostID).Relationship(&c.Post, &c.Post.Title).TableSelect().Required())
		}).
		Table(func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.Body)) })
	staff := panels.NewResource[models.User]().Policy(open[models.User]()).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
	sections := forgeSections(panels.NewResource[models.Category]()).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	client := serve(t, halogen.NewPanel("fixture", everyone).Resources(posts, comments, staff, sections).
		Dashboards(panels.NewDashboard[struct{}]("").Widgets(widgets.New(oldestPosts{}).Eager())))
	editor := tests.As(t, client, models.RoleEditor)

	listed := cellsOf(t, editor.Get("/fixture/posts").AssertOK().Prop[map[string]any]("records"))
	cells, _ := listed[0]["$cells"].(map[string]any)
	category, _ := cells["category_id"].(map[string]any)
	author, _ := cells["user__name"].(map[string]any)
	if category["label"] != "News" || author["url"] == nil {
		t.Fatalf("the list's first post has the cells %v", cells)
	}
	for where, rows := range map[string][]map[string]any{
		"a select's table": cellsOf(t, halogentest.ReadSelectTable(t, editor.GetJSON("/fixture/comments/fields/post_id/table")).Records),
		"a table widget":   cellsOf(t, halogentest.TableWidgetData[oldestPosts](t, editor.Get("/fixture").AssertOK()).Records),
	} {
		if !reflect.DeepEqual(rows, listed) {
			t.Errorf("%s shows\n%v\nand the list\n%v", where, rows[0], listed[0])
		}
	}
}
