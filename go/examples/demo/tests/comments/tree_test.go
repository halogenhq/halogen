package comments

import (
	"context"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

const menuPath = "/fixture/categories"

// The sections of The Forge in a tree that also's table takes further.
func menu(also func(c *models.Category, menu *table.Table) *table.Table) *Resource[models.Category] {
	return forgeSections(panels.NewResource[models.Category]()).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
				form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).IgnoreRecord(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return also(c, table.New(table.NewTextColumn(&c.Name)).WithoutPagination().
				DefaultSort(&c.Position, table.SortDirectionAsc).
				Reorderable(&c.Position).
				Tree(&c.Parent))
		})
}

// The slugs of the sections under parent, or at the top for "", in their order.
func under(t *testing.T, client *laraveltest.Client, parent string) string {
	t.Helper()
	query := model.Query[models.Category]().WhereEq("publication_id", 1).WhereNull("parent_id")
	if parent != "" {
		query = model.Query[models.Category]().WhereEq("parent_id", category(t, client, parent).ID)
	}
	sections, err := query.OrderBy("position").OrderBy("id").Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	slugs := make([]string, len(sections))
	for i, section := range sections {
		slugs[i] = section.Slug
	}

	return strings.Join(slugs, ",")
}

func TestAMoveRefusesAPlaceThatTheTreeLacks(t *testing.T) {
	client := fixture(t, menu(func(_ *models.Category, menu *table.Table) *table.Table { return menu.MaxDepth(3) }))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	halogentest.Move(editor, menuPath, "opinion", "releases", nil).AssertFound()

	for _, move := range []struct {
		why                 string
		key, parent, before any
	}{
		{"under itself", "news", "news", nil},
		{"under a section of its own", "news", "releases", nil},
		{"under a section two levels down", "news", "opinion", nil},
		{"past the third level", "tutorials", "releases", nil},
		{"before a section of another parent", "tutorials", nil, "releases"},
		{"before itself", "tutorials", nil, "tutorials"},
	} {
		halogentest.Move(editor, menuPath, move.key, move.parent, move.before).AssertFound()
		if top := under(t, client, ""); top != "news,tutorials" {
			t.Fatalf("%s %s leaves %s at the top", move.key, move.why, top)
		}
		if got := under(t, client, "releases"); got != "opinion" {
			t.Fatalf("%s %s leaves %s under Releases", move.key, move.why, got)
		}
	}
	halogentest.Move(editor, menuPath, "web", "news", "releases").AssertFound()
	if got := under(t, client, "news"); got != "web,releases,industry" {
		t.Errorf("News holds %s", got)
	}
}

func TestATreeWithoutAMostTakesASectionAtAnyDepthButUnderItsOwn(t *testing.T) {
	client := fixture(t, menu(func(_ *models.Category, menu *table.Table) *table.Table { return menu }))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	for _, step := range [][2]string{{"industry", "releases"}, {"opinion", "industry"}, {"tutorials", "opinion"}} {
		halogentest.Move(editor, menuPath, step[0], step[1], nil).AssertFound()
	}
	if got := under(t, client, "opinion"); got != "tutorials" {
		t.Fatalf("Opinion holds %q", got)
	}
	web := category(t, client, "web")
	editor.WithHeader("If-Match", "*").PatchJSON(menuPath+"/news", map[string]any{"name": "News", "parent_id": web.ID}).AssertUnprocessable().AssertInvalid("parent_id")
	halogentest.Move(editor, menuPath, "news", "web", nil).AssertFound()
	if got := under(t, client, ""); got != "news" {
		t.Errorf("the top holds %q, not News alone", got)
	}
}

func TestAMoveCountsThePlacesFromTheLastWhereTheListSortsThemDown(t *testing.T) {
	client := fixture(t, menu(func(c *models.Category, menu *table.Table) *table.Table {
		return menu.DefaultSort(&c.Position, table.SortDirectionDesc).ReorderDirection(table.SortDirectionDesc)
	}))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.Move(editor, menuPath, "news", nil, "opinion").AssertFound()
	if got := under(t, client, ""); got != "tutorials,opinion,news" {
		t.Errorf("the positions run %s", got)
	}
}

func TestANewSectionComesLastWhereTheListSortsThemDown(t *testing.T) {
	client := fixture(t, menu(func(c *models.Category, menu *table.Table) *table.Table {
		return menu.DefaultSort(&c.Position, table.SortDirectionDesc).ReorderDirection(table.SortDirectionDesc)
	}).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
				form.NewTextInput(&c.Slug).Required(),
				form.NewTextInput(&c.PublicationID),
				form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).IgnoreRecord(),
			)
		}).
		MutateBeforeCreate(func(_ context.Context, data *form.FormData[models.Category]) error {
			section := data.Record()
			if slug, _ := data.Get(&section.Slug); slug == "pinned" {
				data.Set(&section.Position, 9)
			}
			return nil
		}))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	for _, slug := range []string{"first", "second", "pinned"} {
		editor.PostJSON(menuPath, map[string]any{"name": slug, "slug": slug, "publication_id": 1}).AssertFound()
	}
	if got := under(t, client, ""); got != "second,first,news,tutorials,opinion,pinned" {
		t.Errorf("the positions run %s", got)
	}
	if lowest := category(t, client, "second").Position; lowest != 1 {
		t.Errorf("the last section has the position %d", lowest)
	}
	if pinned := category(t, client, "pinned").Position; pinned != 9 {
		t.Errorf("the hook's section has the position %d", pinned)
	}
}

func TestARecordWhosePositionIsLeftBlankComesLast(t *testing.T) {
	client := fixture(t, panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).Required(),
				form.NewTextInput(&p.Slug).Required(),
				form.NewTextInput(&p.PublicationID),
				form.NewTextInput(&p.UserID),
				form.NewTextInput(&p.ReadingTime),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).DefaultSort(&p.ReadingTime, table.SortDirectionAsc).Reorderable(&p.ReadingTime)
		}))
	ctx := client.Context()
	last, err := model.Query[models.Post]().WhereNotNull("reading_time").OrderByDesc("reading_time").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	editor.PostJSON("/fixture/posts", map[string]any{"title": "Last", "slug": "last", "publication_id": 1, "user_id": last.UserID, "reading_time": nil}).AssertFound()
	created, err := model.Query[models.Post]().WhereEq("slug", "last").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if created.ReadingTime == nil || *created.ReadingTime != *last.ReadingTime+1 {
		t.Errorf("a blank position stored %v after %d", created.ReadingTime, *last.ReadingTime)
	}
}

func TestAMoveToAnotherParentAsksForUpdateAndForTheForm(t *testing.T) {
	policy := open[models.Category]()
	policy.Update = func(c *models.Category) auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Allow(c.Slug != "opinion") }
	}
	client := fixture(t, menu(func(_ *models.Category, menu *table.Table) *table.Table { return menu }).
		Policy(policy).
		FormLockedFunc(func(_ context.Context, c *models.Category) (string, error) {
			if c.Slug == "industry" {
				return "Industry stays where it is", nil
			}
			return "", nil
		}))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.Move(editor, menuPath, "opinion", nil, "news").AssertFound()
	halogentest.Move(editor, menuPath, "opinion", "news", nil).AssertForbidden()
	halogentest.Move(editor, menuPath, "industry", "tutorials", nil).AssertStatus(409)
	halogentest.Move(editor, menuPath, "firmware", nil, nil).AssertNotFound()
	halogentest.Move(editor, menuPath, "web", "firmware", nil).AssertNotFound()
	halogentest.Reorder(editor, menuPath, "news").AssertUnprocessable().AssertInvalid("key")
	if top, news := under(t, client, ""), under(t, client, "news"); top != "opinion,news,tutorials" || news != "releases,industry" {
		t.Errorf("the top holds %s, and News %s", top, news)
	}
}

func TestATreeShowsTheRecordsFlatOnceTheListIsAPartOfThem(t *testing.T) {
	client := fixture(t, menu(func(c *models.Category, menu *table.Table) *table.Table {
		return menu.Searchable(&c.Name).Filters(table.NewSelectFilter(&c.Color).Options(form.Option("#16a34a", "Green")))
	}))
	editor := tests.As(t, client, models.RoleEditor)
	parents := func(query string) (schema.RecordParents, bool) {
		return halogentest.ReadPage[schema.ResourcesIndexProps](t, editor.Get(menuPath+query).AssertOK()).RecordParents.Value()
	}

	if all, ok := parents(""); !ok || len(all) != 4 || all["web"] == nil || *all["web"] != "tutorials" {
		t.Errorf("the tree says %v, %v", all, ok)
	}
	for _, query := range []string{"?search=e", "?filter[color]=%2316a34a", "?sort=-position"} {
		if part, ok := parents(query); ok {
			t.Errorf("%s says %v of a flat list", query, part)
		}
	}
}

func TestATreeListsItsRecordsFlatPastTheMostThatAPageHolds(t *testing.T) {
	client := fixture(t, menu(func(_ *models.Category, menu *table.Table) *table.Table {
		return menu.MaxSelectableRecords(6).Paginated(5)
	}))
	editor := tests.As(t, client, models.RoleEditor)

	page := halogentest.ReadPage[schema.ResourcesIndexProps](t, editor.Get(menuPath).AssertOK())
	if parents, ok := page.RecordParents.Value(); ok {
		t.Errorf("a page of six of the seven sections says %v", parents)
	}
}

func TestATreeToMoveNeedsATreeSelectThatLeavesTheRecordOut(t *testing.T) {
	for _, test := range []struct {
		why   string
		field func(c *models.Category) []form.Component
		moves bool
	}{
		{"no field", func(*models.Category) []form.Component { return nil }, false},
		{"a field that offers the record itself", func(c *models.Category) []form.Component {
			return []form.Component{form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID)}
		}, false},
		{"a field that leaves it out", func(c *models.Category) []form.Component {
			return []form.Component{form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).IgnoreRecord()}
		}, true},
	} {
		resource := menu(func(_ *models.Category, menu *table.Table) *table.Table { return menu }).
			Form(func(c *models.Category) *form.Form {
				return form.New(slices.Concat([]form.Component{form.NewTextInput(&c.Name)}, test.field(c))...)
			})
		err := halogen.NewPanel("fixture", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(resource).Check()
		if refused := err != nil && strings.Contains(err.Error(), "its table's Tree writes parent_id through the form's field of the same column"); refused == test.moves {
			t.Errorf("%s boots with %v", test.why, err)
		}
	}
}

func TestAnOptionsLimitSetsHowManyRecordsATreeSelectAndABoardLoad(t *testing.T) {
	client := fixture(t, forgeSections(panels.NewResource[models.Category]()).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).OptionsLimit(3))
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				Board(table.NewBoard(&c.ParentID).Relationship(&c.Parent, &c.Parent.Name).OptionsLimit(2))
		}))
	editor := tests.As(t, client, models.RoleEditor)

	if options := editor.GetJSON(menuPath + "/fields/parent_id/options").AssertOK().JSON[[]schema.SelectOption](); len(options) != 3 {
		t.Errorf("the tree loads %d sections, want 3", len(options))
	}
	page := halogentest.ReadPage[schema.ResourcesIndexProps](t, editor.Get(menuPath+"?layout=board").AssertOK())
	// The sections at the top have a column of their own.
	if columns, _ := page.BoardColumns.Value(); len(columns) != 3 {
		t.Errorf("the board has %d columns, want 3", len(columns))
	}
}
