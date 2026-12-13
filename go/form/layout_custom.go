package form

import (
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CustomLayout is a layout that a component of the host's asset module
// draws around the components it holds, each of which the panel renders in
// a slot that the component places, such as a card with a stamp in its
// corner, registered under its component's name, with the host's own props,
// which the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. Its fields are the form's own, and
// it shows and hides as a [Group] does, in a form and in an infolist.
type CustomLayout struct {
	layout[*CustomLayout]

	component  string
	hostProps  any
	components []Component
}

// NewCustomLayout returns a layout that the component registered as
// component draws around components:
//
//	form.NewCustomLayout("Postcard", form.NewTextInput(&m.Title)).Props(PostcardProps{Stamp: "Hà Nội"})
func NewCustomLayout(component string, components ...Component) *CustomLayout {
	l := &CustomLayout{component: component, components: components}
	l.self = l

	return l
}

// Props sets the host's own props, which the component receives as they
// encode to JSON.
func (l *CustomLayout) Props(props any) *CustomLayout {
	l.hostProps = props

	return l
}

func (l *CustomLayout) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := l.visibility(probe, outer, "a custom layout")
	children, inputs, childErr := bindChildren(probe, shown, "a custom layout", l.components)
	props := l.hostProps
	if props == nil {
		props = map[string]any{}
	}
	encodedProps, propsErr := json.Marshal(props)
	if propsErr != nil {
		propsErr = fmt.Errorf("the %s layout's props: %w", l.component, propsErr)
	}
	var component schema.Component
	encoded, encodeErr := json.Marshal(schema.CustomLayout{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: l.columnOrder,
		ColumnSpan:  l.columnSpan,
		ColumnStart: l.columnStart,
		Component:   l.component,
		Custom:      "layout",
		Props:       encodedProps,
	})
	if encodeErr == nil {
		encodeErr = json.Unmarshal(encoded, &component)
	}

	return component, inputs, errors.Join(err, childErr, propsErr, encodeErr)
}
