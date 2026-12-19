package parity

import (
	"maps"
	"testing"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/text-input.json":       textInput,
		"v1/textarea.json":         textarea,
		"v1/toggle.json":           toggle,
		"v1/checkbox.json":         checkbox,
		"v1/date-time-picker.json": dateTimePicker,
		"v1/hidden.json":           hidden,
		"v1/field-state.json":      fieldState,
	})
}

func formOf[M any](t testing.TB, build func(p *M) *form.Form) schema.Form {
	t.Helper()
	probe, p := bind.NewProbe[M]()
	probe.AllowRelated()
	bound, err := build(p).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Schema
}

// shownFormOf is formOf's form as a request sees it, with what its functions decide for the request.
func shownFormOf[M any](t testing.TB, build func(p *M) *form.Form) schema.Form {
	t.Helper()
	probe, p := bind.NewProbe[M]()
	bound, err := build(p).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	shown, err := bind.Adjust(t.Context(), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}

	return shown
}

func textInput(t testing.TB) []conformance.Parts {
	withErrors := conformance.Parts{Form: new(formOf(t, func(p *post) *form.Form {
		return form.New(
			form.NewTextInput(&p.Title).Required().HelperText("Shown in lists and feeds."),
			form.NewTextInput(&p.Slug),
		)
	}))}

	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).
				Required().
				MaxLength(120).
				Placeholder("A headline").
				HelperText("Shown in lists and feeds.").
				Hint("Keep it short").
				HintIcon("info").
				Autofocus())
		}))},
		{Form: new(formOf(t, func(s *staff) *form.Form {
			return form.New(
				form.NewTextInput(&s.Email).Email().Unique(),
				form.NewTextInput(&s.Phone).Tel(),
				form.NewTextInput(&s.Website).URL(),
			)
		}))},
		{Form: new(formOf(t, func(s *staff) *form.Form {
			return form.New(form.NewTextInput(&s.Password).
				Password().
				Revealable().
				RequiredOn(schema.OperationCreate).
				Confirmed())
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Fee).Numeric().MinValue(0).MaxValue(10_000).Step(0.5).Prefix("$").Suffix("USD"),
				form.NewTextInput(&p.ReadingTime).Integer().MinValue(1).Suffix("min"),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewTextInput(&p.Slug).PrefixIcon("link").SuffixIcon("globe"))
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Slug).ReadOnly(),
				form.NewTextInput(&p.Title).DisabledOn(schema.OperationEdit),
				form.NewTextInput(&p.Excerpt).HiddenLabel(),
				form.NewTextInput(&p.Keywords).HiddenOn(schema.OperationEdit),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewToggle(&p.Published),
				form.NewTextInput(&p.Slug).
					VisibleWhen(form.Field(&p.Published).IsTrue()).
					RequiredWhen(form.Field(&p.Status).Eq("published")),
				form.NewTextInput(&p.Keywords).HiddenWhen(form.Field(&p.Status).IsIn("draft", "archived")),
				form.NewTextInput(&p.Excerpt).DisabledWhen(form.Field(&p.Title).Blank()),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).ColumnSpanFull(),
				form.NewTextInput(&p.Slug).
					ColumnSpan(2).
					ColumnStart(schema.NewResponsive(1).From(schema.ContainerSizeXL, 2)).
					ColumnOrder(schema.NewResponsive(0).From(schema.ContainerSizeXL, -1)),
			).ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSizeXL, 3))
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }))},
		withErrors,
	}
}

func textarea(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextarea(&p.Excerpt).Rows(3).MaxLength(300),
				form.NewTextarea(&p.Keywords).Autosize().Default("rust, ops"),
			)
		}))},
	}
}

func toggle(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewToggle(&p.Published).
					Default(true).
					OnIcon("eye").
					OffIcon("eye-off").
					OnColor(schema.ColorSuccess).
					OffColor(schema.ColorDanger),
				form.NewToggle(&p.Sponsored).WithoutInline(),
			)
		}))},
	}
}

func checkbox(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewCheckbox(&p.Published).Default(true),
				form.NewCheckbox(&p.Sponsored).Label("I disclose the sponsor").Accepted(),
				form.NewCheckbox(&p.Featured).Label("Leave it off the front page").Declined(),
			)
		}))},
	}
}

func dateTimePicker(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewDateTimePicker(&p.PublishedAt).Timezone("Europe/Paris").WithoutSeconds().PrefixIcon("calendar"),
				form.NewDatePicker(&p.EmbargoOn).
					MinDate(date.Date{Year: 2026, Month: 1, Day: 1}).
					MaxDate(date.Date{Year: 2026, Month: 12, Day: 31}).
					SuffixIcon("clock"),
				form.NewDateTimePicker(&p.CreatedAt).Disabled(),
			)
		}))},
	}
}

func hidden(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewHidden(&p.AuthorID).Default(3), form.NewTextInput(&p.Title))
		}))},
	}
}

func fieldState(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title),
				form.NewTextInput(&p.Category),
				form.NewTextInput(&p.Slug).DeriveFrom(&p.Title, schema.DeriveTransformUppercase),
				form.NewTextInput(&p.Excerpt).DeriveFrom(&p.Title, schema.DeriveTransformTrim),
				form.NewTextInput(&p.Keywords).DeriveFromTemplate("{} | {}", &p.Title, &p.Category),
			)
		}))},
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewToggle(&p.Published),
				form.NewTextInput(&p.Slug).VisibleWhen(form.Field(&p.Published).IsTrue()).DehydratedWhenHidden(),
			)
		}))},
	}
}
