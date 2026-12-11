package form

import (
	"errors"

	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/schema"
)

// MarkdownText is Markdown that the panel rendered to HTML and sanitized,
// for a field's hint, helper text or text slot.
type MarkdownText struct {
	html string
}

// Markdown renders source, CommonMark with strikethrough, to HTML with no
// raw HTML and nothing unsafe, each link with rel="noopener noreferrer
// nofollow". A single paragraph reads as a line of text, without its <p>.
func Markdown(source string) MarkdownText {
	return MarkdownText{html: markdown.HTML(source)}
}

// TextOrMarkdown is what a field's hint, helper text or text slot shows:
// words, or form.Markdown.
type TextOrMarkdown interface {
	string | MarkdownText
}

// textOf returns text as words or as HTML, the other one empty.
func textOf[T TextOrMarkdown](text T) (words, html string) {
	switch text := any(text).(type) {
	case MarkdownText:
		return "", text.html
	case string:
		return text, ""
	}

	return "", ""
}

// Slot is a short text or an icon beside a field's label or below its
// input, or the count of the characters that the field holds.
type Slot struct {
	slot schema.FieldSlot
}

// NewTextSlot returns a slot that shows text, as words or as form.Markdown.
func NewTextSlot[T TextOrMarkdown](text T) *Slot {
	slot := schema.FieldSlot{Type: schema.FieldSlotTypeText}
	words, html := textOf(text)
	if html != "" {
		slot.HTML = new(html)
	} else {
		slot.Text = new(words)
	}

	return &Slot{slot: slot}
}

// NewIconSlot returns a slot that shows icon alone.
func NewIconSlot(icon schema.Icon) *Slot {
	return &Slot{slot: schema.FieldSlot{Type: schema.FieldSlotTypeText, Icon: icon}}
}

// NewCharacterCountSlot returns a slot that counts the characters of the
// field's value as the user types, out of its MaxLength when it has one.
func NewCharacterCountSlot() *Slot {
	return &Slot{slot: schema.FieldSlot{Type: schema.FieldSlotTypeCharacterCount}}
}

// PrefixIcon sets the icon before a text slot's text.
func (s *Slot) PrefixIcon(icon schema.Icon) *Slot {
	if s.slot.Type == schema.FieldSlotTypeText {
		s.slot.Icon = icon
	}

	return s
}

// Color sets the color of a text slot's text and icon.
func (s *Slot) Color(color schema.Color) *Slot {
	if s.slot.Type == schema.FieldSlotTypeText {
		s.slot.Color = color
	}

	return s
}

// presentation is what a field shows around its input beside its label,
// hint and helper text.
type presentation struct {
	afterLabel     []schema.FieldSlot
	belowContent   []schema.FieldSlot
	liveValidation bool
}

// AfterLabel adds a slot after the field's label, such as a short note of
// who sees the value. A character count goes below the input, with
// BelowContent.
func (f *field[F]) AfterLabel(slot *Slot) F {
	if slot.slot.Type == schema.FieldSlotTypeCharacterCount {
		f.problems = append(f.problems, errors.New("a character count goes below the input: add it with BelowContent"))
		return f.self
	}
	f.presentation.afterLabel = append(f.presentation.afterLabel, slot.slot)

	return f.self
}

// BelowContent adds a slot below the field's input, such as the count of its
// characters.
func (f *field[F]) BelowContent(slot *Slot) F {
	f.presentation.belowContent = append(f.presentation.belowContent, slot.slot)

	return f.self
}

// LiveValidation checks the field's value with the panel as the user leaves
// it, through a precognitive request, rather than when the form submits.
func (f *field[F]) LiveValidation() F {
	f.presentation.liveValidation = true

	return f.self
}

// apply writes the presentation into the field's base schema.
func (p presentation) apply(base *schema.FieldBase) {
	base.AfterLabel = p.afterLabel
	base.BelowContent = p.belowContent
	if p.liveValidation {
		base.LiveValidation = new(true)
	}
}
