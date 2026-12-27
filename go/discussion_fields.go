package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

// shownColumn is a field or an entry that shows a column of the record itself.
type shownColumn struct {
	label    string
	labelKey *i18n.Label
	hiddenOn []schema.Operation
	// Whether a rule keeps it from some readers, or on some records.
	isConditional  bool
	isHTML, isText bool
	isTranslatable bool
	// A form.Hidden, which labels its column and shows nothing.
	isHidden bool
}

func (r *resource) columnsOfForm(column string) []shownColumn {
	var shown []shownColumn
	for _, input := range r.resolved.inputs {
		if input.Field.Column != column || input.Field.Extra {
			continue
		}
		isList := input.Items != nil || input.Children != nil || input.JoinRows != nil
		isRelated := input.Related != nil || input.Morph != nil || input.Link != nil || input.RelatedValue != nil
		shown = append(shown, shownColumn{
			label: input.Label, labelKey: input.LabelKey, hiddenOn: input.HiddenOn,
			isConditional: input.VisibleFor != nil || input.Conditions.VisibleWhen != nil || input.Conditions.HiddenWhen != nil,
			isHTML:        input.Content != nil && input.Content.Format != richtext.FormatMarkdown,
			// An editor holds files too, beside its text.
			isText:         !isList && !isRelated && (input.Upload == nil || input.Content != nil) && !input.CurrentPassword && !recordsPassword(input),
			isTranslatable: input.Translatable,
			isHidden:       input.Hidden,
		})
	}

	return append(shown, columnsOfEntries(r.resolved.entries.form, column)...)
}

func columnsOfEntries(entries []bind.Entry, column string) []shownColumn {
	var shown []shownColumn
	for _, entry := range entries {
		if entry.Name != column || entry.Type == nil || len(entry.Relations) > 0 || entry.Aggregate != nil || entry.Trend != nil {
			continue
		}
		shown = append(shown, shownColumn{
			label: entry.Label, labelKey: entry.LabelKey, hiddenOn: entry.HiddenOn,
			isConditional: entry.VisibleFor != nil || entry.VisibleOn != nil || entry.Conditional,
			isHTML:        entry.HTML, isText: !entry.File, isTranslatable: entry.Translatable,
		})
	}

	return shown
}

func (r *resource) columnsShown(column string) []shownColumn {
	shown := r.columnsOfForm(column)
	if infolist := r.resolved.entries.infolist; infolist != nil {
		shown = append(shown, columnsOfEntries(infolist.Entries, column)...)
	}

	return shown
}

func (r *resource) discussionFieldProblems() []error {
	exposure := r.resolved.exposures[bind.InterfaceAI]
	var problems []error
	for _, field := range exposure.DiscussionFields {
		if problem := r.discussionFieldProblem(field.Column, exposure.KeptOut); problem != "" {
			problems = append(problems, fmt.Errorf("its AI access: its DiscussionFields names %s, %s", field.Column, problem))
		}
	}

	return problems
}

// Every reader of the discussion reads what the assistant says of a field, so each page with the discussion shows it to
// all of them.
func (r *resource) discussionFieldProblem(column string, kept *bind.KeptOut) string {
	if kept.Holds(column) {
		return "and so does its WithoutFields: keep one of the two"
	}
	if slices.ContainsFunc(r.columnsShown(column), func(shown shownColumn) bool { return !shown.isText }) {
		return "which takes no file, no password, no list of items and no related record"
	}
	if r.titleFunc == nil && r.resolved.titleColumn == column {
		return ""
	}
	type discussed struct {
		page  string
		shown []shownColumn
	}
	inForm := r.columnsOfForm(column)
	on := func(shown []shownColumn, operation schema.Operation) []shownColumn {
		return slices.DeleteFunc(slices.Clone(shown), func(shown shownColumn) bool {
			return shown.isHidden || slices.Contains(shown.hiddenOn, operation)
		})
	}
	var pages []discussed
	if !r.pages.withoutView {
		viewed := inForm
		if infolist := r.resolved.entries.infolist; infolist != nil {
			viewed = columnsOfEntries(infolist.Entries, column)
		}
		pages = append(pages, discussed{"the View page", on(viewed, schema.OperationView)})
	}
	if r.hasEditPage() && !r.simple {
		pages = append(pages, discussed{"the edit page", on(inForm, schema.OperationEdit)})
	}
	for _, at := range pages {
		if len(at.shown) == 0 {
			return "and " + at.page + " doesn't show it to those who read the discussion there"
		}
		if !slices.ContainsFunc(at.shown, func(shown shownColumn) bool { return !shown.isConditional }) {
			return "and a rule hides it from some of those who read the discussion: drop the rule, or the name"
		}
	}

	return ""
}

// discussionReads is the labels of the fields that the assistant reads in the discussions of the resource's records,
// or nil where nobody asks it there.
func (r *resource) discussionReads(ctx context.Context, p *panel) []string {
	fields := r.exposure(p, bind.InterfaceAI).DiscussionFields
	if fields == nil {
		return nil
	}
	labels := make([]string, len(fields))
	for i, field := range fields {
		labels[i] = i18n.AttributeLabel(field.Column).Message(ctx)
		if shown := r.columnsShown(field.Column); len(shown) > 0 {
			labels[i] = message(ctx, shown[0].label, shown[0].labelKey)
		}
	}

	return labels
}

func (r *resource) discussionValues(ctx context.Context, p *panel, record any) ([]discussion.Field, error) {
	fields := r.exposure(p, bind.InterfaceAI).DiscussionFields
	labels := r.discussionReads(ctx, p)
	columns := make([]string, len(fields))
	var translated []string
	for i, field := range fields {
		columns[i] = field.Column
		if slices.ContainsFunc(r.columnsShown(field.Column), func(shown shownColumn) bool { return shown.isTranslatable }) {
			translated = append(translated, field.Column)
		}
	}
	values, err := wire.NewWriter().Attributes(record, columns)
	if err != nil {
		return nil, err
	}
	if err := bind.TranslateRecord(ctx, record, values, translated); err != nil {
		return nil, err
	}
	read := make([]discussion.Field, len(fields))
	for i, field := range fields {
		value := values[field.Column]
		text := ""
		if slices.ContainsFunc(r.columnsShown(field.Column), func(shown shownColumn) bool { return shown.isHTML }) {
			if text, err = richText(ctx, value); err != nil {
				return nil, err
			}
		} else {
			text = fieldText(ctx, reflect.ValueOf(field.In(reflect.ValueOf(record))), value)
		}
		read[i] = discussion.Field{Label: labels[i], Value: optional.Of(strings.TrimSpace(text))}
	}

	return read, nil
}

func richText(ctx context.Context, value jsontext.Value) (string, error) {
	switch value.Kind() {
	case '"':
		return richtext.Text(unquoted(value)), nil
	case '{':
		var document map[string]any
		if err := json.Unmarshal(value, &document); err != nil {
			return "", err
		}
		content, err := richcontent.NewRenderer().Document(ctx, withoutImages(document))

		return richtext.Text(content), err
	}

	return "", nil
}

// The renderer asks the disk of each image for its address.
func withoutImages(node map[string]any) map[string]any {
	children, ok := node["content"].([]any)
	if !ok {
		return node
	}
	kept := []any{}
	for _, child := range children {
		if child, ok := child.(map[string]any); ok && child["type"] != "image" {
			kept = append(kept, withoutImages(child))
		}
	}
	node["content"] = kept

	return node
}

// fieldText words value, which held holds in Go, as the page does: an enum's value by its label.
func fieldText(ctx context.Context, held reflect.Value, value jsontext.Value) string {
	for held.Kind() == reflect.Pointer && !held.IsNil() {
		held = held.Elem()
	}
	switch value.Kind() {
	case 0, 'n':
		return ""
	case '[':
		var items []jsontext.Value
		if json.Unmarshal(value, &items) != nil {
			return ""
		}
		texts := make([]string, len(items))
		for i, item := range items {
			one := reflect.Value{}
			if held.Kind() == reflect.Slice && held.Len() == len(items) {
				one = held.Index(i)
			}
			texts[i] = fieldText(ctx, one, item)
		}

		return strings.Join(texts, ", ")
	}
	if label, ok := labelOf(ctx, held); ok {
		return label
	}
	if value.Kind() == '"' {
		return unquoted(value)
	}

	return string(value)
}

func labelOf(ctx context.Context, held reflect.Value) (string, bool) {
	if !held.IsValid() || !held.CanInterface() {
		return "", false
	}
	switch labeled := held.Interface().(type) {
	case interface{ Label() string }:
		return i18n.LabelOf(labeled.Label()).Message(ctx), true
	case interface{ Label() i18n.Label }:
		return labeled.Label().Message(ctx), true
	}

	return "", false
}

func unquoted(value jsontext.Value) string {
	var text string
	_ = json.Unmarshal(value, &text)

	return text
}
