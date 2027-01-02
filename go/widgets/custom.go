package widgets

import (
	"context"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/signature"
)

// CustomData is the data of a widget that a component of the host's asset
// module draws: a type whose Component method names the component, as the
// asset module registers it, whatever the value. The component receives
// the data as it encodes to JSON, typed by its <name>.schema.json. A type
// with a WhenVisible() bool method that reports true loads its data once
// the widget scrolls into view.
type CustomData interface {
	Component() string
}

// Custom is the content of a widget that a component of the host's asset
// module draws, with data D:
//
//	func (NextMeetup) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Custom[NextMeetupData], error) {
//		return widgets.NewCustom(NextMeetupData{Title: "Go meetup"}), nil
//	}
type Custom[D CustomData] struct {
	value D
}

// NewCustom returns the content that gives the component data.
func NewCustom[D CustomData](data D) *Custom[D] {
	return &Custom[D]{value: data}
}

func (*Custom[D]) component() string {
	var data D

	return data.Component()
}

func (*Custom[D]) whenVisible() bool {
	var data D
	if visible, ok := any(data).(lazy); ok {
		return visible.WhenVisible()
	}

	return false
}

type lazy interface{ WhenVisible() bool }

func (*Custom[D]) mismatch() string {
	var data D

	return signature.Mismatch[lazy](data, "WhenVisible() bool")
}

func (*Custom[D]) model() reflect.Type { return nil }

func (c *Custom[D]) data(context.Context, bind.WidgetRun) (any, error) {
	return c.value, nil
}
