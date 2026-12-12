package form_test

import (
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type talk struct {
	ID         int64                      `json:"id"`
	Deck       string                     `json:"deck"`
	DeckName   *string                    `json:"deck_name"`
	Slides     db.JSON[[]string]          `json:"slides"`
	SlideNames db.JSON[map[string]string] `json:"slide_names"`
	Handouts   []string                   `json:"handouts"`
	Pages      int                        `json:"pages"`
	Notes      db.JSON[map[string]int]    `json:"notes"`
}

func TestAFileUploadKeepsItsNamesInAFieldOfTheFormThatHoldsThem(t *testing.T) {
	for want, build := range map[string]func(p *talk) []form.Component{
		"": func(p *talk) []form.Component {
			return []form.Component{
				form.NewFileUpload(&p.Deck).StoreFileNamesIn(&p.DeckName), form.NewHidden(&p.DeckName),
				form.NewFileUpload(&p.Slides).StoreFileNamesIn(&p.SlideNames), form.NewHidden(&p.SlideNames),
			}
		},
		"the deck file upload keeps its file's name in pages, whose type int isn't a string: use a string or *string column": func(p *talk) []form.Component {
			return []form.Component{form.NewFileUpload(&p.Deck).StoreFileNamesIn(&p.Pages), form.NewHidden(&p.Pages)}
		},
		"the slides file upload keeps its files' names by path in notes, whose type db.JSON[map[string]int] isn't a map of strings": func(p *talk) []form.Component {
			return []form.Component{form.NewFileUpload(&p.Slides).StoreFileNamesIn(&p.Notes), form.NewHidden(&p.Notes)}
		},
		"the handouts file upload keeps its files' names by path in deck_name, whose type *string isn't a map of strings": func(p *talk) []form.Component {
			return []form.Component{form.NewFileUpload(&p.Handouts).StoreFileNamesIn(&p.DeckName), form.NewHidden(&p.DeckName)}
		},
		"the slides file upload keeps its files' names in slide_names, which no field of the form writes": func(p *talk) []form.Component {
			return []form.Component{form.NewFileUpload(&p.Slides).StoreFileNamesIn(&p.SlideNames)}
		},
	} {
		probe, p := bind.NewProbe[talk]()
		_, err := form.New(build(p)...).BindForm(probe)
		switch {
		case want == "" && err != nil:
			t.Errorf("the names bind with %v", err)
		case want != "" && (err == nil || !strings.Contains(err.Error(), want)):
			t.Errorf("want %q, got %v", want, err)
		}
	}
}
