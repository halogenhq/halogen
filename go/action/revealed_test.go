package action

import (
	"bytes"
	"fmt"
	"log/slog"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

func TestALogOfRevealedValuesHasNoneOfThem(t *testing.T) {
	revealed := NewRevealedValues("API key rotated").Value("API key", "key_live_1")
	var logged bytes.Buffer
	slog.New(slog.NewJSONHandler(&logged, nil)).Info("rotated", "revealed", revealed, "result", Reveal(revealed))
	fmt.Fprintf(&logged, "%v %+v %#v %s", revealed, Reveal(revealed), revealed, revealed)
	if strings.Contains(logged.String(), "key_live_1") {
		t.Errorf("the log holds a revealed value: %s", logged.String())
	}
}

func TestARevealKeepsItsValuesInOrder(t *testing.T) {
	bound := Reveal(NewRevealedValues("Webhook added").Description("Your server needs both").
		Value("URL", "https://example.com/hooks/1").Value("Signing secret", "whsec_1")).bound(t.Context())
	if bound.Notification != nil || bound.Revealed == nil || bound.Revealed.Title != "Webhook added" || bound.Revealed.Description != "Your server needs both" {
		t.Fatalf("the result is %+v", bound)
	}
	var values []string
	for _, value := range bound.Revealed.Values {
		values = append(values, value.Label.Message(t.Context())+"="+value.Value)
	}
	if want := []string{"URL=https://example.com/hooks/1", "Signing secret=whsec_1"}; !reflect.DeepEqual(values, want) {
		t.Errorf("it reveals %v", values)
	}
}

func TestAnActionThatNoPageAnswersRevealsNothing(t *testing.T) {
	type definition = Definition[note, struct{}]
	for name, more := range map[string]func(d *definition) *definition{
		"queued":    (*definition).Queued,
		"downloads": (*definition).Downloads,
	} {
		_, err := more(newDefinition[note, struct{}]().Reveals()).bind("rotate-key")
		if err == nil || !strings.Contains(err.Error(), "the rotate-key action Reveals values, which only the page that ran it shows") {
			t.Errorf("one that is %s binds with %v", name, err)
		}
	}
	probe, _ := bind.NewProbe[note]()
	revealing := clean{func(d *definition) *definition { return d.Reveals() }}
	if _, err := NewFormAction(revealing).BindFormAction(probe, nil); err == nil || !strings.Contains(err.Error(), "reveals no value") {
		t.Errorf("a form action binds with %v", err)
	}
	target := bind.ActionTarget{Model: reflect.TypeFor[note](), User: reflect.TypeFor[editor]()}
	if _, err := NewBulkAction(rotation{}).BindAction(target); err == nil || !strings.Contains(err.Error(), "so it reveals no value: place it with NewBulkCollectionAction") {
		t.Errorf("a bulk action binds with %v", err)
	}
	if item, err := NewBulkCollectionAction(rotations{}).BindAction(target); err != nil || !item.Action.Reveals {
		t.Errorf("a collection's action binds with %v", err)
	}
}

type rotation struct{ statement }

func (rotation) Definition(d *Definition[note, struct{}]) *Definition[note, struct{}] {
	return d.Reveals()
}

type rotations struct{ statements }

func (rotations) Definition(d *Definition[note, struct{}]) *Definition[note, struct{}] {
	return d.Reveals()
}
