package parity

import (
	"testing"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	declarations["v1/form-layouts.json"] = formLayouts
}

func formLayouts(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewSection("Publishing").
					Description("When readers see the post.").
					Schema(form.NewToggle(&p.Published)),
				form.NewSection("Search").
					Collapsible().
					Collapsed().
					Schema(form.NewTextInput(&p.Keywords)),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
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
		}))},
		{Form: new(formOf(t, func(s *staff) *form.Form {
			return form.New(
				form.NewFieldset("Contact").
					Columns(2).
					Schema(form.NewTextInput(&s.Email).Email(), form.NewTextInput(&s.Phone).Tel()),
				form.NewFieldset("Profile").
					WithoutBorder().
					Schema(form.NewTextInput(&s.Name)),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewCallout("Embargoed").Description("Don't share it before Monday.").Status(schema.StatusWarning),
				form.NewCallout("Published").Status(schema.StatusSuccess),
				form.NewCallout("Rejected").Status(schema.StatusDanger),
				form.NewCallout("Syndicated").Description("Edit it at the source.").Status(schema.StatusInfo),
				form.NewCallout("Sponsored").
					Color(schema.ColorPrimary).
					Icon("megaphone").
					VisibleWhen(form.Field(&p.Sponsored).IsTrue()),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTabs().
					Tab(form.NewTab("Content").Icon("file-text").Schema(form.NewTextInput(&p.Title))).
					Tab(form.NewTab("Search").Schema(form.NewTextInput(&p.Keywords))),
				form.NewTabs().
					Vertical().
					Tab(form.NewTab("Money").Schema(form.NewTextInput(&p.Fee).Numeric())),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewTabs().
				Tab(form.NewTab("Content").Schema(form.NewTextInput(&p.Title))).
				Tab(form.NewTab("Search").Schema(form.NewTextInput(&p.Keywords))))
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewWizard().
				Step(form.NewStep("Draft").
					Description("What the post says.").
					Icon("pencil").
					Schema(form.NewTextInput(&p.Title).Required())).
				Step(form.NewStep("Publish").Schema(form.NewToggle(&p.Published))))
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(entries.NewTextEntry(&p.CreatedAt).Label("Created").DateTime(), form.NewTextInput(&p.Title))
		}))},
	}
}

// layoutOptions builds the cases of forms/layout-options but the two whose
// section and callout show form actions, which layoutOptionsWithActions
// places among them.
func layoutOptions(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewSection("Money").
				Description("What the post costs.").
				Aside().
				Columns(2).
				Schema(form.NewTextInput(&p.Fee).Numeric(), form.NewTextInput(&p.ReadingTime).Numeric()))
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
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
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewWizard().
				Skippable().
				StartOnStep(2).
				SubmitLabel("Publish").
				CompletedIcon("check").
				Step(form.NewStep("Draft").Columns(2).Schema(form.NewTextInput(&p.Title), form.NewTextInput(&p.Slug))).
				Step(form.NewStep("Schedule").Schema(form.NewToggle(&p.Published))).
				Step(form.NewStep("Promote").Schema(form.NewToggle(&p.Featured))))
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewSection("Content").Schema(form.NewTextInput(&p.Title)),
				form.NewSection("Publishing").Schema(form.NewToggle(&p.Published)),
			).MaxWidth(schema.Width4XL).TableOfContents()
		}))},
	}
}
