package parity

import (
	"context"
	"maps"
	"testing"
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/conditions.json":         conditions,
		"v1/field-presentation.json": fieldPresentation,
		"v1/live-fields.json":        liveFields,
		"v1/save-buttons.json":       saveButtons,
		"v1/select-parents.json":     selectParents,
	})
}

func fieldPresentation(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).
				Required().
				Hint(form.Markdown("Starts with `https://`")).
				HintColor(schema.ColorWarning).
				HintIcon("info").
				HintIconTooltip("Readers follow this link from feeds.").
				HelperText(form.Markdown("Read [the style guide](https://theforge.test/style).")).
				LiveValidation())
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Slug).
					Required().
					WithoutRequiredMark().
					AfterLabel(form.NewTextSlot("Public").PrefixIcon("globe").Color(schema.ColorInfo)),
				form.NewTextInput(&p.Excerpt).MaxLength(160).BelowContent(form.NewCharacterCountSlot()),
			)
		}))},
		{Form: new(formOf(t, func(s *staff) *form.Form {
			return form.New(
				form.NewSection("Contact").
					InlineLabel().
					Schema(form.NewTextInput(&s.Email).Email(), form.NewTextInput(&s.Phone).Tel()),
				form.NewTextInput(&s.Website).URL().InlineLabel(),
			)
		}))},
	}
}

func conditions(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title),
				form.NewTextInput(&p.ReadingTime),
				form.NewTextInput(&p.Fee),
				form.NewTagsInput(&p.Tags),
				form.NewDateTimePicker(&p.PublishedAt),
				form.NewCallout("A long read").VisibleWhen(form.Field(&p.ReadingTime).GTE(20)),
				form.NewCallout("Free to read").VisibleWhen(form.Field(&p.Fee).LTField(form.Field(&p.ReadingTime))),
				form.NewTextInput(&p.Keywords).
					VisibleWhen(form.Field(&p.Title).Contains("Rust").And(form.Field(&p.Tags).CountGt(1))),
				form.NewTextInput(&p.Slug).
					VisibleWhen(form.Field(&p.PublishedAt).GT(time.Date(2026, 1, 1, 0, 0, 0, 0, time.UTC))),
				form.NewTextarea(&p.Excerpt).
					VisibleWhen(form.Field(&p.Title).StartsWith("Learning").Or(form.Field(&p.Content).Blank())),
			)
		}))},
	}
}

func liveFields(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			fillSlug := func(_ context.Context, state *form.State) error {
				title, _ := state.Get(&p.Title)
				state.Set(&p.Slug, title)
				return nil
			}
			return form.New(
				form.NewSelect(&p.Category).
					Options(form.Option("news", "News"), form.Option("guides", "Guides")).
					AfterStateUpdated(fillSlug),
				form.NewTextInput(&p.Title).LiveOnBlur().AfterStateUpdated(fillSlug),
				form.NewTextInput(&p.Keywords).LiveDebounced(500*time.Millisecond).AfterStateUpdated(fillSlug),
				form.NewTextInput(&p.Slug),
			)
		}))},
	}
}

func saveButtons(t testing.TB) []conformance.Parts {
	probe, p := bind.NewProbe[post]()
	probe.AllowSaveButtons()
	bound, err := form.New(
		form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
		form.NewTextInput(&p.Keywords),
	).SaveButtons(
		form.NewSaveButton("send-to-press").Set(&p.Status, "published").VisibleWhen(form.Field(&p.Status).Eq("draft")),
		form.NewSaveButton("retire").Label("Retire the article").Set(&p.Status, "draft").Set(&p.Keywords, nil).
			HiddenOn(schema.OperationCreate).
			HiddenWhen(form.Field(&p.Status).Eq("draft")),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.SaveButtons, err = bind.ResolveSaveButtons(t.Context(), bound.SaveButtons); err != nil {
		t.Fatal(err)
	}

	return []conformance.Parts{{Form: &bound.Schema}}
}

func selectParents(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
				form.NewTextInput(&p.ReadingTime),
				form.NewSelect(&p.Category).OptionsFunc(func(context.Context, []string) ([]schema.SelectOption, error) {
					return []schema.SelectOption{{Value: "rust", Label: "Rust"}}, nil
				}, &p.Status, &p.ReadingTime),
			)
		}))},
	}
}

func choiceParents(t testing.TB) []conformance.Parts {
	offering := func(option schema.SelectOption) func(context.Context, []string) ([]schema.SelectOption, error) {
		return func(context.Context, []string) ([]schema.SelectOption, error) {
			return []schema.SelectOption{option}, nil
		}
	}
	rust := offering(schema.SelectOption{Value: "rust", Label: "Rust"})

	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
				form.NewRadio(&p.Category).OptionsFunc(rust, &p.Status),
				form.NewCheckboxList(&p.Tags).OptionsFunc(rust, &p.Status, &p.Category),
				form.NewToggleButtons(&p.Channels).Multiple().OptionsFunc(offering(schema.SelectOption{Value: "web", Label: "Website"}), &p.Status),
			)
		}))},
	}
}
