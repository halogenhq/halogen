package parity

import (
	"maps"
	"testing"

	"go.laravel.com/date"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"forms/text-input":       textInput,
		"forms/textarea":         textarea,
		"forms/toggle":           toggle,
		"forms/checkbox":         checkbox,
		"forms/date-time-picker": dateTimePicker,
		"forms/hidden":           hidden,
		"forms/field-state":      fieldState,
	})
}

// formOf binds the form that build declares over a probe of M.
func formOf[M any](t testing.TB, build func(p *M) *form.Form) schema.Form {
	t.Helper()
	probe, p := bind.NewProbe[M]()
	bound, err := build(p).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Schema
}

// formCase is a case of a form's corpus file: the form on the page of
// operation, filled with record, and what the page shows.
func formCase(name string, operation halogen.Operation, form schema.Form, record map[string]any, expect ...any) map[string]any {
	return map[string]any{"name": name, "operation": operation, "form": form, "record": record, "expect": expect}
}

func role(role, name string) map[string]any { return map[string]any{"role": role, "name": name} }

func roleNamed(role, message string) map[string]any {
	return map[string]any{"role": role, "name": map[string]any{"message": message}}
}

func text(text string) map[string]any { return map[string]any{"text": text} }

func label(label string) map[string]any { return map[string]any{"label": label} }

var none = map[string]any{}

func textInput(t testing.TB) []any {
	withErrors := formCase("a failed save's errors, on the edit page", halogen.OperationEdit,
		formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).Required().HelperText("Shown in lists and feeds."),
				form.NewTextInput(&p.Slug),
			)
		}),
		map[string]any{"title": "", "slug": "rust"},
		role("textbox", "Title"), text("The title field is required."), text("The slug has already been taken."),
	)
	withErrors["props"] = map[string]any{"errors": map[string]any{
		"title": "The title field is required.",
		"slug":  "The slug has already been taken.",
	}}

	return []any{
		formCase("a required input with its helper text, hint and placeholder", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewTextInput(&p.Title).
					Required().
					MaxLength(120).
					Placeholder("A headline").
					HelperText("Shown in lists and feeds.").
					Hint("Keep it short").
					HintIcon("info").
					Autofocus())
			}),
			none,
			role("textbox", "Title"), text("Shown in lists and feeds."), text("Keep it short"),
		),
		formCase("an email, a phone number and a URL", halogen.OperationCreate,
			formOf(t, func(s *staff) *form.Form {
				return form.New(
					form.NewTextInput(&s.Email).Email().Unique(),
					form.NewTextInput(&s.Phone).Tel(),
					form.NewTextInput(&s.Website).URL(),
				)
			}),
			none,
			role("textbox", "Email"), role("textbox", "Phone"), role("textbox", "Website"),
		),
		formCase("a password that can be revealed, and its confirmation", halogen.OperationCreate,
			formOf(t, func(s *staff) *form.Form {
				return form.New(form.NewTextInput(&s.Password).
					Password().
					Revealable().
					RequiredOn(halogen.OperationCreate).
					Confirmed())
			}),
			none,
			roleNamed("button", "forms.fields.password.show"),
		),
		formCase("a number with bounds, a step, a prefix and a suffix", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Fee).Numeric().MinValue(0).MaxValue(10_000).Step(0.5).Prefix("$").Suffix("USD"),
					form.NewTextInput(&p.ReadingTime).Integer().MinValue(1).Suffix("min"),
				)
			}),
			none,
			role("spinbutton", "Fee"), role("spinbutton", "Reading time"), text("$"), text("USD"),
		),
		formCase("icons before and after the input", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewTextInput(&p.Slug).PrefixIcon("link").SuffixIcon("globe"))
			}),
			none,
			role("textbox", "Slug"),
		),
		formCase("read-only, disabled and with a hidden label, on the edit page", halogen.OperationEdit,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Slug).ReadOnly(),
					form.NewTextInput(&p.Title).DisabledOn(halogen.OperationEdit),
					form.NewTextInput(&p.Excerpt).HiddenLabel(),
					form.NewTextInput(&p.Keywords).HiddenOn(halogen.OperationEdit),
				)
			}),
			map[string]any{"slug": "rust-in-production", "title": "Rust in production", "excerpt": "A year of Rust."},
			role("textbox", "Slug"), role("textbox", "Title"), role("textbox", "Excerpt"),
		),
		formCase("conditions on the form's values", halogen.OperationEdit,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewToggle(&p.Published),
					form.NewTextInput(&p.Slug).
						VisibleWhen(form.Field(&p.Published).IsTrue()).
						RequiredWhen(form.Field(&p.Status).Eq("published")),
					form.NewTextInput(&p.Keywords).HiddenWhen(form.Field(&p.Status).IsIn("draft", "archived")),
					form.NewTextInput(&p.Excerpt).DisabledWhen(form.Field(&p.Title).Blank()),
				)
			}),
			map[string]any{"published": true, "status": "published", "slug": "hello", "title": ""},
			role("switch", "Published"), role("textbox", "Slug"), role("textbox", "Keywords"), role("textbox", "Excerpt"),
		),
		formCase("column spans and starts in a responsive grid", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Title).ColumnSpanFull(),
					form.NewTextInput(&p.Slug).
						ColumnSpan(2).
						ColumnStart(schema.NewResponsive(1).From(schema.ContainerSizeXL, 2)).
						ColumnOrder(schema.NewResponsive(0).From(schema.ContainerSizeXL, -1)),
				).ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSizeXL, 3))
			}),
			none,
			role("textbox", "Title"), role("textbox", "Slug"),
		),
		formCase("on the View page, read-only", halogen.OperationView,
			formOf(t, func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }),
			map[string]any{"title": "Rust in production"},
			role("textbox", "Title"),
		),
		withErrors,
	}
}

func textarea(t testing.TB) []any {
	return []any{formCase("a textarea with its rows, one that grows, and a default", halogen.OperationCreate,
		formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextarea(&p.Excerpt).Rows(3).MaxLength(300),
				form.NewTextarea(&p.Keywords).Autosize().Default("rust, ops"),
			)
		}),
		none,
		role("textbox", "Excerpt"), role("textbox", "Keywords"),
	)}
}

func toggle(t testing.TB) []any {
	return []any{formCase("a toggle with its icons and colors, and one beside its label", halogen.OperationCreate,
		formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewToggle(&p.Published).
					Default(true).
					OnIcon("eye").
					OffIcon("eye-off").
					OnColor(schema.ColorSuccess).
					OffColor(schema.ColorDanger),
				form.NewToggle(&p.Sponsored).WithoutInline(),
			)
		}),
		none,
		role("switch", "Published"), role("switch", "Sponsored"),
	)}
}

func checkbox(t testing.TB) []any {
	return []any{formCase("a checked checkbox, and one that must be accepted", halogen.OperationCreate,
		formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewCheckbox(&p.Published).Default(true),
				form.NewCheckbox(&p.Sponsored).Label("I disclose the sponsor").Accepted(),
				form.NewCheckbox(&p.Featured).Label("Leave it off the front page").Declined(),
			)
		}),
		none,
		role("checkbox", "Published"), role("checkbox", "I disclose the sponsor"), role("checkbox", "Leave it off the front page"),
	)}
}

func dateTimePicker(t testing.TB) []any {
	return []any{formCase("a date and time, a date between bounds, and one without seconds in a time zone", halogen.OperationEdit,
		formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewDateTimePicker(&p.PublishedAt).Timezone("Europe/Paris").WithoutSeconds().PrefixIcon("calendar"),
				form.NewDatePicker(&p.EmbargoOn).
					MinDate(date.Date{Year: 2026, Month: 1, Day: 1}).
					MaxDate(date.Date{Year: 2026, Month: 12, Day: 31}).
					SuffixIcon("clock"),
				form.NewDateTimePicker(&p.CreatedAt).Disabled(),
			)
		}),
		map[string]any{"published_at": "2026-11-02T09:30:00Z", "embargo_on": "2026-11-01", "created_at": "2026-10-30T12:00:00Z"},
		label("Published at"), label("Embargo on"), label("Created at"),
	)}
}

func hidden(t testing.TB) []any {
	return []any{formCase("a hidden value beside a field", halogen.OperationCreate,
		formOf(t, func(p *post) *form.Form {
			return form.New(form.NewHidden(&p.AuthorID).Default(3), form.NewTextInput(&p.Title))
		}),
		none,
		role("textbox", "Title"),
	)}
}

func fieldState(t testing.TB) []any {
	return []any{
		formCase("fields that derive their value in uppercase, trimmed or from a template over other fields", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Title),
					form.NewTextInput(&p.Category),
					form.NewTextInput(&p.Slug).DeriveFrom(&p.Title, schema.DeriveTransformUppercase),
					form.NewTextInput(&p.Excerpt).DeriveFrom(&p.Title, schema.DeriveTransformTrim),
					form.NewTextInput(&p.Keywords).DeriveFromTemplate("{} | {}", &p.Title, &p.Category),
				)
			}),
			none,
			role("textbox", "Title"), role("textbox", "Category"), role("textbox", "Slug"), role("textbox", "Excerpt"), role("textbox", "Keywords"),
		),
		formCase("a field that keeps its value while a condition hides it", halogen.OperationEdit,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewToggle(&p.Published),
					form.NewTextInput(&p.Slug).VisibleWhen(form.Field(&p.Published).IsTrue()).DehydratedWhenHidden(),
				)
			}),
			map[string]any{"published": false, "slug": "hello"},
			role("switch", "Published"),
		),
	}
}
