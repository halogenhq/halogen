package imports

import (
	"encoding/json/jsontext"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type reader struct {
	ID     int64  `json:"id"`
	Email  string `json:"email"`
	Source string `json:"source"`
}

type welcome struct {
	SendConfirmation bool `json:"send_confirmation"`
}

type signUp struct {
	Meetup string `json:"meetup"`
	Trim   bool   `json:"trim"`
}

func asksSignUp(in *signUp) []form.Component {
	return []form.Component{form.NewTextInput(&in.Meetup), form.NewToggle(&in.Trim)}
}

func importerOf(t *testing.T, build func(r *reader, in *welcome) *Importer) (bind.Importer, error) {
	t.Helper()
	probe, r := bind.NewProbe[reader]()
	in := new(welcome)
	probe.WithExtra(bind.ProbeOf(in))

	return build(r, in).BindImport(probe)
}

func TestAnImportReadsTheOptionsThatTheUserChose(t *testing.T) {
	importer, err := importerOf(t, func(r *reader, in *welcome) *Importer {
		return New(NewColumn(&r.Email).CastOptionsFunc(func(text string, options signUp) string {
			if options.Trim {
				return strings.TrimPrefix(text, "mailto:")
			}
			return text
		})).
			FillOnCreateFunc(&r.Source, func(options signUp) string { return options.Meetup }).
			FillOnCreateFunc(&in.SendConfirmation, func(options signUp) bool { return options.Meetup != "" }).
			Options(asksSignUp)
	})
	if err != nil {
		t.Fatal(err)
	}
	options, err := importer.Options.Decode(jsontext.Value(`{"meetup":"Hanoi Rust","trim":true}`))
	if err != nil {
		t.Fatal(err)
	}
	with := importer.With(options)
	if cell, _, err := with.Columns[0].Value("mailto:ann@example.com", schema.Component{}, time.UTC); string(cell) != `"ann@example.com"` || err != nil {
		t.Errorf("the email's cell reads %s, %v", cell, err)
	}
	if with.Fill["source"] != "Hanoi Rust" || with.Fill["send_confirmation"] != true {
		t.Errorf("a new reader is filled with %v", with.Fill)
	}
	if len(importer.Fill) > 0 {
		t.Errorf("the options changed the import of the next user: %v", importer.Fill)
	}
}

func TestAnImportRefusesWhatItsOptionsCantGive(t *testing.T) {
	for want, build := range map[string]func(r *reader, in *welcome) *Importer{
		"the import's fill of source reads imports.signUp, which the dialog doesn't ask for: add its fields with Options": func(r *reader, _ *welcome) *Importer {
			return New(NewColumn(&r.Email)).FillOnCreateFunc(&r.Source, func(options signUp) string { return options.Meetup })
		},
		"the import column send_confirmation is a field of the form's extra input, which no file holds: fill it with FillOnCreateFunc": func(_ *reader, in *welcome) *Importer {
			return New(NewColumn(&in.SendConfirmation))
		},
	} {
		if _, err := importerOf(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error is %v, not %q", err, want)
		}
	}
}
