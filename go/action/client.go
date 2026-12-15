package action

import (
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// ClientAction is a form action that the browser runs alone, on the form's
// state: one that sets a field from another's value, or copies a field's
// value. Its ID comes from its label by the naming rule.
type ClientAction struct {
	trigger[*ClientAction]

	labelText string
	transform schema.FormTransformType
	field     any
	from      any
	using     schema.DeriveTransform
}

// NewSetClientAction returns an action labelled label that sets field from
// from's value as using turns it, as if the user had typed it:
//
//	action.NewSetClientAction("Generate from title", &p.Slug, &p.Title, schema.DeriveTransformSlug)
func NewSetClientAction[V, F any](label string, field *V, from *F, using schema.DeriveTransform) *ClientAction {
	a := &ClientAction{labelText: label, transform: schema.FormTransformTypeSet, field: field, from: from, using: using}
	a.self = a

	return a
}

// NewCopyClientAction returns an action labelled label that copies field's
// value to the clipboard.
func NewCopyClientAction[V any](label string, field *V) *ClientAction {
	a := &ClientAction{labelText: label, transform: schema.FormTransformTypeCopy, field: field}
	a.self = a

	return a
}

// BindFormAction binds the action over the form's model.
func (a *ClientAction) BindFormAction(probe *bind.Probe) (bind.FormAction, error) {
	name := names.Kebab(a.labelText)
	field, err := probe.Resolve(a.field)
	if err != nil {
		return bind.FormAction{}, fmt.Errorf("the %s action's field: %w", name, err)
	}
	transform := &schema.FormTransform{Type: a.transform, Field: field.Column}
	if a.from != nil {
		from, err := probe.Resolve(a.from)
		if err != nil {
			return bind.FormAction{}, fmt.Errorf("the %s action's source field: %w", name, err)
		}
		transform.From = &from.Column
		transform.Using = &schema.Derive{Transform: a.using}
	}
	action := schema.Action{Name: name}
	a.apply(&action, a.labelText)

	return bind.FormAction{Schema: schema.FormAction{Action: action, Transform: transform}}, nil
}

// SaveSectionAction is the action of a form section's footer that saves the
// section's fields alone, on the edit page, through the page's own save, and
// stays there. The other fields' changes stay in the form, unsaved.
type SaveSectionAction struct{}

// NewSaveSectionAction returns the action that saves a section alone:
//
//	form.NewSection("Search").FooterActions(action.NewSaveSectionAction())
func NewSaveSectionAction() *SaveSectionAction {
	return &SaveSectionAction{}
}

// BindFormAction binds the action, which needs nothing of the form.
func (*SaveSectionAction) BindFormAction(*bind.Probe) (bind.FormAction, error) {
	return bind.FormAction{Section: schema.SectionActionSaveSection}, nil
}
