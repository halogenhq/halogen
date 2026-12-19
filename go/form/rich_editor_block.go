package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// CustomBlock is a block that a rich editor inserts with a form, as
// Filament's custom blocks: a struct C whose values the content stores as
// the block's config, which the editor previews and a renderer renders
// through the block's own HTML. Declare it on an editor with
// RichEditor.CustomBlock and on a renderer with Renderer.CustomBlock:
//
//	var meetupCard = form.NewCustomBlock("meetup-card", "Meetup card", func(ctx context.Context, c *MeetupCard) ([]form.Component, error) {
//		upcoming, err := upcomingMeetups(ctx)
//		return []form.Component{form.NewSelect(&c.MeetupID).Options(upcoming...).Required()}, err
//	}).RenderFunc(renderMeetupCard)
//
// A config that doesn't decode into C is dropped from the content.
type CustomBlock[C any] struct {
	id      string
	label   i18n.Label
	icon    schema.Icon
	build   func(ctx context.Context, config *C) ([]Component, error)
	render  func(ctx context.Context, config *C) (string, error)
	preview func(ctx context.Context, config *C) (string, error)
}

// NewCustomBlock returns the block that the content stores as id, labelled
// label, words or a catalog's label, which reads in the request's locale, in
// the custom blocks tool and its modal, whose form build lays out over a
// probe of its config for each request, so its options can come from the
// database. The form takes a form's own fields, which neither upload files,
// choose a model's records, follow other fields nor have a policy.
func NewCustomBlock[C any, L i18n.Words](id string, label L, build func(ctx context.Context, config *C) ([]Component, error)) *CustomBlock[C] {
	return &CustomBlock[C]{id: id, label: i18n.LabelOf(label), build: build}
}

// Icon shows icon beside the block's label in the custom blocks tool.
func (b *CustomBlock[C]) Icon(icon schema.Icon) *CustomBlock[C] {
	b.icon = icon

	return b
}

// RenderFunc renders the block's HTML with render, which the application
// trusts: escape what the config holds, as a view does.
func (b *CustomBlock[C]) RenderFunc(render func(ctx context.Context, config *C) (string, error)) *CustomBlock[C] {
	b.render = render

	return b
}

// PreviewFunc renders what the editor shows of the block with preview, in
// place of its RenderFunc.
func (b *CustomBlock[C]) PreviewFunc(preview func(ctx context.Context, config *C) (string, error)) *CustomBlock[C] {
	b.preview = preview

	return b
}

// BlockID returns what the content stores as the block's type.
func (b *CustomBlock[C]) BlockID() string {
	return b.id
}

// BlockLabel returns what the custom blocks tool and the block's modal call
// it.
func (b *CustomBlock[C]) BlockLabel() i18n.Label {
	return b.label
}

// BlockIcon returns the icon beside its label in the custom blocks tool.
func (b *CustomBlock[C]) BlockIcon() schema.Icon {
	return b.icon
}

// Config returns config as the block writes it, or false when it doesn't
// decode into C.
func (b *CustomBlock[C]) Config(config jsontext.Value) (jsontext.Value, bool) {
	decoded, ok := b.decode(config)
	if !ok {
		return nil, false
	}
	written, err := json.Marshal(decoded)

	return written, err == nil
}

// Render returns the HTML of the block whose config is config.
func (b *CustomBlock[C]) Render(ctx context.Context, config jsontext.Value) (string, error) {
	return b.run(ctx, b.render, config)
}

// Preview returns what the editor shows of the block whose config is
// config: its PreviewFunc's HTML, or else its RenderFunc's.
func (b *CustomBlock[C]) Preview(ctx context.Context, config jsontext.Value) (string, error) {
	if b.preview != nil {
		return b.run(ctx, b.preview, config)
	}

	return b.Render(ctx, config)
}

// BlockForm returns the block's form as its modal shows it to the request
// on ctx.
func (b *CustomBlock[C]) BlockForm(ctx context.Context) (schema.Form, error) {
	form, _, err := b.bindForm(ctx)

	return form, err
}

// BlockConfig validates values, the block's form by field, with the form's
// rules, and returns the config that they make: the framework's 422 when they
// fail.
func (b *CustomBlock[C]) BlockConfig(ctx context.Context, values map[string]jsontext.Value) (jsontext.Value, error) {
	_, inputs, err := b.bindForm(ctx)
	if err != nil {
		return nil, err
	}
	var config C
	checked, err := validate.Check(ctx, validate.Form{Inputs: inputs, Operation: schema.OperationCreate, Values: values})
	if err == nil {
		err = checked.Into(&config)
	}
	if err != nil {
		return nil, err
	}

	return json.Marshal(config)
}

func (b *CustomBlock[C]) bindForm(ctx context.Context) (schema.Form, []bind.Input, error) {
	var built error
	items := newItemForm(func(config *C) []Component {
		components, err := b.build(ctx, config)
		built = err
		return components
	})
	what := "the " + b.id + " block's form"
	form, err := items.bind(what)
	if built != nil {
		return schema.Form{}, nil, built
	}
	problems := []error{err}
	for _, input := range form.inputs {
		if input.Upload != nil || input.Related != nil || input.Link != nil || len(input.Parents) > 0 || input.VisibleFor != nil || input.EditableFor != nil {
			problems = append(problems, fmt.Errorf("the %s field of %s can't upload files, choose a model's records, follow other fields or have a policy: a block's form takes a form's own fields", input.Field.Column, what))
		}
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Form{}, nil, err
	}

	components, err := form.shown(ctx)
	if err != nil {
		return schema.Form{}, nil, err
	}

	return schema.Form{Columns: items.columns, Components: components}, form.inputs, nil
}

func (b *CustomBlock[C]) decode(config jsontext.Value) (*C, bool) {
	decoded := new(C)
	if json.Unmarshal(config, decoded) != nil {
		return nil, false
	}

	return decoded, true
}

func (b *CustomBlock[C]) run(ctx context.Context, render func(ctx context.Context, config *C) (string, error), config jsontext.Value) (string, error) {
	if render == nil {
		return "", fmt.Errorf("the %s block has no RenderFunc", b.id)
	}
	decoded, ok := b.decode(config)
	if !ok {
		return "", fmt.Errorf("the %s block's config %s doesn't decode into its type, %T", b.id, config, *new(C))
	}

	return render(ctx, decoded)
}
