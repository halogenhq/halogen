package form

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// RelatedValue is a field's value that rows outside the record's own hold,
// such as a media collection's files or a type of tags, which a plugin keeps
// in tables of its own, over records of the model M, whose field of type V no
// column holds. [NewRelatedCustomField] takes it.
//
// The field is the form's: its rules, its visibility, EditableFor, HiddenOn
// and its conditions decide what reaches Save, as they do a column's. A save
// writes it after the record's row, inside the save's transaction, on create
// and edit, in a relation manager's modals and through the HTTP API and the
// MCP server, and its error rolls the whole save back, a web.InputError as
// the field's errors.
type RelatedValue[M, V any] interface {
	// Load returns the value of each of records, in their order.
	Load(ctx context.Context, records []*M) ([]V, error)
	// Save writes value beside record, and returns its change for the
	// activity log when it changed, with what a reader recognizes, such as
	// the tags' names rather than their keys.
	Save(ctx context.Context, record *M, value V, save *Save) (*Change, error)
}

// RelatedSearcher is a [RelatedValue] that offers options, which Search
// finds as the user types and Labels names, through the field's options
// route, behind the field's visibility and the user's ability to write it.
type RelatedSearcher interface {
	// Search returns the options whose labels match search, a page at a
	// time, with % and _ taken as letters.
	Search(ctx context.Context, search string) ([]schema.SelectOption, error)
	// Labels returns the options of keys, which the form holds outside the
	// page of options that it searched.
	Labels(ctx context.Context, keys []string) ([]schema.SelectOption, error)
}

// A RelatedValue may also have a Problems() []string method, which says what
// it can't work with, such as a model whose key isn't an integer, and which
// the panel's Register returns with the resource and the field.

// Save is what a [RelatedValue] writes its value for. The context carries the
// user who saves.
type Save struct {
	// Field is the field's name, which an error of one of the value's
	// items starts with, as in tags.2.
	Field string
	// Created is whether the save created the record.
	Created bool
}

// Change is a [RelatedValue]'s change, which the activity log shows: what the
// value held before the save and after it, in what a reader recognizes.
type Change struct {
	Old, New any
}

// NewRelatedCustomField returns a field that the component registered as
// component draws, over field, a pointer to a field of the probe that no
// column holds, tagged db:"-", whose value value loads and saves in rows of
// its own: the field of a plugin's media collection or type of tags.
//
//	form.NewRelatedCustomField[models.Meetup](&m.Topics, "SpatieTagsInput", topics)
func NewRelatedCustomField[M, V any](field *V, component string, value RelatedValue[M, V]) *CustomField {
	c := NewCustomField(field, component)
	c.column = func(probe *bind.Probe) (bind.Field, error) { return probe.ResolveRelated(field) }
	c.related = relatedOf[M, V]{value}
	if searcher, ok := value.(RelatedSearcher); ok {
		c.search = searcher
	}
	if checked, ok := value.(interface{ Problems() []string }); ok {
		c.relatedProblems = checked.Problems
	}

	return c
}

// relatedOf erases a RelatedValue over the model M for the engine.
type relatedOf[M, V any] struct {
	value RelatedValue[M, V]
}

func (r relatedOf[M, V]) Load(ctx context.Context, records []any) ([]any, error) {
	typed := make([]*M, len(records))
	for i, record := range records {
		model, ok := record.(*M)
		if !ok {
			return nil, fmt.Errorf("halogen: a related value over %T loads a %T", new(M), record)
		}
		typed[i] = model
	}
	values, err := r.value.Load(ctx, typed)
	if err != nil {
		return nil, err
	}
	if len(values) != len(records) {
		return nil, fmt.Errorf("halogen: a related value loaded %d values for %d records", len(values), len(records))
	}
	loaded := make([]any, len(values))
	for i, value := range values {
		loaded[i] = value
	}

	return loaded, nil
}

func (r relatedOf[M, V]) Save(ctx context.Context, record, value any, field string, created bool) (*bind.RelatedChange, error) {
	model, ok := record.(*M)
	if !ok {
		return nil, fmt.Errorf("halogen: a related value over %T saves a %T", new(M), record)
	}
	sent, ok := value.(V)
	if !ok {
		return nil, fmt.Errorf("halogen: a related value of %T takes a %T", *new(V), value)
	}
	change, err := r.value.Save(ctx, model, sent, &Save{Field: field, Created: created})
	if err != nil || change == nil {
		return nil, err
	}

	return &bind.RelatedChange{Old: change.Old, New: change.New}, nil
}
