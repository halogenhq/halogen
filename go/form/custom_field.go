package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// CustomField is a field that a component of the host's asset module draws,
// registered under its component's name, with the host's own props, which
// the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. The component writes the column's
// value as it encodes to JSON, which the column's type reads back.
type CustomField struct {
	field[*CustomField]

	component       string
	hostProps       any
	hostPropsFunc   func(ctx context.Context) (any, error)
	related         bind.RelatedValue
	search          RelatedSearcher
	relatedProblems func() []string
	uploads         *FileRules
}

// FileRules are the checks of each file that a field takes through the
// panel's upload route, which the route validates the file with and the
// save checks again, as a [FileUpload]'s setters of the same names set them.
// [CustomField.Uploads] takes them:
//
//	form.NewFileRules().Image().MaxSize(10240)
type FileRules struct {
	rules files.Rules
}

// NewFileRules returns rules that take any file, which the setters narrow.
func NewFileRules() *FileRules {
	return &FileRules{}
}

// Image takes only images, as the image rule checks them by their content.
func (r *FileRules) Image() *FileRules {
	r.rules.Image = true

	return r
}

// AcceptedFileTypes takes only files of these types: MIME types such as
// application/pdf or image/*, or extensions such as pdf, which the mimes
// rule checks by the file's content.
func (r *FileRules) AcceptedFileTypes(types ...string) *FileRules {
	r.rules.AcceptedFileTypes = types

	return r
}

// MinSize takes files of at least kilobytes kilobytes of 1,024 bytes.
func (r *FileRules) MinSize(kilobytes int64) *FileRules {
	r.rules.MinSize = kilobytes

	return r
}

// MaxSize takes files of at most kilobytes kilobytes of 1,024 bytes. An
// upload request also stays under the application's request limit.
func (r *FileRules) MaxSize(kilobytes int64) *FileRules {
	r.rules.MaxSize = kilobytes

	return r
}

// NewCustomField returns a field of the column of field, a pointer to a
// field of the probe, that the component registered as component draws:
//
//	form.NewCustomField(&p.Location, "MapPicker").Props(MapPickerProps{Zoom: 12})
func NewCustomField[V any](field *V, component string) *CustomField {
	c := &CustomField{component: component}
	c.field = newField(c, field)

	return c
}

// Props sets the host's own props, which the component receives as they
// encode to JSON, each time the panel builds a request's schema: an
// i18n.Label in them encodes as its message in the request's locale, with
// its :name placeholders for the component to fill.
func (c *CustomField) Props(props any) *CustomField {
	c.hostProps = props

	return c
}

// PropsFunc gives the component the props that props returns for each
// request, in place of those of Props, such as what the user may do in it.
// It runs on the server with the context of whoever opens the form, which
// auth.User reads the user from:
//
//	form.NewCustomField(&v.Location, "MapPicker").
//		PropsFunc(func(ctx context.Context) (any, error) {
//			return MapPickerProps{Zoom: 13, Movable: auth.User[models.User](ctx).IsEditor()}, nil
//		})
//
// The browser receives them, so check again what the user may do where the
// server does it.
func (c *CustomField) PropsFunc(props func(ctx context.Context) (any, error)) *CustomField {
	c.hostPropsFunc = props

	return c
}

func (c *CustomField) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	if c.hostPropsFunc != nil {
		return hostProps(func(ctx context.Context) (jsontext.Value, error) {
			props, err := c.hostPropsFunc(ctx)
			if err != nil {
				return nil, err
			}
			return messages.PropsIn(ctx, props)
		})
	}
	_, props, err := messages.Props(c.hostProps)
	if err != nil {
		return nil
	}

	return hostProps(props)
}

// hostProps returns the props that a custom component takes for a request,
// its own as props encodes them, or nil for none.
func hostProps(props func(ctx context.Context) (jsontext.Value, error)) func(ctx context.Context) (map[string]any, error) {
	if props == nil {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		encoded, err := props(ctx)
		if err != nil {
			return nil, err
		}
		return map[string]any{"props": encoded}, nil
	}
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (c *CustomField) Default(value any) *CustomField {
	c.setDefault(value)

	return c
}

// Uploads lets the field upload files through the panel's upload route,
// each checked by rules, such as form.NewFileRules().Image().MaxSize(10240).
// The component gets an upload that sends a file and answers its token,
// which the value holds in the file's place, and the field's [RelatedValue]
// takes the file with [Save.Upload] as the record saves. Only a field of
// [NewRelatedCustomField] takes files: the form fails to bind any other.
func (c *CustomField) Uploads(rules *FileRules) *CustomField {
	c.uploads = rules

	return c
}

func (c *CustomField) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	resolved, err := c.resolve(probe)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if c.relatedProblems != nil {
		for _, problem := range c.relatedProblems() {
			problems = append(problems, fmt.Errorf("the %s field: %s", resolved.field.Column, problem))
		}
	}
	if c.uploads != nil && c.related == nil {
		problems = append(problems, fmt.Errorf("the %s field takes uploads, which only a related value keeps, as the column would hold their tokens: declare it with form.NewRelatedCustomField", resolved.field.Column))
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	encodedProps, _, err := messages.Props(c.hostProps)
	if err != nil {
		return schema.Component{}, nil, fmt.Errorf("the %s field's props: %w", resolved.field.Column, err)
	}
	input := resolved.input
	input.RelatedValue = c.related
	if c.search != nil {
		input.Options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			return c.search.Search(ctx, query.Search)
		}
		input.OptionLabels = func(ctx context.Context, _ rows.Rows, values []string) ([]schema.SelectOption, error) {
			return c.search.Labels(ctx, values)
		}
	}
	if wire, dehydrate := unwrapped(resolved.field.Type); wire != nil {
		input.Wire, input.Dehydrate = wire, dehydrate
	}
	var upload *schema.CustomFieldUpload
	if c.uploads != nil {
		rules := c.uploads.rules
		input.RelatedUploads = &rules
		upload = &schema.CustomFieldUpload{AcceptedFileTypes: rules.AcceptedFileTypes, MaxSize: positive(rules.MaxSize), MinSize: positive(rules.MinSize)}
		setFlags(map[**bool]bool{&upload.Image: rules.Image})
	}
	var component schema.Component
	encoded, err := json.Marshal(schema.CustomField{FieldBase: resolved.base, Component: c.component, Custom: "field", Props: encodedProps, Upload: upload})
	if err == nil {
		err = json.Unmarshal(encoded, &component)
	}

	return component, []bind.Input{input}, err
}
