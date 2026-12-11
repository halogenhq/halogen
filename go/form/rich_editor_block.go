package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CustomBlock is a block that a rich editor inserts with a form, as
// Filament's custom blocks: a struct C whose values the content stores as
// the block's config, which the editor previews and a renderer renders
// through the block's own HTML. Declare it on an editor with
// RichEditor.CustomBlock and on a renderer with Renderer.CustomBlock:
//
//	var meetupCard = form.NewCustomBlock("meetup-card", "Meetup card", func(c *MeetupCard) []form.Component {
//		return []form.Component{form.NewSelect(&c.MeetupID).OptionsFunc(upcoming).Required()}
//	}).RenderFunc(renderMeetupCard)
//
// A config that doesn't decode into C is dropped from the content.
type CustomBlock[C any] struct {
	id      string
	label   string
	icon    schema.Icon
	items   itemForm
	render  func(ctx context.Context, config *C) (string, error)
	preview func(ctx context.Context, config *C) (string, error)
}

// NewCustomBlock returns the block that the content stores as id, labelled
// label in the custom blocks tool and its modal, whose form build lays out
// over a probe of its config.
func NewCustomBlock[C any](id, label string, build func(config *C) []Component) *CustomBlock[C] {
	return &CustomBlock[C]{id: id, label: label, items: newItemForm(build)}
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
func (b *CustomBlock[C]) BlockLabel() string {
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

// BindBlockForm binds the block's form, which its modal shows, and returns
// its schema and the inputs of its fields, which validate the values that
// the modal sends.
func (b *CustomBlock[C]) BindBlockForm() (schema.Form, []bind.Input, error) {
	components, inputs, err := b.items.bind("the " + b.id + " block's form")

	return schema.Form{Columns: b.items.columns, Components: components}, inputs, err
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
		return "", fmt.Errorf("the %s block's config %s doesn't decode into a %T", b.id, config, *new(C))
	}

	return render(ctx, decoded)
}
