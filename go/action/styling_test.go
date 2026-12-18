package action

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type feature struct{ runs }

func (feature) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.
		LabelFunc(func(_ context.Context, c *comment) string {
			if c.Pinned {
				return "Unpin"
			}
			return "Pin"
		}).
		IconFunc(func(c *comment) schema.Icon { return map[bool]schema.Icon{true: "pin-off", false: "pin"}[c.Pinned] }).
		ColorFunc(func(c *comment) schema.Color { return map[bool]schema.Color{true: "gray", false: "warning"}[c.Pinned] }).
		BadgeFunc(func(_ context.Context, c *comment) *schema.NavigationBadge {
			if c.Status != "flagged" {
				return nil
			}
			return &schema.NavigationBadge{Label: "!"}
		}).
		AuthorizationNotification().
		AuthorizationMessage("Only the moderators pin comments.")
}

func (feature) Handle(context.Context, *comment, *editor, struct{}) (*Result, error) { return nil, nil }

type styledSelected struct{ runs }

func (styledSelected) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.LabelFunc(func(context.Context, *comment) string { return "Pin" }).
		SuccessNotificationTitle("Pinned.").
		FailureNotificationTitle("Some comments weren't pinned.")
}

func (styledSelected) Handle(context.Context, *comment, *editor, struct{}) error { return nil }

type titledSelected struct{ runs }

func (titledSelected) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.SuccessNotificationTitle("Pinned.").FailureNotificationTitle("Some comments weren't pinned.")
}

func (titledSelected) Handle(context.Context, *comment, *editor, struct{}) error { return nil }

type undoableQueued struct{ runs }

func (undoableQueued) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.Queued().Undoable()
}

func (undoableQueued) Handle(context.Context, *comment, *editor, struct{}) (*Result, error) {
	return nil, nil
}

type countedSelected struct{ runs }

func (countedSelected) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.CountBadgeFunc(func(context.Context, *editor) (*schema.NavigationBadge, error) { return nil, nil })
}

func (countedSelected) Handle(context.Context, *comment, *editor, struct{}) error { return nil }

type pending struct{}

func (pending) Definition(d *Definition[struct{}, struct{}]) *Definition[struct{}, struct{}] {
	return d.CountBadgeFunc(func(_ context.Context, user *editor) (*schema.NavigationBadge, error) {
		if !user.canEdit {
			return nil, nil
		}
		return &schema.NavigationBadge{Label: "3", Color: "warning"}, nil
	})
}

func (pending) Authorize(context.Context, *editor) error { return nil }

func (pending) Handle(context.Context, *editor, struct{}) (*Result, error) { return nil, nil }

type wronglyCounted struct{ pending }

func (wronglyCounted) Definition(d *Definition[struct{}, struct{}]) *Definition[struct{}, struct{}] {
	return d.CountBadgeFunc(func(context.Context, *comment) (*schema.NavigationBadge, error) { return nil, nil })
}

type styledPage struct{ pending }

func (styledPage) Definition(d *Definition[struct{}, struct{}]) *Definition[struct{}, struct{}] {
	return d.IconFunc(func(*struct{}) schema.Icon { return "bell" })
}

func TestARecordActionStylesItsTriggerOnEachRecord(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[comment]()}
	bound, err := NewRecordAction[comment, editor, struct{}](feature{}).BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	action := bound.Action
	if action.Style == nil || action.DeniedMessage != "Only the moderators pin comments." {
		t.Fatalf("the action binds no style or no fallback message: %+v", action)
	}
	pinned := action.Style(t.Context(), &comment{Pinned: true, Status: "flagged"})
	if *pinned.Label != "Unpin" || pinned.Icon != "pin-off" || pinned.Color != "gray" || pinned.Badge == nil || pinned.Badge.Label != "!" {
		t.Errorf("a pinned, flagged comment shows %+v", pinned)
	}
	unpinned := action.Style(t.Context(), &comment{})
	if *unpinned.Label != "Pin" || unpinned.Icon != "pin" || unpinned.Color != "warning" || unpinned.Badge != nil {
		t.Errorf("an unpinned comment shows %+v", unpinned)
	}
}

func TestAnActionOnNoRecordReadsItsBadgeForTheUser(t *testing.T) {
	bound, err := NewResourceAction[editor, struct{}](pending{}).BindAction(bind.ActionTarget{User: reflect.TypeFor[editor]()})
	if err != nil {
		t.Fatal(err)
	}
	if bound.Action.CountBadge == nil || bound.Action.Schema.CountBadge == nil || !*bound.Action.Schema.CountBadge {
		t.Fatalf("the action reads no badge, or doesn't say that it does: %+v", bound.Action.Schema)
	}
}

func TestABulkActionHeadsItsSummaryWithItsTitles(t *testing.T) {
	bound, err := NewBulkAction[comment, editor, struct{}](titledSelected{}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[comment]()})
	if err != nil {
		t.Fatal(err)
	}
	if bound.Action.SuccessTitle != "Pinned." || bound.Action.FailureTitle != "Some comments weren't pinned." {
		t.Errorf("the summary's titles are %q and %q", bound.Action.SuccessTitle, bound.Action.FailureTitle)
	}
}

type moderation string

const moderationConfirm moderation = "moderation.confirm"

type confirmed struct{ runs }

func (confirmed) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	label := i18n.NewCatalog("moderation", moderationConfirm).
		Messages("en", []byte(`{"moderation.confirm": "Hide the comment?"}`)).
		Messages("vi", []byte(`{"moderation.confirm": "Ẩn bình luận?"}`)).
		Label(moderationConfirm)
	return d.Tooltip(label).ModalHeading(label).ModalDescription("Readers stop seeing it.").ModalSubmitActionLabel(label)
}

func (confirmed) Handle(context.Context, *comment, *editor, struct{}) (*Result, error) {
	return nil, nil
}

func TestAnActionsWordsReadInTheRequestsLocale(t *testing.T) {
	bound, err := NewRecordAction[comment, editor, struct{}](confirmed{}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[comment]()})
	if err != nil {
		t.Fatal(err)
	}
	action := bound.Action
	if *action.Schema.ModalHeading != "Hide the comment?" || *action.Schema.ModalDescription != "Readers stop seeing it." {
		t.Errorf("the bound modal is %+v", action.Schema)
	}
	vi := i18n.WithLocale(t.Context(), "vi")
	for _, key := range []string{"tooltip", "modalHeading", "modalSubmitActionLabel"} {
		if got := action.Text(vi, key, ""); got != "Ẩn bình luận?" {
			t.Errorf("the %s reads %q in vi", key, got)
		}
	}
	if _, ok := action.Texts["modalDescription"]; ok {
		t.Error("words read as they are, in every locale")
	}
}

type decided struct{ runs }

func (decided) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	words := i18n.NewCatalog("decisions", "pin", "unpin", "pin_heading").
		Messages("en", []byte(`{"pin": "Pin", "unpin": "Unpin", "pin_heading": "Pin :status comment?"}`)).
		Messages("vi", []byte(`{"pin": "Ghim", "unpin": "Bỏ ghim", "pin_heading": "Ghim bình luận :status?"}`))
	return d.
		LabelFunc(func(_ context.Context, c *comment) i18n.Label {
			return words.Label(map[bool]string{true: "unpin", false: "pin"}[c.Pinned])
		}).
		ModalHeadingFunc(func(_ context.Context, c *comment) i18n.Label {
			return words.LabelWith("pin_heading", map[string]string{"status": c.Status})
		}).
		ModalDescriptionFunc(func(_ context.Context, c *comment) string { return c.Status })
}

func (decided) Handle(context.Context, *comment, *editor, struct{}) (*Result, error) {
	return nil, nil
}

func TestAnActionsWordsForEachRecordReadInTheRequestsLocale(t *testing.T) {
	bound, err := NewRecordAction[comment, editor, struct{}](decided{}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[comment]()})
	if err != nil {
		t.Fatal(err)
	}
	vi := i18n.WithLocale(t.Context(), "vi")
	if label := bound.Action.Style(vi, &comment{Pinned: true}).Label; *label != "Bỏ ghim" {
		t.Errorf("a pinned comment's trigger reads %q in vi", *label)
	}
	if label := bound.Action.Style(t.Context(), &comment{}).Label; *label != "Pin" {
		t.Errorf("a comment's trigger reads %q in en", *label)
	}
	modal, err := bound.Action.Modal(vi, &comment{Status: "flagged"})
	if err != nil {
		t.Fatal(err)
	}
	if *modal.Heading != "Ghim bình luận flagged?" || *modal.Description != "flagged" {
		t.Errorf("the modal reads %q, %q in vi", *modal.Heading, *modal.Description)
	}
}

func TestAQueuedActionOffersNoUndo(t *testing.T) {
	_, err := NewRecordAction[comment, editor, struct{}](undoableQueued{}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[comment]()})
	if err == nil || !strings.Contains(err.Error(), "runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo") {
		t.Errorf("an undoable queued action binds with %v", err)
	}
}

func TestEachKindOfActionTakesTheStylesThatItHasARecordFor(t *testing.T) {
	model := bind.ActionTarget{Model: reflect.TypeFor[comment]()}
	user := bind.ActionTarget{User: reflect.TypeFor[editor]()}
	bulk, err := NewBulkAction[comment, editor, struct{}](countedSelected{}).BindAction(model)
	if err == nil || !strings.Contains(err.Error(), "which only an action on no record does") {
		t.Errorf("a bulk action reads a badge for each request with %v, %+v", err, bulk)
	}
	for want, bind := range map[string]func() error{
		"runs on the selected records, so it has no one record for LabelFunc": func() error {
			_, err := NewBulkAction[comment, editor, struct{}](styledSelected{}).BindAction(model)
			return err
		},
		"runs on no record, so it has no one record for LabelFunc, IconFunc": func() error {
			_, err := NewResourceAction[editor, struct{}](styledPage{}).BindAction(user)
			return err
		},
		"CountBadgeFunc takes a action.comment, but its user is a action.editor": func() error {
			_, err := NewResourceAction[editor, struct{}](wronglyCounted{}).BindAction(user)
			return err
		},
	} {
		if err := bind(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the action binds with %v, not a problem that says %q", err, want)
		}
	}
}
