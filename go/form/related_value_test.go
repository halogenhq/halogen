package form_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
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
