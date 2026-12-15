package action

import (
	"context"
	"strings"
	"unicode"
	"unicode/utf8"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// trigger is how an action's button, link or menu item shows. A builder
// embeds it over itself, T, which each setter returns.
type trigger[T any] struct {
	self         T
	label        string
	catalogLabel *i18n.Label
	icon         schema.Icon
	color        schema.Color
	view         schema.ActionView
	tooltip      string
	tooltipKey   *i18n.Label
	outlined     bool
	size         schema.ActionSize
	iconPosition schema.IconPosition
	labeledFrom  schema.ContainerSize
	badge        *schema.NavigationBadge
}

// Label sets the trigger's label in place of the one its name gives: words,
// or a catalog's label, which reads in the request's locale:
//
//	action.NewRecordAction(SubmitForReview{}).Label(portal.Label(PortalSubmitForReview))
func (t *trigger[T]) Label[L i18n.Words](label L) T {
	t.label, t.catalogLabel = wordsOf(label)

	return t.self
}

// wordsOf returns words as they read at boot, a catalog's label's message
// in en, with the label that a request reads in its locale.
func wordsOf[L i18n.Words](words L) (string, *i18n.Label) {
	if label, ok := any(words).(i18n.Label); ok {
		return label.Message(context.Background()), &label
	}

	return any(words).(string), nil
}

// messageOf returns the function that reads label in a request's locale, or
// nil for words, the same in every locale.
func messageOf(label *i18n.Label) func(ctx context.Context) string {
	if label == nil {
		return nil
	}

	return label.Message
}

// Icon sets the trigger's icon.
func (t *trigger[T]) Icon(icon schema.Icon) T {
	t.icon = icon

	return t.self
}

// Color sets the trigger's color.
func (t *trigger[T]) Color(color schema.Color) T {
	t.color = color

	return t.self
}

// Button shows the trigger as a button.
func (t *trigger[T]) Button() T {
	t.view = schema.ActionViewButton

	return t.self
}

// Link shows the trigger as a link.
func (t *trigger[T]) Link() T {
	t.view = schema.ActionViewLink

	return t.self
}

// IconButton shows the trigger as its icon alone, with its label as the
// button's accessible name.
func (t *trigger[T]) IconButton() T {
	t.view = schema.ActionViewIconButton

	return t.self
}

// Badge shows the trigger as a badge.
func (t *trigger[T]) Badge() T {
	t.view = schema.ActionViewBadge

	return t.self
}

// Tooltip sets the text that shows as the pointer rests on the trigger:
// words, or a catalog's label, which reads in the request's locale.
func (t *trigger[T]) Tooltip[L i18n.Words](tooltip L) T {
	t.tooltip, t.tooltipKey = wordsOf(tooltip)

	return t.self
}

// Outlined draws the trigger's button with an outline rather than a fill.
func (t *trigger[T]) Outlined() T {
	t.outlined = true

	return t.self
}

// Size sets the size of the trigger's button.
func (t *trigger[T]) Size(size schema.ActionSize) T {
	t.size = size

	return t.self
}

// IconPosition sets which side of the label the icon sits on.
func (t *trigger[T]) IconPosition(position schema.IconPosition) T {
	t.iconPosition = position

	return t.self
}

// LabeledFrom shows the label from the container size up, and the icon
// alone below it.
func (t *trigger[T]) LabeledFrom(size schema.ContainerSize) T {
	t.labeledFrom = size

	return t.self
}

// CountBadge shows badge on the trigger, such as a count of what it acts on.
func (t *trigger[T]) CountBadge(badge schema.NavigationBadge) T {
	t.badge = &badge

	return t.self
}

// apply sets on action what the trigger sets, and its label, label unless
// the trigger sets one.
func (t *trigger[T]) apply(action *schema.Action, label string) {
	if label != "" {
		action.Label = label
	}
	if t.label != "" {
		action.Label = t.label
	}
	set(&action.Icon, t.icon)
	set(&action.Color, t.color)
	set(&action.View, t.view)
	set(&action.Size, t.size)
	set(&action.IconPosition, t.iconPosition)
	set(&action.LabeledFrom, t.labeledFrom)
	if t.tooltip != "" {
		action.Tooltip = &t.tooltip
	}
	flag(&action.Outlined, t.outlined)
	if t.badge != nil {
		action.Badge = t.badge
	}
}

// bindLabel gives action the catalog's label and tooltip that the trigger
// sets, which a page reads in its request's locale.
func (t *trigger[T]) bindLabel(action *bind.Action) {
	if t.catalogLabel != nil {
		action.LabelKey, action.LabelFunc = "", t.catalogLabel.Message
	}
	if t.tooltip != "" {
		action.SetText("tooltip", messageOf(t.tooltipKey))
	}
}

// flag turns *field on when on, and leaves it as it is otherwise.
func flag(field **bool, on bool) {
	if on {
		*field = new(true)
	}
}

// set sets *field to value, unless value is its type's zero.
func set[V comparable](field *V, value V) {
	var zero V
	if value != zero {
		*field = value
	}
}

// modal is what an action's modal shows. A builder embeds it over itself, T,
// which each setter returns.
type modal[T any] struct {
	self                         T
	heading                      string
	description                  string
	submitLabel                  string
	headingKey                   *i18n.Label
	descriptionKey               *i18n.Label
	submitLabelKey               *i18n.Label
	icon                         schema.Icon
	iconColor                    schema.Color
	width                        schema.Width
	alignment                    schema.Alignment
	stickyHeader                 bool
	stickyFooter                 bool
	withoutClosingByClickingAway bool
	slideOver                    bool
	slideOverPosition            schema.SlideOverPosition
}

// ModalHeading sets the modal's heading in place of the action's label:
// words, or a catalog's label, which reads in the request's locale.
func (m *modal[T]) ModalHeading[L i18n.Words](heading L) T {
	m.heading, m.headingKey = wordsOf(heading)

	return m.self
}

// ModalDescription sets the text under the modal's heading: words, or a
// catalog's label.
func (m *modal[T]) ModalDescription[L i18n.Words](description L) T {
	m.description, m.descriptionKey = wordsOf(description)

	return m.self
}

// ModalSubmitActionLabel sets the label of the modal's button that runs the
// action: words, or a catalog's label.
func (m *modal[T]) ModalSubmitActionLabel[L i18n.Words](label L) T {
	m.submitLabel, m.submitLabelKey = wordsOf(label)

	return m.self
}

// ModalIcon sets the icon above the modal's heading.
func (m *modal[T]) ModalIcon(icon schema.Icon) T {
	m.icon = icon

	return m.self
}

// ModalIconColor sets the color of the modal's icon.
func (m *modal[T]) ModalIconColor(color schema.Color) T {
	m.iconColor = color

	return m.self
}

// ModalWidth sets how wide the modal is at most.
func (m *modal[T]) ModalWidth(width schema.Width) T {
	m.width = width

	return m.self
}

// ModalAlignment aligns the modal's heading, description and buttons.
func (m *modal[T]) ModalAlignment(alignment schema.Alignment) T {
	m.alignment = alignment

	return m.self
}

// StickyModalHeader keeps the modal's header in view as its content scrolls.
func (m *modal[T]) StickyModalHeader() T {
	m.stickyHeader = true

	return m.self
}

// StickyModalFooter keeps the modal's footer in view as its content scrolls.
func (m *modal[T]) StickyModalFooter() T {
	m.stickyFooter = true

	return m.self
}

// WithoutClosingByClickingAway keeps the modal open when the user clicks
// outside it.
func (m *modal[T]) WithoutClosingByClickingAway() T {
	m.withoutClosingByClickingAway = true

	return m.self
}

// SlideOver opens the modal as a panel that slides in from the page's side.
func (m *modal[T]) SlideOver() T {
	m.slideOver = true

	return m.self
}

// SlideOverPosition sets the side of the page that the slide-over enters
// from.
func (m *modal[T]) SlideOverPosition(position schema.SlideOverPosition) T {
	m.slideOverPosition = position

	return m.self
}

// apply sets the modal on bound, with the words that a catalog gives, which
// a page reads in its request's locale, then its width by Halogen's default
// when it sets none: medium for a slide-over or a confirmation without a
// form, and two extra large for a form.
func (m *modal[T]) apply(bound *bind.Action) {
	for key, text := range map[string]struct {
		words string
		label *i18n.Label
	}{
		"modalHeading":           {m.heading, m.headingKey},
		"modalDescription":       {m.description, m.descriptionKey},
		"modalSubmitActionLabel": {m.submitLabel, m.submitLabelKey},
	} {
		if text.words != "" {
			bound.SetText(key, messageOf(text.label))
		}
	}
	action := &bound.Schema
	if m.heading != "" {
		action.ModalHeading = &m.heading
	}
	if m.description != "" {
		action.ModalDescription = &m.description
	}
	if m.submitLabel != "" {
		action.ModalSubmitActionLabel = &m.submitLabel
	}
	set(&action.ModalIcon, m.icon)
	set(&action.ModalIconColor, m.iconColor)
	set(&action.ModalWidth, m.width)
	set(&action.ModalAlignment, m.alignment)
	set(&action.SlideOverPosition, m.slideOverPosition)
	flag(&action.StickyModalHeader, m.stickyHeader)
	flag(&action.StickyModalFooter, m.stickyFooter)
	flag(&action.WithoutClosingByClickingAway, m.withoutClosingByClickingAway)
	flag(&action.SlideOver, m.slideOver)
	if action.ModalWidth != "" {
		return
	}
	hasForm := len(action.Schema) > 0 || action.ModalContent != nil || len(action.ExtraFooterActions) > 0
	switch {
	case action.SlideOver != nil || action.RequiresConfirmation && !hasForm:
		action.ModalWidth = schema.WidthMD
	case hasForm:
		action.ModalWidth = schema.Width2XL
	}
}

// defaultLabel returns the label that an action's name gives: its words,
// the first with a capital, "publish-selected" "Publish selected".
func defaultLabel(name string) string {
	words := strings.ReplaceAll(name, "-", " ")
	first, size := utf8.DecodeRuneInString(words)
	if first == utf8.RuneError {
		return words
	}

	return string(unicode.ToUpper(first)) + words[size:]
}

func textOrNil(text string) *string {
	if text == "" {
		return nil
	}

	return &text
}

func flagOn(on bool) *bool {
	if !on {
		return nil
	}

	return &on
}
