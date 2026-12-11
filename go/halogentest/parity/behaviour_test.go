package parity

import (
	"context"
	"maps"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"forms/conditions":         conditions,
		"forms/field-presentation": fieldPresentation,
		"forms/live-fields":        liveFields,
		"forms/select-parents":     selectParents,
	})
}

func fieldPresentation(t testing.TB) []any {
	return []any{
		formCase("a required field's mark, its Markdown hint in a color with a tooltip on its icon, and its Markdown helper text", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewTextInput(&p.Title).
					Required().
					Hint(form.Markdown("Starts with `https://`")).
					HintColor(schema.ColorWarning).
					HintIcon("info").
					HintIconTooltip("Readers follow this link from feeds.").
					HelperText(form.Markdown("Read [the style guide](https://theforge.test/style).")).
					LiveValidation())
			}),
			none,
			role("textbox", "Title"), text("*"), text("required"), text("https://"), role("link", "the style guide"),
		),
		formCase("a required field without its mark, a slot after a label and a character count under an input", halogen.OperationEdit,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Slug).
						Required().
						WithoutRequiredMark().
						AfterLabel(form.NewTextSlot("Public").PrefixIcon("globe").Color(schema.ColorInfo)),
					form.NewTextInput(&p.Excerpt).MaxLength(160).BelowContent(form.NewCharacterCountSlot()),
				)
			}),
			map[string]any{"slug": "rust-in-production", "excerpt": "What a year of Rust services taught us."},
			role("textbox", "Slug"), text("Public"), role("textbox", "Excerpt"), text("39 / 160"),
		),
		formCase("a section whose fields' labels sit beside their inputs, and a field whose label does", halogen.OperationCreate,
			formOf(t, func(s *staff) *form.Form {
				return form.New(
					form.NewSection("Contact").
						InlineLabel().
						Schema(form.NewTextInput(&s.Email).Email(), form.NewTextInput(&s.Phone).Tel()),
					form.NewTextInput(&s.Website).URL().InlineLabel(),
				)
			}),
			none,
			role("heading", "Contact"), role("textbox", "Email"), role("textbox", "Phone"), role("textbox", "Website"),
		),
	}
}

func conditions(t testing.TB) []any {
	return []any{
		formCase("fields shown by comparisons with values and other fields, by their text and by how many items a list holds", halogen.OperationEdit,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Title),
					form.NewTextInput(&p.ReadingTime),
					form.NewTextInput(&p.Fee),
					form.NewTagsInput(&p.Tags),
					form.NewDateTimePicker(&p.PublishedAt),
					form.NewCallout("A long read").VisibleWhen(form.Field(&p.ReadingTime).Gte(20)),
					form.NewCallout("Free to read").VisibleWhen(form.Field(&p.Fee).LtField(form.Field(&p.ReadingTime))),
					form.NewTextInput(&p.Keywords).
						VisibleWhen(form.Field(&p.Title).Contains("Rust").And(form.Field(&p.Tags).CountGt(1))),
					form.NewTextInput(&p.Slug).
						VisibleWhen(form.Field(&p.PublishedAt).Gt(time.Date(2026, 1, 1, 0, 0, 0, 0, time.UTC))),
					form.NewTextarea(&p.Excerpt).
						VisibleWhen(form.Field(&p.Title).StartsWith("Learning").Or(form.Field(&p.Content).Blank())),
				)
			}),
			map[string]any{
				"title":        "Learning Rust",
				"reading_time": 25,
				"fee":          0,
				"tags":         []string{"rust", "tutorial"},
				"published_at": "2026-11-02T09:30:00Z",
			},
			text("A long read"), text("Free to read"), label("Keywords"), label("Slug"), label("Excerpt"),
		),
	}
}

func liveFields(t testing.TB) []any {
	return []any{
		formCase("fields that send their state as it changes, once the user leaves them, and once typing stops", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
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
			}),
			none,
			label("Category"), label("Title"), label("Keywords"), label("Slug"),
		),
	}
}

func selectParents(t testing.TB) []any {
	return []any{
		formCase("options that follow the values of two other fields", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
					form.NewTextInput(&p.ReadingTime),
					form.NewSelect(&p.Category).OptionsFunc(func(context.Context, []string) ([]schema.SelectOption, error) {
						return []schema.SelectOption{form.Option("rust", "Rust")}, nil
					}, &p.Status, &p.ReadingTime),
				)
			}),
			none,
			role("combobox", "Status"), role("combobox", "Category"),
		),
	}
}
