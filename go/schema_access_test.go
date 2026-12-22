package halogen_test

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func firstStaffer() auth.Ability[staffer] {
	return func(_ context.Context, s *staffer) error { return auth.Allow(s.ID == 1) }
}

type annotation struct {
	Note   string `json:"note"`
	Source string `json:"source"`
}

type annotate struct{}

func (annotate) Definition(d *action.Definition[clipping, annotation]) *action.Definition[clipping, annotation] {
	return d.
		Schema(func(in *annotation) []form.Component {
			return []form.Component{form.NewTextInput(&in.Note).VisibleFor(firstStaffer), form.NewTextInput(&in.Source).EditableFor(firstStaffer)}
		}).
		Content(func(c *clipping) *infolist.Infolist {
			return infolist.New(infolist.NewTextEntry(&c.Name), infolist.NewTextEntry(&c.Note).VisibleFor(firstStaffer))
		})
}

func (annotate) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (annotate) Handle(context.Context, *clipping, *staffer, annotation) (*action.Result, error) {
	return nil, nil
}

func TestAListSendsEachUserOnlyTheEntriesAndFieldsThatTheyMaySee(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	clippings := clippingResource(store).WithoutCreatePage().WithoutEditPage().
		Table(func(c *clipping) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				Expand(infolist.New(infolist.NewTextEntry(&c.Name), infolist.NewTextEntry(&c.Note).VisibleFor(firstStaffer)))
		}).
		Infolist(func(c *clipping) *infolist.Infolist {
			return infolist.New(infolist.NewTextEntry(&c.Name), form.NewSection("Notes").Schema(infolist.NewTextEntry(&c.Note).VisibleFor(firstStaffer)))
		}).
		RecordActions(action.NewRecordAction(annotate{}))
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippings)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	for _, tc := range []struct {
		staffer                             int64
		infolist, expansion, modal, content []string
		readOnly                            bool
	}{
		{staffer: 1, infolist: []string{"name", "Section"}, expansion: []string{"name", "note"}, modal: []string{"note", "source"}, content: []string{"name", "note"}},
		{staffer: 2, infolist: []string{"name"}, expansion: []string{"name"}, modal: []string{"source"}, content: []string{"name"}, readOnly: true},
	} {
		resource := client.ActingAs(&staffer{ID: tc.staffer}).Get("/admin/clippings").AssertOK().Prop[schema.Resource]("resource")
		if md := resource.Form.Columns.At[schema.ContainerSizeMD]; md != 2 {
			t.Errorf("a resource without a form lays its form out in %d columns from md, not 2", md)
		}
		annotating := resource.Table.RecordActions[0].Action
		for part, got := range map[string][]schema.Component{
			"infolist":  resource.Infolist.Components,
			"expansion": resource.Table.Expansion.Components,
			"modal":     annotating.Schema,
			"content":   annotating.ModalContent.Components,
		} {
			want := map[string][]string{"infolist": tc.infolist, "expansion": tc.expansion, "modal": tc.modal, "content": tc.content}[part]
			if names := componentNames(got); !reflect.DeepEqual(names, want) {
				t.Errorf("staffer %d's %s holds %v, not %v", tc.staffer, part, names, want)
			}
		}
		source := annotating.Schema[len(annotating.Schema)-1]
		if readOnly := string(source.Props["readOnly"]) == "true"; readOnly != tc.readOnly {
			t.Errorf("staffer %d's source field is read-only: %v", tc.staffer, readOnly)
		}
	}
}

func componentNames(components []schema.Component) []string {
	names := make([]string, 0, len(components))
	for _, component := range components {
		var name string
		if json.Unmarshal(component.Props["name"], &name) != nil {
			name = component.Component
		}
		names = append(names, name)
	}

	return names
}
