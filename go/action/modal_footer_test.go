package action

import (
	"context"
	"encoding/json/jsontext"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

// archive is a record action of notes whose modal asks for a reason, and
// snooze is its footer action, which starts from that reason.

type archiveInput struct {
	Reason string `json:"reason"`
}

type archive struct{}

func (archive) Definition(d *Definition[note, archiveInput]) *Definition[note, archiveInput] {
	return d.Schema(func(in *archiveInput) []form.Component { return []form.Component{form.NewTextInput(&in.Reason)} })
}

func (archive) Authorize(context.Context, *editor, *note) error { return nil }

func (archive) Handle(context.Context, *note, *editor, archiveInput) (*Result, error) {
	return None(), nil
}

type snoozeInput struct {
	Note string `json:"note"`
}

type snooze struct{}

func (snooze) Definition(d *Definition[note, snoozeInput]) *Definition[note, snoozeInput] {
	return d.Label("Snooze instead").Schema(func(in *snoozeInput) []form.Component { return []form.Component{form.NewTextInput(&in.Note)} })
}

func (snooze) Authorize(context.Context, *editor, *note) error { return nil }

func (snooze) Handle(context.Context, *note, *editor, snoozeInput) (*Result, error) {
	return None(), nil
}

func (snooze) Fill(record *note, _ *editor, parent archiveInput) snoozeInput {
	return snoozeInput{Note: parent.Reason + " on " + record.Body}
}

func TestAFooterActionShowsInItsParentsModalAndStartsFromItsInput(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[note](), User: reflect.TypeFor[editor]()}
	item, err := NewRecordAction(archive{}).ExtraFooterAction(snooze{}).BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	parent := item.Action
	if len(parent.Footers) != 1 || parent.Footers[0].Parent != parent || parent.Schema.RecordModal == nil || !*parent.Schema.RecordModal {
		t.Fatalf("the parent binds %+v", parent)
	}
	footers := parent.Schema.ExtraFooterActions
	if len(footers) != 1 || footers[0].Name != "snooze" || footers[0].Label != "Snooze instead" || footers[0].RecordModal == nil {
		t.Errorf("the parent's modal offers %+v", footers)
	}
	ctx := auth.WithUser(context.Background(), &editor{})
	modal, err := parent.Footers[0].FooterModal(ctx, &note{Body: "the draft"}, archiveInput{Reason: "stale"})
	if err != nil {
		t.Fatal(err)
	}
	if string(modal.Fill["note"]) != string(jsontext.Value(`"stale on the draft"`)) {
		t.Errorf("the footer's modal starts from %s", modal.Fill)
	}
}

func TestAModalOffersEachFooterActionOnce(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[note](), User: reflect.TypeFor[editor]()}
	_, err := NewRecordAction(archive{}).ExtraFooterAction(snooze{}).ExtraFooterAction(snooze{}).BindAction(target)
	if err == nil || !strings.HasSuffix(err.Error(), "the archive action offers the footer action snooze twice: add it once") {
		t.Errorf("the error is %v", err)
	}
}

type guest struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

type inviteInput struct {
	Guests db.JSON[[]guest] `json:"guests"`
}

type invite struct{}

func (invite) Definition(d *Definition[note, inviteInput]) *Definition[note, inviteInput] {
	edits := func() auth.Ability[editor] {
		return func(_ context.Context, user *editor) error { return auth.Allow(user.canEdit) }
	}

	return d.Schema(func(in *inviteInput) []form.Component {
		return []form.Component{form.NewRepeater(&in.Guests).Schema(func(g *guest) []form.Component {
			return []form.Component{form.NewTextInput(&g.Name), form.NewTextInput(&g.Email).VisibleFor(edits)}
		})}
	}).FillFunc(func(_ context.Context, record *note) (inviteInput, error) {
		return inviteInput{db.JSON[[]guest]{V: []guest{{record.Body, "ann@forge.test"}}}}, nil
	})
}

func (invite) Authorize(context.Context, *editor, *note) error { return nil }

func (invite) Handle(context.Context, *note, *editor, inviteInput) (*Result, error) {
	return None(), nil
}

func TestAModalStartsWithoutWhatItsItemsHideFromTheUser(t *testing.T) {
	item, err := NewRecordAction(invite{}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[note](), User: reflect.TypeFor[editor]()})
	if err != nil {
		t.Fatal(err)
	}
	for canEdit, want := range map[bool]string{false: `[{"name":"Ann"}]`, true: `[{"name":"Ann","email":"ann@forge.test"}]`} {
		modal, err := item.Action.Modal(auth.WithUser(context.Background(), &editor{canEdit: canEdit}), &note{Body: "Ann"})
		if err != nil {
			t.Fatal(err)
		}
		if got := string(modal.Fill["guests"]); got != want {
			t.Errorf("for a user who edits (%v), the guests start as %s, not %s", canEdit, got, want)
		}
	}
}
