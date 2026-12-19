package form

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"slices"
	"strconv"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Callout is a notice among a form's components, such as a warning about
// what saving does, which writes nothing. Its status gives it a color and an
// icon, which Color and Icon replace.
type Callout struct {
	placed[*Callout]

	heading        string
	description    string
	headingKey     *i18n.Label
	descriptionKey *i18n.Label
	status         schema.Status
	icon           schema.Icon
	color          schema.Color
	controlActions []Action
	footerActions  []Action
}

// NewCallout returns a notice headed by heading, words or a catalog's
// label, which reads in the request's locale:
//
//	form.NewCallout("Saving publishes the post").Status(schema.StatusWarning).VisibleWhen(form.Field(&p.Published).IsTrue())
func NewCallout[T i18n.Words](heading T) *Callout {
	c := &Callout{}
	c.heading, c.headingKey = messages.WordsOf(heading)
	c.self = c

	return c
}

// Description sets the text below the heading: words, or a catalog's label.
func (c *Callout) Description[T i18n.Words](description T) *Callout {
	c.description, c.descriptionKey = messages.WordsOf(description)

	return c
}

// Status says what kind of notice it is, which gives it its color and icon,
// and which screen readers announce before the heading.
func (c *Callout) Status(status schema.Status) *Callout {
	c.status = status

	return c
}

// Icon sets the icon beside the text, rather than the status's.
func (c *Callout) Icon(icon schema.Icon) *Callout {
	c.icon = icon

	return c
}

// Color colors the notice, rather than in its status's color, or gray
// without one.
func (c *Callout) Color(color schema.Color) *Callout {
	c.color = color

	return c
}

// ControlActions adds actions at the end of the callout's heading's row.
func (c *Callout) ControlActions(actions ...Action) *Callout {
	c.controlActions = append(c.controlActions, actions...)

	return c
}

// FooterActions adds actions under the callout's description.
func (c *Callout) FooterActions(actions ...Action) *Callout {
	c.footerActions = append(c.footerActions, actions...)

	return c
}

func (c *Callout) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q callout", c.heading)
	shown, err := c.visibility(probe, outer, what)
	controlActions, controlWords, controlErr := bindActions(probe, "", c.controlActions)
	if controlErr != nil {
		controlErr = fmt.Errorf("%s's control actions: %w", what, controlErr)
	}
	footerActions, footerWords, footerErr := bindActions(probe, "", c.footerActions)
	if footerErr != nil {
		footerErr = fmt.Errorf("%s's footer actions: %w", what, footerErr)
	}

	component, inputs, err := builtin(schema.BuiltinComponent{Callout: &schema.Callout{
		Visibility:     shown.schema(),
		Color:          c.color,
		ColumnOrder:    c.columnOrder,
		ColumnSpan:     c.columnSpan,
		ColumnStart:    c.columnStart,
		Description:    optional.Of(c.description),
		Heading:        c.heading,
		Icon:           c.icon,
		Status:         c.status,
		ControlActions: controlActions,
		FooterActions:  footerActions,
	}}, nil, err, controlErr, footerErr)
	if c.headingKey != nil || c.descriptionKey != nil {
		heading, description := c.headingKey, c.descriptionKey
		outer.adjusting.mark(&component, bind.Adjustment{Props: func(ctx context.Context) (map[string]any, error) {
			props := map[string]any{}
			if heading != nil {
				props["heading"] = heading.Message(ctx)
			}
			if description != nil {
				props["description"] = description.Message(ctx)
			}
			return props, nil
		}})
	}
	words := actionWords{}
	maps.Copy(words, controlWords)
	maps.Copy(words, footerWords)
	words.mark(&component, outer, map[string]func(ctx context.Context) any{
		"controlActions": func(ctx context.Context) any { return words.in(ctx, controlActions) },
		"footerActions":  func(ctx context.Context) any { return words.in(ctx, footerActions) },
	})

	return component, inputs, err
}

// EmptyState is a placeholder among a form's components for something that
// has nothing to show yet, with an icon, a heading and a description. It
// writes nothing.
type EmptyState struct {
	placed[*EmptyState]

	heading     string
	description string
	texts       textKeys
	icon        schema.Icon
}

// NewEmptyState returns a placeholder headed by heading, which says what has
// nothing to show: words, or a catalog's label, which reads in the request's
// locale.
func NewEmptyState[T i18n.Words](heading T) *EmptyState {
	words, key := messages.WordsOf(heading)
	e := &EmptyState{heading: words}
	e.self = e
	e.texts.set("heading", key)

	return e
}

// Description sets the text under the heading, such as what to do next:
// words, or a catalog's label.
func (e *EmptyState) Description[T i18n.Words](description T) *EmptyState {
	var key *i18n.Label
	e.description, key = messages.WordsOf(description)
	e.texts.set("description", key)

	return e
}

// Icon sets the icon above the heading.
func (e *EmptyState) Icon(icon schema.Icon) *EmptyState {
	e.icon = icon

	return e
}

func (e *EmptyState) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := e.visibility(probe, outer, fmt.Sprintf("the %q empty state", e.heading))
	component, inputs, err := builtin(schema.BuiltinComponent{EmptyState: &schema.EmptyState{
		Visibility:  shown.schema(),
		ColumnOrder: e.columnOrder,
		ColumnSpan:  e.columnSpan,
		ColumnStart: e.columnStart,
		Description: optional.Of(e.description),
		Heading:     e.heading,
		Icon:        e.icon,
	}}, nil, err)
	markTexts(&component, outer, e.texts)

	return component, inputs, err
}

// Text is a line of text among a form's components, in the muted text's
// color unless Color sets one.
type Text struct {
	placed[*Text]

	content string
	texts   textKeys
	color   schema.Color
}

// NewText returns a line of content, words or a catalog's label, which reads
// in the request's locale.
func NewText[T i18n.Words](content T) *Text {
	words, key := messages.WordsOf(content)
	t := &Text{content: words}
	t.texts.set("content", key)
	t.self = t

	return t
}

// Color sets the text's color.
func (t *Text) Color(color schema.Color) *Text {
	t.color = color

	return t
}

func (t *Text) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := t.visibility(probe, outer, "a text")
	component, inputs, err := builtin(schema.BuiltinComponent{Text: &schema.TextPrime{
		Visibility:  shown.schema(),
		Color:       t.color,
		ColumnOrder: t.columnOrder,
		ColumnSpan:  t.columnSpan,
		ColumnStart: t.columnStart,
		Content:     t.content,
	}}, nil, err)
	markTexts(&component, outer, t.texts)

	return component, inputs, err
}

// Icon is an icon among a form's components, in the muted text's color unless
// Color sets one. It is decorative unless Label says what it means.
type Icon struct {
	placed[*Icon]

	icon  schema.Icon
	color schema.Color
	label string
	texts textKeys
}

// NewIcon returns the icon icon.
func NewIcon(icon schema.Icon) *Icon {
	i := &Icon{icon: icon}
	i.self = i

	return i
}

// Color sets the icon's color.
func (i *Icon) Color(color schema.Color) *Icon {
	i.color = color

	return i
}

// Label says what the icon means, for assistive technology and in a
// tooltip: words, or a catalog's label.
func (i *Icon) Label[T i18n.Words](label T) *Icon {
	var key *i18n.Label
	i.label, key = messages.WordsOf(label)
	i.texts.set("label", key)

	return i
}

func (i *Icon) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := i.visibility(probe, outer, fmt.Sprintf("the %q icon", i.icon))
	component, inputs, err := builtin(schema.BuiltinComponent{Icon: &schema.IconPrime{
		Visibility:  shown.schema(),
		Color:       i.color,
		ColumnOrder: i.columnOrder,
		ColumnSpan:  i.columnSpan,
		ColumnStart: i.columnStart,
		Icon:        i.icon,
		Label:       optional.Of(i.label),
	}}, nil, err)
	markTexts(&component, outer, i.texts)

	return component, inputs, err
}

// Image is an image among a form's components, which fills its column unless
// Width or Height sets its size.
type Image struct {
	placed[*Image]

	url    string
	alt    string
	texts  textKeys
	width  int
	height int
}

// NewImage returns the image at url, which alt describes for those who can't
// see it: words, or a catalog's label, which reads in the request's locale.
func NewImage[T i18n.Words](url string, alt T) *Image {
	words, key := messages.WordsOf(alt)
	i := &Image{url: url, alt: words}
	i.texts.set("alt", key)
	i.self = i

	return i
}

// NewDecorativeImage returns the image at url, which only decorates, so that
// assistive technology passes over it.
func NewDecorativeImage(url string) *Image {
	return NewImage(url, "")
}

// Width sets the image's width in CSS pixels.
func (i *Image) Width(width int) *Image {
	i.width = width

	return i
}

// Height sets the image's height in CSS pixels. Without it, the image keeps
// its proportions.
func (i *Image) Height(height int) *Image {
	i.height = height

	return i
}

func (i *Image) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the image at %s", i.url)
	shown, err := i.visibility(probe, outer, what)
	problems := []error{err}
	image := &schema.ImagePrime{
		Visibility:  shown.schema(),
		Alt:         optional.Of(i.alt),
		ColumnOrder: i.columnOrder,
		ColumnSpan:  i.columnSpan,
		ColumnStart: i.columnStart,
		URL:         i.url,
	}
	for _, size := range []struct {
		name  string
		value int
		into  **int
	}{{"width", i.width, &image.ImageWidth}, {"height", i.height, &image.ImageHeight}} {
		switch {
		case size.value < 0:
			problems = append(problems, fmt.Errorf("%s has a negative %s, %d", what, size.name, size.value))
		case size.value > 0:
			*size.into = new(size.value)
		}
	}

	component, inputs, err := builtin(schema.BuiltinComponent{Image: image}, nil, errors.Join(problems...))
	markTexts(&component, outer, i.texts)

	return component, inputs, err
}

// UnorderedList is a bulleted list of lines among a form's components.
type UnorderedList struct {
	placed[*UnorderedList]

	items []string
	// The catalog's labels among the items, by their position.
	keys messages.Labels
}

// NewUnorderedList returns a list of items, in order, each words or a
// catalog's label, which reads in the request's locale:
//
//	form.NewUnorderedList("Pick the date", "Check the cover")
func NewUnorderedList[T i18n.Words](items ...T) *UnorderedList {
	l := &UnorderedList{items: make([]string, len(items))}
	for i, item := range items {
		l.items[i] = l.keys.Add(strconv.Itoa(i), i18n.LabelOf(item))
	}
	l.self = l

	return l
}

func (l *UnorderedList) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := l.visibility(probe, outer, "a list")
	items := l.items
	if items == nil {
		items = []string{}
	}

	component, inputs, err := builtin(schema.BuiltinComponent{UnorderedList: &schema.UnorderedList{
		Visibility:  shown.schema(),
		ColumnOrder: l.columnOrder,
		ColumnSpan:  l.columnSpan,
		ColumnStart: l.columnStart,
		Items:       items,
	}}, nil, err)
	if keys := l.keys; len(keys) > 0 && outer.adjusting != nil {
		outer.adjusting.mark(&component, bind.Adjustment{Props: func(ctx context.Context) (map[string]any, error) {
			worded := slices.Clone(items)
			for at, text := range keys.In(ctx) {
				if i, err := strconv.Atoi(at); err == nil {
					worded[i] = text
				}
			}
			return map[string]any{"items": worded}, nil
		}})
	}

	return component, inputs, err
}
