package entries

import (
	"errors"
	"reflect"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

// headerAction is a record action that an infolist's section shows in its
// header: the resource's action of type named, or a URL action of its own.
type headerAction struct {
	named reflect.Type
	url   interface {
		BindAction(target bind.ActionTarget) (bind.ActionItem, error)
	}
}

// HeaderAction shows the resource's record action A, one of its
// RecordActions or ViewHeaderActions, in the header of an infolist's
// section, as the record that the View page shows offers it to the user.
// The panel fails to boot when the resource offers no A:
//
//	form.NewSection("Publishing").HeaderActions(entries.HeaderAction[Feature]())
func HeaderAction[A any]() form.RecordHeaderAction {
	return &headerAction{named: action.TypeOf(new(A))}
}

// HeaderURLAction shows action in the header of an infolist's section, on
// the records that give it a URL that it may open.
func HeaderURLAction[M any](action *action.URLAction[M]) form.RecordHeaderAction {
	return &headerAction{url: action}
}

// BindFormAction refuses the action in a form, whose section runs its
// header's actions on the form's state.
func (h *headerAction) BindFormAction(*bind.Probe) (bind.FormAction, error) {
	return bind.FormAction{}, errors.New("a record action shows only in an infolist's section header")
}

// BindHeaderAction binds the action over probe's model.
func (h *headerAction) BindHeaderAction(probe *bind.Probe) (bind.HeaderAction, error) {
	if h.url == nil {
		return bind.HeaderAction{Named: h.named}, nil
	}
	item, err := h.url.BindAction(bind.ActionTarget{Probe: probe, Model: probe.Type()})
	if err != nil {
		return bind.HeaderAction{}, err
	}

	return bind.HeaderAction{URL: item.Action}, nil
}
