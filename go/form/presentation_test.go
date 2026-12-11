package form_test

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"path/filepath"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type article struct {
	ID      int64   `json:"id"`
	Title   string  `json:"title"`
	Slug    string  `json:"slug"`
	Excerpt *string `json:"excerpt"`
}

func TestAFieldsMarkdownSlotsAndLiveValidationDrawAsTheCorpusDoes(t *testing.T) {
	data, err := os.ReadFile(filepath.Join("..", "..", "conformance", "corpus", "v1", "field-presentation.json"))
	if err != nil {
		t.Fatal(err)
	}
	var corpus struct {
		Cases []struct {
			Form struct {
				Components jsontext.Value `json:"components"`
			} `json:"form"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(data, &corpus); err != nil {
		t.Fatal(err)
	}
	for i, build := range []func(a *article) *form.Form{
		func(a *article) *form.Form {
			return form.New(form.NewTextInput(&a.Title).
				Required().
				Hint(form.Markdown("Starts with `https://`")).
				HintColor(schema.ColorWarning).
				HintIcon("info").
				HintIconTooltip("Readers follow this link from feeds.").
				HelperText(form.Markdown("Read [the style guide](https://theforge.test/style).")).
				LiveValidation())
		},
		func(a *article) *form.Form {
			return form.New(
				form.NewTextInput(&a.Slug).
					Required().
					WithoutRequiredMark().
					AfterLabel(form.NewTextSlot("Public").PrefixIcon("globe").Color(schema.ColorInfo)),
				form.NewTextInput(&a.Excerpt).MaxLength(160).BelowContent(form.NewCharacterCountSlot()),
			)
		},
	} {
		probe, a := bind.NewProbe[article]()
		bound, err := build(a).BindForm(probe)
		if err != nil {
			t.Fatal(err)
		}
		got := mustJSON(t, bound.Schema.Components)
		if want := string(corpus.Cases[i].Form.Components); !equalJSON(t, got, want) {
			t.Errorf("case %d is\n%s\nnot\n%s", i, got, want)
		}
	}
}

func TestACharacterCountAfterALabelIsAProblem(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).AfterLabel(form.NewCharacterCountSlot()))
	})
	if err == nil {
		t.Error("a character count after the label binds")
	}
}
