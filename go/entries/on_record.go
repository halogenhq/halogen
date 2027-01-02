package entries

import (
	"context"
	"reflect"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// onRecord is what an entry's functions give a record in place of the entry's
// own props.
type onRecord struct {
	color   func(record any) schema.Color
	icon    func(record any) schema.Icon
	tooltip func(ctx context.Context, record any) string
	// The model that each setter's function takes, by the setter.
	models map[string]reflect.Type
}

func (o *onRecord) over(model reflect.Type, setter string) {
	if o.models == nil {
		o.models = map[string]reflect.Type{}
	}
	o.models[setter] = model
}

func (o *onRecord) colored[M any](color func(record *M) schema.Color) {
	o.over(reflect.TypeFor[M](), "ColorFunc")
	o.color = func(record any) schema.Color { return color(rows.As[M](record)) }
}

func (o *onRecord) iconed[M any](icon func(record *M) schema.Icon) {
	o.over(reflect.TypeFor[M](), "IconFunc")
	o.icon = func(record any) schema.Icon { return icon(rows.As[M](record)) }
}

func (o onRecord) state(ctx context.Context, record any) schema.EntryState {
	var state schema.EntryState
	if o.color != nil {
		state.Color = o.color(record)
	}
	if o.icon != nil {
		state.Icon = o.icon(record)
	}
	if o.tooltip != nil {
		state.Tooltip = o.tooltip(ctx, record)
	}

	return state
}
