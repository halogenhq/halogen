package action

import (
	"fmt"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// ClientAction is a form action that the browser runs alone, on the form's
// state: one that sets a field from another's value, or copies a field's
// value. Its ID comes from its label by the naming rule.
type ClientAction struct {
	formActionBinding
	trigger[*ClientAction]

	labelText string
	labelKey  *i18n.Label
	transform schema.FormTransformType
	field     any
	from      any
	using     schema.DeriveTransform
}

// NewSetClientAction returns an action labelled label, words or a catalog's
// label, which reads in the request's locale, that sets field from from's
// value as using turns it, as if the user had typed it:
//
//	action.NewSetClientAction("Generate from title", &p.Slug, &p.Title, schema.DeriveTransformSlug)
func NewSetClientAction[L i18n.Words, V, F any](label L, field *V, from *F, using schema.DeriveTransform) *ClientAction {
	a := &ClientAction{transform: schema.FormTransformTypeSet, field: field, from: from, using: using}
	a.labelText, a.labelKey = messages.WordsOf(label)
	a.self, a.formActionBinding = a, a.bindFormAction

	return a
}

// NewCopyClientAction returns an action labelled label, words or a catalog's
// label, which reads in the request's locale, that copies field's value to
// the clipboard.
func NewCopyClientAction[L i18n.Words, V any](label L, field *V) *ClientAction {
	a := &ClientAction{transform: schema.FormTransformTypeCopy, field: field}
	a.labelText, a.labelKey = messages.WordsOf(label)
	a.self, a.formActionBinding = a, a.bindFormAction

	return a
}

func (a *ClientAction) bindFormAction(probe *bind.Probe, _ bind.StateRun[*form.State]) (bind.FormAction, error) {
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
	var texts bind.Action
	if a.labelKey != nil {
		texts.LabelFunc = a.labelKey.Message
	}
	a.bindLabel(&texts)

	return bind.FormAction{Schema: schema.FormAction{Action: action, Transform: transform}, Words: texts.Wording()}, nil
}

// SaveSectionAction is the action of a form section's footer that saves the
// section's fields alone, on the edit page, through the page's own save, and
// stays there. The other fields' changes stay in the form, unsaved.
type SaveSectionAction struct{ formActionBinding }

// NewSaveSectionAction returns the action that saves a section alone:
//
//	form.NewSection("Search").FooterActions(action.NewSaveSectionAction())
func NewSaveSectionAction() *SaveSectionAction {
	a := &SaveSectionAction{}
	a.formActionBinding = a.bindFormAction

	return a
}

func (*SaveSectionAction) bindFormAction(*bind.Probe, bind.StateRun[*form.State]) (bind.FormAction, error) {
	return bind.FormAction{Section: schema.SectionActionSaveSection}, nil
}
