package action

import (
	"context"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
)

type transcode struct{}

func (transcode) Definition(d *Definition[clip, struct{}]) *Definition[clip, struct{}] {
	return d.Label("Transcode").ModalDescription("The clip is offline meanwhile.").Queued().
		VisibleFunc(func(c *clip) bool { return c.ID == 1 })
}

func (transcode) Authorize(context.Context, *editor, *clip) error { return nil }

func (transcode) Handle(context.Context, *clip, *editor, struct{}) (*Result, error) { return nil, nil }

func TestAPlacesVisibleFuncHoldsInPlaceOfTheDefinitions(t *testing.T) {
	shows := func(action *RecordAction[clip, editor, struct{}], id int64) bool {
		t.Helper()
		item, err := action.BindAction(bind.ActionTarget{Model: reflect.TypeFor[clip](), User: reflect.TypeFor[editor]()})
		if err != nil {
			t.Fatal(err)
		}

		return item.Action.Visible(t.Context(), &clip{ID: id})
	}
	placed := func() *RecordAction[clip, editor, struct{}] {
		return NewRecordAction(transcode{}).VisibleFunc(func(c *clip) bool { return c.ID == 2 })
	}

	if !shows(NewRecordAction(transcode{}), 1) || shows(NewRecordAction(transcode{}), 2) {
		t.Error("the definition's VisibleFunc doesn't hold")
	}
	if shows(placed(), 1) || !shows(placed(), 2) {
		t.Error("the place's VisibleFunc doesn't hold")
	}
}

func TestARecordActionTellsHowItShowsInTheRequestsLocale(t *testing.T) {
	words := langtest.Words{"Transcode": "Chuyển mã"}
	shown, err := NewRecordAction(transcode{}).Schema(words.In(t, "vi"))
	if err != nil {
		t.Fatal(err)
	}
	if shown.Name != "transcode" || shown.Label != "Chuyển mã" || shown.Queued == nil || !*shown.Queued {
		t.Errorf("the action shows as %+v", shown)
	}
	if shown.ModalDescription == nil || *shown.ModalDescription != "The clip is offline meanwhile." {
		t.Errorf("the action's confirmation says %v", shown.ModalDescription)
	}
}
