package form_test

import (
	"context"
	"encoding/json/jsontext"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type slot struct {
	Status string `json:"status"`
}

type slotBlock struct {
	Type string         `json:"type"`
	Data jsontext.Value `json:"data"`
}

type mailing struct {
	Status   string               `json:"status"`
	Channels db.JSON[[]string]    `json:"channels"`
	Slots    db.JSON[[]slot]      `json:"slots"`
	Sections db.JSON[[]slotBlock] `json:"sections"`
}

// The mailing holds an option that is disabled, or one that its field offers no more.
func TestAnEditKeepsTheChoiceThatItsRecordHolds(t *testing.T) {
	draft, sent, lost := form.Option("draft", "Draft"), form.Option("sent", "Sent"), form.Option("lost", "Lost")
	disabled := func(_ context.Context, value string) bool { return value == "sent" || value == "lost" }
	slots := func(status func(ptr *string) form.Component) func(m *mailing) form.Component {
		return func(m *mailing) form.Component {
			return form.NewRepeater(&m.Slots).Schema(func(s *slot) []form.Component { return []form.Component{status(&s.Status)} })
		}
	}
	disabling := func(ptr *string) form.Component {
		return form.NewSelect(ptr).Options(draft, sent, lost).DisabledOptions("sent", "lost")
	}
	for name, test := range map[string]struct {
		build                func(m *mailing) form.Component
		column               string
		held, kept, switched string
	}{
		"a select": {func(m *mailing) form.Component { return disabling(&m.Status) }, "status", `"sent"`, `"sent"`, `"lost"`},
		"a select for the user": {func(m *mailing) form.Component {
			return form.NewSelect(&m.Status).Options(draft, sent, lost).DisabledOptionsFunc(disabled)
		}, "status", `"sent"`, `"sent"`, `"lost"`},
		"a radio": {func(m *mailing) form.Component {
			return form.NewRadio(&m.Status).Options(draft, sent, lost).DisabledOptionsFunc(disabled)
		}, "status", `"sent"`, `"sent"`, `"lost"`},
		"toggle buttons": {func(m *mailing) form.Component {
			return form.NewToggleButtons(&m.Status).Options(draft, sent, lost).DisabledOptionsFunc(disabled)
		}, "status", `"sent"`, `"sent"`, `"lost"`},
		"an option that is gone": {func(m *mailing) form.Component {
			return form.NewRadio(&m.Status).Options(draft)
		}, "status", `"gone"`, `"gone"`, `"lost"`},
		"an icon that is gone": {func(m *mailing) form.Component {
			return form.NewIconPicker(&m.Status).Only(schema.IconMic)
		}, "status", `"newspaper"`, `"newspaper"`, `"coffee"`},
		"a checkbox list": {func(m *mailing) form.Component {
			return form.NewCheckboxList(&m.Channels).Options(draft, sent, lost).DisabledOptionsFunc(disabled)
		}, "channels", `["sent", "gone"]`, `["draft", "gone", "sent"]`, `["sent", "lost"]`},
		"a multiple select": {func(m *mailing) form.Component {
			return form.NewSelect(&m.Channels).Multiple().Options(draft, sent, lost).DisabledOptions("sent", "lost")
		}, "channels", `["sent", "gone"]`, `["draft", "gone", "sent"]`, `["sent", "lost"]`},
		"an item": {slots(disabling), "slots", `[{"status": "draft"}, {"status": "sent"}]`, `[{"status": "sent"}, {"status": "draft"}]`, `[{"status": "lost"}]`},
		"a block": {func(m *mailing) form.Component {
			return form.NewBuilder(&m.Sections).Block(form.NewBuilderBlock("slot", func(s *slot) []form.Component { return []form.Component{disabling(&s.Status)} }))
		}, "sections", `[{"type": "slot", "data": {"status": "sent"}}]`, `[{"type": "slot", "data": {"status": "draft"}}, {"type": "slot", "data": {"status": "sent"}}]`, `[{"type": "slot", "data": {"status": "lost"}}]`},
	} {
		t.Run(name, func(t *testing.T) {
			probe, m := bind.NewProbe[mailing]()
			bound, err := form.New(test.build(m)).BindForm(probe)
			if err != nil {
				t.Fatal(err)
			}
			save := func(operation schema.Operation, stored schema.ResourceRecord, value string) error {
				_, err := validate.Check(t.Context(), validate.Form{
					Inputs: bound.Inputs, Operation: operation, Stored: stored,
					Values: map[string]jsontext.Value{test.column: jsontext.Value(value)},
				})
				return err
			}
			record := schema.ResourceRecord{test.column: jsontext.Value(test.held)}

			if err := save(schema.OperationEdit, record, test.kept); err != nil {
				t.Errorf("an edit refuses what its record holds: %v", err)
			}
			if err := save(schema.OperationEdit, record, test.switched); web.StatusOf(err) != 422 {
				t.Errorf("an edit takes another disabled option: %v", err)
			}
			if err := save(schema.OperationCreate, nil, test.kept); web.StatusOf(err) != 422 {
				t.Errorf("a create takes what no record holds: %v", err)
			}
		})
	}
}
