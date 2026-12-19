package form

import (
	"context"
	"errors"
	"slices"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// MarkdownText is Markdown that the panel renders to HTML and sanitizes,
// for a field's hint, helper text or text slot.
type MarkdownText struct {
	html string
	// The catalog's label of the source, which each request renders in its
	// locale.
	source *i18n.Label
}

// Markdown renders source, CommonMark with strikethrough, to HTML with no
// raw HTML and nothing unsafe, each link with rel="noopener noreferrer
// nofollow". A single paragraph reads as a line of text, without its <p>.
// source is words, or a catalog's label, whose message each request renders
// in its locale as safely:
//
//	form.Markdown(Text.Label(ShopTextImportedHint))
func Markdown[T i18n.Words](source T) MarkdownText {
	words, label := messages.WordsOf(source)

	return MarkdownText{html: markdown.HTML(words), source: label}
}

// TextOrMarkdown is what a field's hint, helper text or text slot shows:
// words, or form.Markdown.
type TextOrMarkdown interface {
	string | MarkdownText
}

// labelledTextOf returns text as it reads at boot, as words or as HTML, with
// the catalog's label that a request reads its words from, or renders its
// HTML from.
func labelledTextOf[T interface{ TextOrMarkdown | i18n.Label }](text T) (words, html string, label, markdownLabel *i18n.Label) {
	switch text := any(text).(type) {
	case MarkdownText:
		return "", text.html, nil, text.source
	case i18n.Label:
		return text.Message(context.Background()), "", &text, nil
	case string:
		return text, "", nil, nil
	}

	return "", "", nil, nil
}

// Slot is a short text or an icon beside a field's label or below its
// input, or the count of the characters that the field holds.
type Slot struct {
	slot schema.FieldSlot
	// The catalog's label of the text, which each request reads in its locale.
	textKey *i18n.Label
	// The catalog's label of the Markdown, which each request renders in its
	// locale.
	htmlKey *i18n.Label
}

// NewTextSlot returns a slot that shows text: words, a catalog's label, read
// in the request's locale, or form.Markdown.
func NewTextSlot[T interface{ TextOrMarkdown | i18n.Label }](text T) *Slot {
	slot := schema.FieldSlot{Type: schema.FieldSlotTypeText}
	words, html, label, markdownLabel := labelledTextOf(text)
	if html != "" {
		slot.HTML = new(html)
	} else {
		slot.Text = new(words)
	}

	return &Slot{slot: slot, textKey: label, htmlKey: markdownLabel}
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

type presentation struct {
	afterLabel     []Slot
	belowContent   []Slot
	liveValidation *bool
}

// AfterLabel adds a slot after the field's label, such as a short note of
// who sees the value. A character count goes below the input, with
// BelowContent.
func (f *field[F]) AfterLabel(slot *Slot) F {
	if slot.slot.Type == schema.FieldSlotTypeCharacterCount {
		f.problems = append(f.problems, errors.New("a character count goes below the input: add it with BelowContent"))
		return f.self
	}
	f.presentation.afterLabel = append(f.presentation.afterLabel, *slot)

	return f.self
}

// BelowContent adds a slot below the field's input, such as the count of its
// characters.
func (f *field[F]) BelowContent(slot *Slot) F {
	f.presentation.belowContent = append(f.presentation.belowContent, *slot)

	return f.self
}

// LiveValidation checks the field's value with the panel as the user leaves
// it, through a precognitive request, rather than when the form submits,
// whatever the panel's FormDefaults say.
func (f *field[F]) LiveValidation() F {
	f.presentation.liveValidation = new(true)

	return f.self
}

// WithoutLiveValidation checks the field's value when the form submits
// alone, which a panel whose FormDefaults have LiveValidation changes.
func (f *field[F]) WithoutLiveValidation() F {
	f.presentation.liveValidation = new(false)

	return f.self
}

func (p presentation) apply(base *schema.FieldBase) {
	base.AfterLabel = slotsOf(p.afterLabel)
	base.BelowContent = slotsOf(p.belowContent)
	if p.liveValidation != nil && *p.liveValidation {
		base.LiveValidation = new(true)
	}
}

func slotsOf(slots []Slot) []schema.FieldSlot {
	var shown []schema.FieldSlot
	for _, slot := range slots {
		shown = append(shown, slot.slot)
	}

	return shown
}

func (p presentation) requestSlots() func(ctx context.Context) map[string]any {
	translated := map[string][]Slot{}
	for prop, slots := range map[string][]Slot{"afterLabel": p.afterLabel, "belowContent": p.belowContent} {
		if slices.ContainsFunc(slots, func(slot Slot) bool { return slot.textKey != nil || slot.htmlKey != nil }) {
			translated[prop] = slots
		}
	}
	if len(translated) == 0 {
		return nil
	}

	return func(ctx context.Context) map[string]any {
		props := make(map[string]any, len(translated))
		for prop, slots := range translated {
			shown := slotsOf(slots)
			for i, slot := range slots {
				if slot.textKey != nil {
					shown[i].Text = new(slot.textKey.Message(ctx))
				}
				if slot.htmlKey != nil {
					shown[i].HTML = new(markdown.HTML(slot.htmlKey.Message(ctx)))
				}
			}
			props[prop] = shown
		}

		return props
	}
}

type textKeys map[string]*i18n.Label

func (t *textKeys) set(prop string, label *i18n.Label) {
	if *t == nil {
		*t = textKeys{}
	}
	(*t)[prop] = label
}

func (t textKeys) requestTexts() map[string]*i18n.Label {
	return t
}

func (t textKeys) props() func(ctx context.Context) (map[string]any, error) {
	labels := map[string]i18n.Label{}
	for prop, label := range t {
		if label != nil {
			labels[prop] = *label
		}
	}
	if len(labels) == 0 {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		props := make(map[string]any, len(labels))
		for prop, label := range labels {
			props[prop] = label.Message(ctx)
		}
		return props, nil
	}
}

func markTexts(component *schema.Component, outer visibility, texts textKeys) {
	if props := texts.props(); props != nil && outer.adjusting != nil {
		outer.adjusting.mark(component, bind.Adjustment{Props: props})
	}
}
