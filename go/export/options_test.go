package export

import (
	"context"
	"encoding/json/jsontext"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
)

type article struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	Body  string `json:"body"`
}

type loudness struct {
	Loud bool `json:"loud"`
}

type length struct {
	Words int `json:"words"`
}

type signature struct {
	Password string `json:"password"`
}

func (l loudness) of(text string) string {
	if l.Loud {
		return strings.ToUpper(text)
	}

	return text
}

func asksLoudness(in *loudness) []form.Component {
	return []form.Component{form.NewToggle(&in.Loud).Label("Loud")}
}

func exporterOf(t *testing.T, build func(a *article) *Exporter) (bind.Exporter, error) {
	t.Helper()
	probe, a := bind.NewProbe[article]()

	return build(a).BindExport(probe)
}

func TestAColumnReadsTheOptionsThatTheUserChose(t *testing.T) {
	exporter, err := exporterOf(t, func(a *article) *Exporter {
		return New(
			NewColumn(&a.Title).FormatOptionsFunc(func(_ context.Context, title any, options loudness) string { return options.of(title.(string)) }),
			NewColumn(&a.Body).StateOptionsFunc(func(_ context.Context, a *article, options loudness) any { return options.of(a.Body) }),
		).Options(asksLoudness)
	})
	if err != nil {
		t.Fatal(err)
	}
	for sent, want := range map[string][2]string{`{"loud":true}`: {"HELLO", "A BODY"}, `{"loud":false}`: {"Hello", "a body"}} {
		options, err := exporter.Options.Decode(jsontext.Value(sent))
		if err != nil {
			t.Fatal(err)
		}
		with := exporter.With(options)
		cells, err := with.Sheet(nil, []string{"", ""}, nil).Reader(t.Context(), &bind.Table{}, nil, nil).Cells(t.Context(), &article{Title: "Hello", Body: "a body"})
		if err != nil {
			t.Fatal(err)
		}
		if got := [2]string{cells[0].Text, cells[1].Text}; got != want {
			t.Errorf("under %s the file holds %q, not %q", sent, got, want)
		}
	}
}

func TestAColumnsAffixesReadInTheExportsLocale(t *testing.T) {
	words := langtest.Words{"by ": "của "}
	exporter, err := exporterOf(t, func(a *article) *Exporter {
		return New(NewColumn(&a.Title).Prefix("by ").Suffix("."))
	})
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string]string{"en": "by Hello.", "vi": "của Hello."} {
		ctx := words.In(t, locale)
		cells, err := exporter.Sheet(nil, []string{""}, nil).Reader(ctx, &bind.Table{}, nil, nil).Cells(ctx, &article{Title: "Hello"})
		if err != nil {
			t.Fatal(err)
		}
		if cells[0].Text != want {
			t.Errorf("the %s file holds %q, not %q", locale, cells[0].Text, want)
		}
	}
}

func TestAnExportRefusesAColumnWhoseOptionsItDoesntAskFor(t *testing.T) {
	reads := func(a *article) *Exporter {
		return New(NewColumn(&a.Title).FormatOptionsFunc(func(_ context.Context, title any, options loudness) string { return options.of(title.(string)) }))
	}
	for want, build := range map[string]func(a *article) *Exporter{
		"the export's title column reads export.loudness, which the dialog doesn't ask for: add its fields with Options": reads,
		"the export's title column reads export.loudness, but the dialog's Options ask for export.length": func(a *article) *Exporter {
			return reads(a).Options(func(in *length) []form.Component { return []form.Component{form.NewTextInput(&in.Words)} })
		},
		"its options' password field takes the current password, which a queue doesn't keep": func(a *article) *Exporter {
			return New(NewColumn(&a.Title)).Options(func(in *signature) []form.Component {
				return []form.Component{form.NewTextInput(&in.Password).Password().CurrentPassword()}
			})
		},
	} {
		if _, err := exporterOf(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error is %v, not %q", err, want)
		}
	}
}
