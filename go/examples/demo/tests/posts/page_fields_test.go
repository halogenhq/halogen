package posts

import (
	"context"
	"errors"
	"reflect"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// drawer is a section of the magazine without its title.
type drawer struct {
	model.Model

	ID        int64     `json:"id"`
	ParentID  *int64    `json:"parent_id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	Color     *string   `json:"color"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Parent *drawer `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
}

func (drawer) TableName() string { return "categories" }

type motto struct {
	Text string `json:"text"`
}

// Two fields on one column, which The Forge places nowhere: each of its
// forms shows one field for a column on both pages. A drawers panel of this
// test's own gives the create page and the edit page each their own select
// of the parent and of the color, and a page whose version is version's.
func drawers(t *testing.T, version func(context.Context) (string, error)) *laraveltest.Client {
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	named := func(name string) func(context.Context, *model.Builder[drawer], *models.User) (*model.Builder[drawer], error) {
		return func(_ context.Context, query *model.Builder[drawer], _ *models.User) (*model.Builder[drawer], error) {
			return query.WhereEq("name", name), nil
		}
	}
	colors := func(label string) func(context.Context, []string) ([]schema.SelectOption, error) {
		return func(context.Context, []string) ([]schema.SelectOption, error) {
			return []schema.SelectOption{{Value: "#c9f31d", Label: label}}, nil
		}
	}
	found := func(label string) func(context.Context, string) ([]schema.SelectOption, error) {
		return func(ctx context.Context, _ string) ([]schema.SelectOption, error) { return colors(label)(ctx, nil) }
	}
	users := halogen.For[models.User]()
	resource := users.NewResource[drawer]().Slug("drawers").
		Policy(halogen.Policy[drawer, models.User]{
			Owner:   "DrawerPolicy",
			ViewAny: allow,
			Create:  allow,
			Update:  func(*drawer) auth.Ability[models.User] { return allow() },
			Delete:  func(*drawer) auth.Ability[models.User] { return allow() },
		}).
		Form(func(d *drawer) *form.Form {
			return form.New(
				form.NewTextInput(&d.Name).Required(),
				form.NewTextInput(&d.Slug).Required(),
				form.NewSelect(&d.ParentID).Relationship(&d.Parent, &d.Parent.Name).QueryFunc(named("Kiln")).CreateOptionForm().VisibleOn(schema.OperationCreate),
				form.NewSelect(&d.ParentID).Relationship(&d.Parent, &d.Parent.Name).QueryFunc(named("Anvil")).TableSelect().HiddenOn(schema.OperationCreate),
				form.NewSelect(&d.Color).SearchResultsFunc(found("Chlorine, in print")).OptionLabelsFunc(colors("Chlorine, in print")).HiddenOn(schema.OperationCreate),
				form.NewSelect(&d.Color).SearchResultsFunc(found("Chlorine, in draft")).OptionLabelsFunc(colors("Chlorine, in draft")).Default("#c9f31d").VisibleOn(schema.OperationCreate),
			)
		}).
		Table(func(d *drawer) *table.Table { return table.New(table.NewTextColumn(&d.Name)) })
	page := halogen.NewPage[motto]("Motto", policies.ViewPanel).
		Form(func(m *motto) *form.Form { return form.New(form.NewTextInput(&m.Text).Required()) }).
		MountFunc(func(context.Context, *models.User) (*motto, error) { return &motto{Text: "Strike while hot"}, nil }).
		VersionFunc(func(ctx context.Context, _ *models.User) (string, error) { return version(ctx) }).
		SubmitFunc(func(context.Context, *models.User, motto) (*halogen.Notification, error) { return nil, nil })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("drawers", policies.ViewPanel).Path("/desk").Renderer(renderer).Resources(resource).Pages(page)

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

func TestEachPageAsksAndShowsItsOwnOfTwoFieldsOnOneColumn(t *testing.T) {
	client := drawers(t, func(context.Context) (string, error) { return "2", nil })
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	section := func(name, slug string, parent *int64, color *string) models.Category {
		category := models.Category{PublicationID: forge.ID, Name: name, Slug: slug, ParentID: parent, Color: color}
		if err := model.Create(ctx, &category); err != nil {
			t.Fatal(err)
		}
		return category
	}
	kiln, anvil := section("Kiln", "kiln", nil, nil), section("Anvil", "anvil", nil, nil)
	edited := section("Tongs", "tongs", &anvil.ID, new("#c9f31d"))
	key := func(id int64) string { return strconv.FormatInt(id, 10) }
	editor := tests.AsUser(client, tests.Hire(t, ctx, models.RoleEditor, "drawers@forge.test"))

	const fields = "/desk/drawers/fields/"
	of := "?record=" + key(edited.ID)
	editor.GetJSON(fields + "parent_id/options").AssertOK().AssertExactJSON([]map[string]any{{"value": key(kiln.ID), "label": "Kiln"}})
	editor.GetJSON(fields + "parent_id/options" + of).AssertOK().AssertExactJSON([]map[string]any{{"value": key(anvil.ID), "label": "Anvil"}})
	editor.GetJSON(fields + "color/options?search=chlorine").AssertOK().AssertExactJSON([]map[string]any{{"value": "#c9f31d", "label": "Chlorine, in draft"}})
	editor.GetJSON(fields + "color/options" + of + "&search=chlorine").AssertOK().AssertExactJSON([]map[string]any{{"value": "#c9f31d", "label": "Chlorine, in print"}})

	// The create page's select creates a record, and the edit page's chooses from the table.
	editor.GetJSON(fields+"parent_id/option-form").AssertOK().AssertJSONPath("optionLabels", map[string]any{"color": "Chlorine, in draft"})
	editor.GetJSON(fields + "parent_id/option-form" + of).AssertForbidden()
	editor.GetJSON(fields + "parent_id/table").AssertForbidden()
	editor.GetJSON(fields + "parent_id/table" + of).AssertOK()
	modalsAt := func(page *webtest.Response, at int) []string {
		shown := page.Prop[map[string]any]("resource.form.components." + strconv.Itoa(at))
		var modals []string
		for _, modal := range []string{"createOptionForm", "editOptionForm", "tableSelect"} {
			if shown[modal] == true {
				modals = append(modals, modal)
			}
		}
		return modals
	}
	create := editor.Get("/desk/drawers/create").AssertOK()
	edit := editor.Get("/desk/drawers/" + key(edited.ID) + "/edit").AssertOK()
	for _, page := range []*webtest.Response{create, edit} {
		if creates, chooses := modalsAt(page, 2), modalsAt(page, 3); !reflect.DeepEqual(creates, []string{"createOptionForm"}) || !reflect.DeepEqual(chooses, []string{"tableSelect"}) {
			t.Errorf("the create page's select opens %v, and the edit page's %v", creates, chooses)
		}
	}

	if got, want := create.Prop[map[string]any]("optionLabels"), (map[string]any{"color": "Chlorine, in draft"}); !reflect.DeepEqual(got, want) {
		t.Errorf("the create page labels %v, not %v", got, want)
	}
	if got, want := edit.Prop[map[string]any]("optionLabels"), (map[string]any{"color": "Chlorine, in print", "parent_id": "Anvil"}); !reflect.DeepEqual(got, want) {
		t.Errorf("the edit page labels %v, not %v", got, want)
	}

	// A save takes what its own page's select offers.
	save := func(parent int64) *webtest.Response {
		return editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/desk/drawers/"+key(kiln.ID), map[string]any{"name": "Kiln", "slug": "kiln", "parent_id": parent})
	}
	save(edited.ID).AssertUnprocessable().AssertInvalid("parent_id")
	save(anvil.ID).AssertRedirect("/desk/drawers/" + key(kiln.ID) + "/edit")
}

func TestAnInvalidPageSaveReadsItsVersionInItsTransaction(t *testing.T) {
	const page = "/desk/motto"
	var broken error
	isHeld := false
	client := drawers(t, func(ctx context.Context) (string, error) {
		isHeld = db.InTransaction(ctx)
		return "2", broken
	})
	editor := tests.AsUser(client, tests.Hire(t, client.Context(), models.RoleEditor, "drawers@forge.test")).From(page)
	shown := editor.Get(page).AssertOK().Prop[string]("record.$version")
	invalid := map[string]any{"text": ""}

	editor.WithHeader("If-Match", shown).PatchJSON(page, invalid).AssertUnprocessable().AssertInvalid("text")
	if !isHeld {
		t.Error("the save read its version outside its transaction")
	}
	editor.WithHeader("If-Match", `"older"`).PatchJSON(page, invalid).AssertFlash("conflict.version", shown).AssertFlash("conflict.theirs.text", "Strike while hot")

	broken = errors.New("the version's store is away")
	editor.WithoutRedirects().WithHeader("If-Match", shown).PatchJSON(page, invalid).AssertRedirect(page).AssertReported(broken)
}
