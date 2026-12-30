package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
)

// placed is the path that place names among the files that a walk visits, with whether an item holds it.
func placed(t *testing.T, place string, walk func(visit fileVisitor) (bool, error)) (path string, nested bool) {
	t.Helper()
	if _, err := walk(func(file fileField) (jsontext.Value, error) {
		if at, _ := file.pathAt(place); at != "" {
			path, nested = at, file.nested
		}
		return nil, nil
	}); err != nil {
		t.Fatal(err)
	}

	return path, nested
}

func encoded(t *testing.T, values map[string]any) map[string]jsontext.Value {
	t.Helper()
	members := map[string]jsontext.Value{}
	for name, value := range values {
		member, err := json.Marshal(value)
		if err != nil {
			t.Fatal(err)
		}
		members[name] = member
	}

	return members
}

func TestAPlaceNamesAFileAmongTheEntriesOfAnAnswer(t *testing.T) {
	disk := &files.Storage{}
	entries := []bind.Entry{
		{Name: "title"},
		{Name: "cover", Files: disk},
		{Name: "slides", Files: disk, FileNames: "slide_names"},
		{Name: "speakers", Items: []bind.Entry{{Name: "name"}, {Name: "headshot", Files: disk}}},
	}
	speaker := map[string]any{"name": "Lan", "headshot": "headshots/lan.png"}
	values := map[string]any{
		"title":    "Notes",
		"cover":    "covers/a.png",
		"slides":   []any{"slides/a.pdf", "slides/b.pdf"},
		"speakers": []any{map[string]any{"values": map[string]any{"headshot": nil}}, map[string]any{"values": speaker}},
	}
	of := func(drawn bool) func(visit fileVisitor) (bool, error) {
		return func(visit fileVisitor) (bool, error) {
			return visit.entries(entries, encoded(t, values), filePlace{}, drawn)
		}
	}
	for place, want := range map[string]string{
		"cover":               "covers/a.png",
		"slides.1":            "slides/b.pdf",
		"speakers.1.headshot": "headshots/lan.png",
		"title":               "",
		"missing":             "",
		"cover.0":             "",
		"slides":              "",
		"slides.2":            "",
		"slides.-1":           "",
		"slides.0.0":          "",
		"speakers.0.headshot": "",
		"speakers.2.headshot": "",
		"speakers.headshot":   "",
		"speakers.1":          "",
		"covers/a.png":        "",
		"":                    "",
	} {
		if path, _ := placed(t, place, of(true)); path != want {
			t.Errorf("%q names %q, not %q", place, path, want)
		}
	}
	for place, nested := range map[string]bool{"cover": false, "slides.1": false, "speakers.1.headshot": true} {
		if _, item := placed(t, place, of(true)); item != nested {
			t.Errorf("%q is nested: %t", place, item)
		}
	}
	// A program that is kept from some fields reads the items as the column holds them.
	values["speakers"] = []any{speaker}
	if path, _ := placed(t, "speakers.0.headshot", of(false)); path != "headshots/lan.png" {
		t.Errorf("a stored item gives %q", path)
	}
	if places := entryPlaces(entries, ""); !slices.Equal(places, []string{"cover", "slides", "speakers.*.headshot"}) {
		t.Errorf("the places are %v", places)
	}
}

func TestAPlaceNamesAFileAmongTheFieldsOfAForm(t *testing.T) {
	field := func(name string) bind.Input { return bind.Input{Field: bind.Field{Column: name}} }
	file := func(name string) bind.Input {
		input := field(name)
		input.Upload = &files.Upload{}
		return input
	}
	article := file("article")
	article.Content = &bind.Content{}
	blocks, venue := field("blocks"), field("venue")
	blocks.Items = &bind.Items{Blocks: true, Kinds: []bind.ItemKind{{Block: "quote", Inputs: []bind.Input{field("text")}}, {Block: "sponsor", Inputs: []bind.Input{file("logo")}}}}
	venue.Items = &bind.Items{One: true, Kinds: []bind.ItemKind{{Inputs: []bind.Input{file("map")}}}}
	inputs := []bind.Input{article, file("slides"), blocks, venue}
	values := map[string]any{
		"article": "attachments/a.png",
		"slides":  []any{"slides/a.pdf"},
		"blocks":  []any{map[string]any{"type": "quote", "data": map[string]any{"logo": "logos/no.png"}}, map[string]any{"type": "sponsor", "data": map[string]any{"logo": "logos/a.png"}}},
		"venue":   map[string]any{"map": "maps/a.png"},
	}
	fields := func(visit fileVisitor) (bool, error) {
		return visit.inputs(inputs, encoded(t, values), filePlace{}, upload.Viewer{})
	}
	for place, want := range map[string]string{
		"slides.0":           "slides/a.pdf",
		"blocks.1.logo":      "logos/a.png",
		"venue.map":          "maps/a.png",
		"article":            "",
		"blocks.0.logo":      "",
		"blocks.1.data.logo": "",
		"blocks":             "",
		"venue":              "",
		"venue.0.map":        "",
	} {
		if path, _ := placed(t, place, fields); path != want {
			t.Errorf("%q names %q, not %q", place, path, want)
		}
	}
	// venue.map has the two segments of slides.0, and its names aren't the record's.
	for place, nested := range map[string]bool{"slides.0": false, "blocks.1.logo": true, "venue.map": true} {
		if _, item := placed(t, place, fields); item != nested {
			t.Errorf("%q is nested: %t", place, item)
		}
	}
	if places := inputPlaces(inputs, ""); !slices.Equal(places, []string{"slides", "blocks.*.logo", "venue.map"}) {
		t.Errorf("the places are %v", places)
	}
}
