package action

import (
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

type trigger[Self any] struct {
	self         Self
	label        string
	labelKey     *i18n.Label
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

// Label sets the trigger's label in place of the one its name gives:
//
//	action.NewRecordAction(SubmitForReview{}).Label("Submit for review")
func (t *trigger[Self]) Label[L i18n.Words](label L) Self {
	t.label, t.labelKey = messages.WordsOf(label)

	return t.self
}

// Icon sets the trigger's icon.
func (t *trigger[Self]) Icon(icon schema.Icon) Self {
	t.icon = icon

	return t.self
}

// Color sets the trigger's color.
func (t *trigger[Self]) Color(color schema.Color) Self {
	t.color = color

	return t.self
}

// Button shows the trigger as a button.
func (t *trigger[Self]) Button() Self {
	t.view = schema.ActionViewButton

	return t.self
}

// Link shows the trigger as a link.
func (t *trigger[Self]) Link() Self {
	t.view = schema.ActionViewLink

	return t.self
}

// IconButton shows the trigger as its icon alone, with its label as the
// button's accessible name.
func (t *trigger[Self]) IconButton() Self {
	t.view = schema.ActionViewIconButton

	return t.self
}

// Badge shows the trigger as a badge.
func (t *trigger[Self]) Badge() Self {
	t.view = schema.ActionViewBadge

	return t.self
}

// Tooltip sets the text that shows as the pointer rests on the trigger.
func (t *trigger[Self]) Tooltip[L i18n.Words](tooltip L) Self {
	t.tooltip, t.tooltipKey = messages.WordsOf(tooltip)

	return t.self
}

// Outlined draws the trigger's button with an outline rather than a fill.
func (t *trigger[Self]) Outlined() Self {
	t.outlined = true

	return t.self
}

// Size sets the size of the trigger's button.
func (t *trigger[Self]) Size(size schema.ActionSize) Self {
	t.size = size

	return t.self
}

// IconPosition sets which side of the label the icon sits on.
func (t *trigger[Self]) IconPosition(position schema.IconPosition) Self {
	t.iconPosition = position

	return t.self
}

// LabeledFrom shows the label from the container size up, and the icon
// alone below it.
func (t *trigger[Self]) LabeledFrom(size schema.ContainerSize) Self {
	t.labeledFrom = size

	return t.self
}

// CountBadge shows badge on the trigger, such as a count of what it acts on.
func (t *trigger[Self]) CountBadge(badge schema.NavigationBadge) Self {
	t.badge = &badge

	return t.self
}

func (t *trigger[Self]) apply(action *schema.Action, label string) {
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

func (t *trigger[Self]) bindLabel(action *bind.Action) {
	if t.labelKey != nil {
		action.LabelKey, action.LabelFunc = "", t.labelKey.Message
	}
	if t.tooltip != "" {
		action.SetText("tooltip", bind.MessageOf(t.tooltipKey))
	}
}

func flag(field **bool, on bool) {
	if on {
		*field = new(true)
	}
}

func set[V comparable](field *V, value V) {
	var zero V
	if value != zero {
		*field = value
	}
}

type modal[Self any] struct {
	self                         Self
	heading                      string
	description                  string
	submitLabel                  string
	headingKey                   *i18n.Label
	descriptionKey               *i18n.Label
	submitLabelKey               *i18n.Label
	icon                         schema.Icon
	iconColor                    schema.Color
	width                        schema.Width
	withoutClosingByClickingAway bool
	slideOver                    bool
}

// ModalHeading sets the modal's heading in place of the action's label.
func (m *modal[Self]) ModalHeading[L i18n.Words](heading L) Self {
	m.heading, m.headingKey = messages.WordsOf(heading)

	return m.self
}

// ModalDescription sets the text under the modal's heading.
func (m *modal[Self]) ModalDescription[L i18n.Words](description L) Self {
	m.description, m.descriptionKey = messages.WordsOf(description)

	return m.self
}

// ModalSubmitActionLabel sets the label of the modal's button that runs the
// action.
func (m *modal[Self]) ModalSubmitActionLabel[L i18n.Words](label L) Self {
	m.submitLabel, m.submitLabelKey = messages.WordsOf(label)

	return m.self
}

// ModalIcon sets the icon above the modal's heading.
func (m *modal[Self]) ModalIcon(icon schema.Icon) Self {
	m.icon = icon

	return m.self
}

// ModalIconColor sets the color of the modal's icon.
func (m *modal[Self]) ModalIconColor(color schema.Color) Self {
	m.iconColor = color

	return m.self
}

// ModalWidth sets how wide the modal is at most.
func (m *modal[Self]) ModalWidth(width schema.Width) Self {
	m.width = width

	return m.self
}

// WithoutClosingByClickingAway keeps the modal open when the user clicks
// outside it.
func (m *modal[Self]) WithoutClosingByClickingAway() Self {
	m.withoutClosingByClickingAway = true

	return m.self
}

// SlideOver opens the modal as a panel that slides in from the page's side.
func (m *modal[Self]) SlideOver() Self {
	m.slideOver = true

	return m.self
}

// Medium for a slide-over or a confirmation without a form, and two extra large for a form, unless it sets a width.
func (m *modal[Self]) apply(bound *bind.Action) {
	for key, text := range map[string]struct {
		words string
		label *i18n.Label
	}{
		"modalHeading":           {m.heading, m.headingKey},
		"modalDescription":       {m.description, m.descriptionKey},
		"modalSubmitActionLabel": {m.submitLabel, m.submitLabelKey},
	} {
		if text.words != "" {
			bound.SetText(key, bind.MessageOf(text.label))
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
