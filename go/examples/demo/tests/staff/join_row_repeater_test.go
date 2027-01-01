package staff

import (
	"context"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A repeater over a belongs-to-many relationship's join rows, which The Forge
// places nowhere: Staff → Beats edits a beat's lead and start through its
// manager's join-row form. A desk panel of this test's own lists the staff
// with their beats in their form, each item a section and its join row,
// which a save syncs inside its transaction.
func desks(t *testing.T) *laraveltest.Client {
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	deny := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Deny("") }
	}
	members := halogen.For[models.User]().NewResource[models.User]().Slug("desks").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.User, models.User]{
			Owner:   "DeskPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.User) auth.Ability[models.User] { return allow() },
			Delete:  func(*models.User) auth.Ability[models.User] { return deny() },
		}).
		Form(func(u *models.User) *form.Form {
			return form.New(
				form.NewTextInput(&u.Name).Required(),
				form.NewBelongsToManyRepeater(&u.Categories, func(c *models.Category) *string { return &c.Name }).RelatedLabel("Section").Schema(func(b *models.Beat) []form.Component {
					return []form.Component{form.NewToggle(&b.LeadEditor), form.NewDatePicker(&b.Since)}
				}),
			)
		}).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
	sections := halogen.For[models.User]().NewResource[models.Category]().Slug("sections").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Category, models.User]{
			Owner:   "SectionPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.Category) auth.Ability[models.User] { return deny() },
			Delete:  func(*models.Category) auth.Ability[models.User] { return deny() },
		}).
		Form(func(c *models.Category) *form.Form { return form.New(form.NewTextInput(&c.Name).Required()) }).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("desks", policies.ViewPanel).Renderer(renderer).Resources(members, sections)

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

func TestARepeaterOfJoinRowsSyncsTheLinksAndWritesEachJoinRow(t *testing.T) {
	client := desks(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	member := tests.Hire(t, ctx, models.RoleEditor, "desks@forge.test")
	news := models.Category{PublicationID: forge.ID, Name: "Desk news", Slug: "desk-news"}
	releases := models.Category{PublicationID: forge.ID, Name: "Desk releases", Slug: "desk-releases"}
	guides := models.Category{PublicationID: forge.ID, Name: "Desk guides", Slug: "desk-guides"}
	for _, section := range []*models.Category{&news, &releases, &guides} {
		if err := model.Create(ctx, section); err != nil {
			t.Fatal(err)
		}
	}
	since := date.Of(time.Date(2024, time.March, 1, 0, 0, 0, 0, time.UTC))
	err := model.AttachWith(ctx, member, map[int64]db.Values{news.ID: {"lead_editor": true, "since": since}, releases.ID: {"lead_editor": false}}, "categories")
	if err != nil {
		t.Fatal(err)
	}
	editor := tests.AsUser(client, member)
	base := "/desks/desks/" + strconv.FormatInt(member.ID, 10)

	// Each item is a section and its join row, headed by the section's select.
	edit := editor.Get(base + "/edit").AssertOK()
	items := edit.Prop[[]map[string]any]("record.categories")
	if len(items) != 2 || items[0]["id"] != float64(news.ID) || items[0]["lead_editor"] != true || items[0]["since"] != "2024-03-01" ||
		items[1]["id"] != float64(releases.ID) || items[1]["lead_editor"] != false || items[1]["since"] != nil {
		t.Errorf("the edit page's items are %v", items)
	}
	children := edit.Prop[[]map[string]any]("resource.form.components.1.children")
	if len(children) != 3 || children[0]["name"] != "id" || children[0]["label"] != "Section" || children[1]["name"] != "lead_editor" {
		t.Errorf("the items' fields are %v", children)
	}

	// A save keeps News with another start, drops Releases and adds Guides.
	editor.From(base+"/edit").WithHeader("If-Match", "*").PatchJSON(base, map[string]any{
		"name": member.Name,
		"categories": []map[string]any{
			{"id": news.ID, "lead_editor": false, "since": "2025-01-15"},
			{"id": guides.ID, "lead_editor": true, "since": nil},
		},
	}).AssertRedirect(base + "/edit")
	var rows []struct {
		CategoryID int64      `db:"category_id"`
		LeadEditor bool       `db:"lead_editor"`
		Since      *date.Date `db:"since"`
	}
	if err := db.Table("category_user").Where("user_id", "=", member.ID).OrderBy("category_id").GetInto(ctx, &rows); err != nil {
		t.Fatal(err)
	}
	if len(rows) != 2 || rows[0].CategoryID != news.ID || rows[0].LeadEditor || rows[0].Since == nil || rows[0].Since.String() != "2025-01-15" ||
		rows[1].CategoryID != guides.ID || !rows[1].LeadEditor || rows[1].Since != nil {
		t.Errorf("the join rows are %+v", rows)
	}
}

func TestAnItemOfJoinRowsChoosesASectionOnceAndOneThatExists(t *testing.T) {
	client := desks(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	member := tests.Hire(t, ctx, models.RoleEditor, "desks@forge.test")
	news := models.Category{PublicationID: forge.ID, Name: "Desk news", Slug: "desk-news"}
	if err := model.Create(ctx, &news); err != nil {
		t.Fatal(err)
	}
	editor := tests.AsUser(client, member).WithHeader("Accept", "application/json")
	base := "/desks/desks/" + strconv.FormatInt(member.ID, 10)
	save := func(items []map[string]any) *webtest.Response {
		return editor.From(base+"/edit").WithHeader("If-Match", "*").PatchJSON(base, map[string]any{"name": member.Name, "categories": items})
	}

	save([]map[string]any{{"id": news.ID}, {"id": news.ID}}).AssertInvalid("categories.1.id")
	save([]map[string]any{{"id": news.ID + 1000}}).AssertInvalid("categories.0.id")
	save([]map[string]any{{"id": news.ID, "since": "next spring"}}).AssertInvalid("categories.0.since")
	linked, err := db.Table("category_user").Where("user_id", "=", member.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if linked != 0 {
		t.Errorf("a refused save linked %d sections", linked)
	}
}
