package form_test

import (
	"context"
	"encoding/json/v2"
	"errors"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
)

type clipping struct {
	ID     int64    `json:"id"`
	Title  string   `json:"title"`
	Labels []string `json:"labels" db:"-"`
}

// labels keeps each clipping's labels, which a table of their own would hold.
type labels struct{}

func (labels) Load(_ context.Context, records []*clipping) ([][]string, error) {
	return make([][]string, len(records)), nil
}

func (labels) Save(context.Context, *clipping, []string, *form.Save) (*form.Change, error) {
	return nil, nil
}

func TestARelatedFieldKeepsItsValueUnderItsJSONNameAlone(t *testing.T) {
	probe, c := bind.NewProbe[clipping]()
	bound, err := form.New(
		form.NewTextInput(&c.Title),
		form.NewRelatedCustomField[clipping](&c.Labels, "LabelsInput", labels{}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if field := bound.Inputs[1]; field.Field.Column != "labels" || field.RelatedValue == nil || bound.Inputs[0].RelatedValue != nil {
		t.Errorf("the fields bind %+v", bound.Inputs)
	}

	probe, c = bind.NewProbe[clipping]()
	_, err = form.New(form.NewRelatedCustomField[clipping](&c.Title, "LabelsInput", titles{})).BindForm(probe)
	if err == nil || !strings.Contains(err.Error(), "is a column: give it a field of its own that no column holds") {
		t.Errorf("a related value over a column binds: %v", err)
	}
}

type titles struct{}

func (titles) Load(_ context.Context, records []*clipping) ([]string, error) {
	return make([]string, len(records)), nil
}

func (titles) Save(context.Context, *clipping, string, *form.Save) (*form.Change, error) {
	return nil, nil
}

// tags imports a cell's tags, and copies them to a replica, whose save may roll back.
type tags struct {
	labels
	source, replica *clipping
	undone          bool
}

func (t *tags) Save(_ context.Context, _ *clipping, _ []string, save *form.Save) (*form.Change, error) {
	save.OnRollback(func(context.Context) { t.undone = true })

	return nil, nil
}

func (t *tags) Replicate(_ context.Context, source, replica *clipping, _ *form.Save) error {
	t.source, t.replica = source, replica

	return nil
}

func (*tags) Import(_ context.Context, cell string) ([]string, error) {
	return strings.Split(cell, ", "), nil
}

func TestARelatedValueImportsAndCopiesItselfThroughItsOwnMethodsAlone(t *testing.T) {
	erased := func(value form.RelatedValue[clipping, []string]) bind.RelatedValue {
		probe, c := bind.NewProbe[clipping]()
		bound, err := form.New(form.NewRelatedCustomField[clipping](&c.Labels, "LabelsInput", value)).BindForm(probe)
		if err != nil {
			t.Fatal(err)
		}
		return bound.Inputs[0].RelatedValue
	}
	ctx := context.Background()
	rollsBack := bind.RelatedSave{Created: true, OnRollback: func(undo func(context.Context)) { undo(ctx) }}
	source, replica := &clipping{ID: 1}, &clipping{ID: 2}

	kept := &tags{}
	value := erased(kept)
	imported, err := value.Import(ctx, "go, rust")
	if read, _ := imported.([]string); !value.Imports() || err != nil || !slices.Equal(read, []string{"go", "rust"}) {
		t.Errorf("the tags import %v: %v", imported, err)
	}
	if err := value.Replicate(ctx, source, replica, rollsBack); err != nil || kept.source != source || kept.replica != replica {
		t.Errorf("the replica takes the tags of %v as %v: %v", kept.source, kept.replica, err)
	}
	if _, err := value.Save(ctx, source, []string{"go"}, rollsBack); err != nil || !kept.undone {
		t.Errorf("the save's rollback leaves the tags as they are: %v", err)
	}

	value = erased(labels{})
	if _, err := value.Import(ctx, "go"); value.Imports() || err == nil {
		t.Error("labels that no import reads import a cell")
	}
	if err := value.Replicate(ctx, source, replica, bind.RelatedSave{}); err != nil {
		t.Errorf("labels that stay the source's own replicate: %v", err)
	}

	(&form.Save{Created: true}).OnRollback(func(context.Context) { t.Error("a save outside a write rolls back") })
}

// scans keeps a clipping's scans, each named in the value by its upload's token.
type scans struct {
	labels
	names []string
}

func (s *scans) Save(ctx context.Context, _ *clipping, tokens []string, save *form.Save) (*form.Change, error) {
	for _, token := range tokens {
		scan, err := save.Upload(ctx, token)
		if err != nil {
			return nil, err
		}
		s.names = append(s.names, scan.Name())
	}

	return nil, nil
}

func TestARelatedFieldThatUploadsSendsItsRulesAndTakesTheFilesThatTheSaveFinds(t *testing.T) {
	kept := &scans{}
	probe, c := bind.NewProbe[clipping]()
	bound, err := form.New(
		form.NewRelatedCustomField[clipping](&c.Labels, "ScansInput", kept).
			Uploads(form.NewFileRules().Image().AcceptedFileTypes("png", "webp").MaxSize(10240)),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	upload := bound.Schema.Components[0].Props["upload"]
	if want := `{"acceptedFileTypes":["png","webp"],"image":true,"maxSize":10240}`; !equalJSON(t, upload, want) {
		t.Errorf("the field uploads with\n%s\nnot\n%s", upload, want)
	}
	if err := halogentest.Validate("schema.schema.json#/$defs/CustomField", got); err != nil {
		t.Error(err)
	}
	if rules, ok := bound.Inputs[0].UploadRules(); !ok || !rules.Image || rules.MaxSize != 10240 || bound.Inputs[0].Upload != nil {
		t.Errorf("the upload route checks the scans with %+v", rules)
	}

	ctx := context.Background()
	waiting := func(_ context.Context, token string) (files.Token, error) {
		if token != "mine" {
			var invalid validation.Errors
			invalid.Add("labels", "The selected labels is invalid.")
			return files.Token{}, &web.InputError{Fields: invalid}
		}
		return files.Token{Path: "halogen-tmp/31/scan.png", Name: "scan.png"}, nil
	}
	save := bind.RelatedSave{Field: "labels", Upload: waiting}
	if _, err := bound.Inputs[0].RelatedValue.Save(ctx, &clipping{ID: 1}, []string{"mine"}, save); err != nil || !slices.Equal(kept.names, []string{"scan.png"}) {
		t.Errorf("the save takes the scans %v: %v", kept.names, err)
	}
	_, err = bound.Inputs[0].RelatedValue.Save(ctx, &clipping{ID: 1}, []string{"another session's"}, save)
	if invalid, ok := errors.AsType[*web.InputError](err); !ok || len(invalid.Fields.Messages("labels")) == 0 {
		t.Errorf("a token that the save doesn't find saves with %v", err)
	}
	_, err = (&form.Save{Field: "labels"}).Upload(ctx, "mine")
	if invalid, ok := errors.AsType[*web.InputError](err); !ok || len(invalid.Fields.Messages("labels")) == 0 {
		t.Errorf("a save outside a write takes an upload, with %v", err)
	}

	probe, c = bind.NewProbe[clipping]()
	_, err = form.New(form.NewCustomField(&c.Title, "ScanInput").Uploads(form.NewFileRules())).BindForm(probe)
	if want := "the title field takes uploads, which only a related value keeps"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a column's custom field that uploads binds with %v", err)
	}
}
