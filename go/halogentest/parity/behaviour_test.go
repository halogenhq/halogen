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
		"forms/live-fields":    liveFields,
		"forms/select-parents": selectParents,
	})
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
