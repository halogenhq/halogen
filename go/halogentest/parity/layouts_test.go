package parity

import (
	"encoding/json/v2"
	"os"
	"path/filepath"
	"reflect"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// formLayouts builds the cases of forms/form-layouts but "entries in a
// form, on the edit page", whose TextEntry waits for the entries (T70.15),
// so the declaration stays in known-missing.json until then.
func formLayouts(t testing.TB) []any {
	return []any{
		formCase("a section with a description, and one collapsed", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewSection("Publishing").
						Description("When readers see the post.").
						Schema(form.NewToggle(&p.Published)),
					form.NewSection("Search").
						Collapsible().
						Collapsed().
						Schema(form.NewTextInput(&p.Keywords)),
				)
			}),
			none,
			role("heading", "Publishing"), text("When readers see the post."), role("switch", "Published"), role("button", "Search"),
		),
		formCase("a grid and a group in their own columns", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewGrid().Columns(3).ColumnSpanFull().Schema(
						form.NewTextInput(&p.Title),
						form.NewTextInput(&p.Slug),
						form.NewTextInput(&p.Keywords),
					),
					form.NewGroup().
						Columns(2).
						VisibleWhen(form.Field(&p.Published).IsTrue()).
						Schema(form.NewDateTimePicker(&p.PublishedAt), form.NewDatePicker(&p.EmbargoOn)),
				)
			}),
			none,
			role("textbox", "Title"), role("textbox", "Slug"),
		),
		formCase("a fieldset, and one without its border", halogen.OperationCreate,
			formOf(t, func(s *staff) *form.Form {
				return form.New(
					form.NewFieldset("Contact").
						Columns(2).
						Schema(form.NewTextInput(&s.Email).Email(), form.NewTextInput(&s.Phone).Tel()),
					form.NewFieldset("Profile").
						WithoutBorder().
						Schema(form.NewTextInput(&s.Name)),
				)
			}),
			none,
			role("group", "Contact"), role("group", "Profile"), role("textbox", "Email"),
		),
		formCase("callouts of each status, with a color and an icon of their own", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewCallout("Embargoed").Description("Don't share it before Monday.").Status(halogen.StatusWarning),
					form.NewCallout("Published").Status(halogen.StatusSuccess),
					form.NewCallout("Rejected").Status(halogen.StatusDanger),
					form.NewCallout("Syndicated").Description("Edit it at the source.").Status(halogen.StatusInfo),
					form.NewCallout("Sponsored").
						Color(schema.ColorPrimary).
						Icon("megaphone").
						VisibleWhen(form.Field(&p.Sponsored).IsTrue()),
				)
			}),
			none,
			text("Embargoed"), text("Don't share it before Monday."), text("Published"), text("Rejected"), text("Syndicated"),
		),
		formCase("tabs with icons, and vertical tabs", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTabs().
						Tab(form.NewTab("Content").Icon("file-text").Schema(form.NewTextInput(&p.Title))).
						Tab(form.NewTab("Search").Schema(form.NewTextInput(&p.Keywords))),
					form.NewTabs().
						Vertical().
						Tab(form.NewTab("Money").Schema(form.NewTextInput(&p.Fee).Numeric())),
				)
			}),
			none,
			role("tab", "Content"), role("tab", "Search"), role("tab", "Money"), role("textbox", "Title"),
		),
		withProps(
			formCase("tabs that mark the fields of a failed save", halogen.OperationEdit,
				formOf(t, func(p *post) *form.Form {
					return form.New(form.NewTabs().
						Tab(form.NewTab("Content").Schema(form.NewTextInput(&p.Title))).
						Tab(form.NewTab("Search").Schema(form.NewTextInput(&p.Keywords))))
				}),
				map[string]any{"title": "Rust in production", "keywords": "rust"},
				role("tab", "Content"), text("The keywords may not be greater than 5 items."),
			),
			map[string]any{"errors": map[string]any{"keywords": "The keywords may not be greater than 5 items."}},
		),
		formCase("a wizard's steps with their descriptions and icons", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewWizard().
					Step(form.NewStep("Draft").
						Description("What the post says.").
						Icon("pencil").
						Schema(form.NewTextInput(&p.Title).Required())).
					Step(form.NewStep("Publish").Schema(form.NewToggle(&p.Published))))
			}),
			none,
			text("Draft"), text("What the post says."), text("Publish"), role("textbox", "Title"), roleNamed("button", "forms.wizard.next"),
		),
	}
}

// layoutOptions builds the cases of forms/layout-options but the two whose
// section and callout show form actions, which wait for the actions
// (T70.9), so the declaration stays in known-missing.json until then.
func layoutOptions(t testing.TB) []any {
	return []any{
		formCase("a section beside its heading, with columns of its own", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewSection("Money").
					Description("What the post costs.").
					Aside().
					Columns(2).
					Schema(form.NewTextInput(&p.Fee).Numeric(), form.NewTextInput(&p.ReadingTime).Numeric()))
			}),
			none,
			role("heading", "Money"), text("What the post costs."), label("Fee"),
		),
		formCase("tabs with badges and their own columns, which start on their second tab without a container", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewTabs().
					ActiveTab(2).
					WithoutContainer().
					PersistTab().
					Tab(form.NewTab("Content").
						Badge("New").
						BadgeColor(schema.ColorSuccess).
						Columns(2).
						Schema(form.NewTextInput(&p.Title), form.NewTextInput(&p.Slug))).
					Tab(form.NewTab("Credits").
						BadgeCount(&p.Author).
						Schema(form.NewTextInput(&p.Keywords))))
			}),
			none,
			role("tab", "Content New"), role("tab", "Credits 0"), role("textbox", "Keywords"),
		),
		formCase("a wizard whose steps the user may skip to, on its second step", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewWizard().
					Skippable().
					StartOnStep(2).
					SubmitLabel("Publish").
					CompletedIcon("check").
					Step(form.NewStep("Draft").Columns(2).Schema(form.NewTextInput(&p.Title), form.NewTextInput(&p.Slug))).
					Step(form.NewStep("Schedule").Schema(form.NewToggle(&p.Published))).
					Step(form.NewStep("Promote").Schema(form.NewToggle(&p.Featured))))
			}),
			none,
			text("Draft"), text("Promote"), role("switch", "Published"), roleNamed("button", "forms.wizard.next"),
		),
		formCase("a form with a table of contents, at its own width", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewSection("Content").Schema(form.NewTextInput(&p.Title)),
					form.NewSection("Publishing").Schema(form.NewToggle(&p.Published)),
				).MaxWidth(schema.Width4XL).TableOfContents()
			}),
			none,
			roleNamed("navigation", "forms.table_of_contents"), role("link", "Content"), role("link", "Publishing"), role("heading", "Content"),
		),
	}
}

func withProps(c map[string]any, props map[string]any) map[string]any {
	c["props"] = props

	return c
}

// TestTheLayoutsBuildTheCasesOfTheirFiles compares each case that Go builds of
// a layouts' file with the frozen case of the same name, and validates it
// against the contract, until the file's every case is built and its
// declaration joins declarations.
func TestTheLayoutsBuildTheCasesOfTheirFiles(t *testing.T) {
	for file, build := range map[string]func(testing.TB) []any{
		"form-layouts.json":   formLayouts,
		"layout-options.json": layoutOptions,
	} {
		data, err := os.ReadFile(filepath.Join(conformance, "corpus", "v1", file))
		if err != nil {
			t.Fatal(err)
		}
		var corpus struct {
			Cases []map[string]any `json:"cases"`
		}
		if err := json.Unmarshal(data, &corpus); err != nil {
			t.Fatal(err)
		}
		frozen := map[string]map[string]any{}
		for _, c := range corpus.Cases {
			frozen[c["name"].(string)] = c
		}
		for _, c := range build(t) {
			encoded, err := json.Marshal(c)
			if err != nil {
				t.Fatal(err)
			}
			var built map[string]any
			if err := json.Unmarshal(encoded, &built); err != nil {
				t.Fatal(err)
			}
			name, _ := built["name"].(string)
			want, ok := frozen[name]
			if !ok {
				t.Errorf("%s has no case %q", file, name)
				continue
			}
			if !reflect.DeepEqual(want, built) {
				expected, _ := json.Marshal(want)
				t.Errorf("%s, %q: the builders differ from the frozen case:\nexpected %s\nbuilt    %s", file, name, expected, encoded)
			}
			parts, err := halogentest.CorpusParts(encoded)
			if err != nil {
				t.Fatal(err)
			}
			for _, part := range parts {
				if err := halogentest.Validate(part.Definition, part.Value); err != nil {
					t.Errorf("%s, %q, %s: %v", file, name, part.Name, err)
				}
			}
		}
	}
}
