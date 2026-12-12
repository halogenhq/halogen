package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"strings"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// Group is a way that a list groups its records: by a column's values, by
// the day of a column's instants, or by the record that a belongs-to
// relationship relates to each.
type Group struct {
	// Name is the group's name in ?group=: its column's, or for a group by
	// a related record the relationship's and its column's, as
	// category__name.
	Name string
	// Column is the model's column whose values key the groups: the
	// group's column, or a relationship's foreign key.
	Column string
	// Date keys the groups by the day of the column's values, in the
	// request's time zone.
	Date bool
	// Labels title the groups by their values, in the order the groups
	// follow.
	Labels []GroupLabel
	// Related, for a group by a related record, is the related record's
	// column that titles each group and orders them.
	Related *RelatedColumn
	// Nullable is whether the column may hold NULL.
	Nullable bool
}

// GroupLabel is the title of the group of one value.
type GroupLabel struct {
	// Value is the value as the column holds it, which orders the groups.
	Value any
	// JSON is the value as the records hold it on the wire.
	JSON jsontext.Value
	// Label is the group's title.
	Label string
}

// OpenGroup returns the group that query opens, and false for none.
func (t *Table) OpenGroup(query schema.TableQuery) (Group, bool) {
	if query.Group == nil {
		return Group{}, false
	}
	at := slices.IndexFunc(t.Groups, func(group Group) bool { return group.Name == query.Group.Name })
	if at < 0 {
		return Group{}, false
	}

	return t.Groups[at], true
}

// orderByGroup orders b's records so that each group's records follow each
// other, its groups in the order of their labels, then of the column's or
// the related record's values, and those of one related record together.
func orderByGroup[M any](ctx context.Context, b *model.Builder[M], table *Table, group Group, descending bool) *model.Builder[M] {
	owner := TableOf(table.Model)
	if len(group.Labels) > 0 {
		values := make([]any, len(group.Labels))
		for i, label := range group.Labels {
			values[i] = label.Value
		}
		if descending {
			slices.Reverse(values)
		}
		b = b.InOrderOf(owner+"."+group.Column, values...)
	}
	if group.Related != nil {
		b = orderByRelated(ctx, b, *group.Related, table.relatedOrdering(group.Name, *group.Related), descending)
		if descending {
			return b.OrderByDesc(owner + "." + group.Column)
		}
		return b.OrderBy(owner + "." + group.Column)
	}

	return order(ctx, b, owner+"."+group.Column, table.ordering(group.Column, group.Column), descending)
}

// RecordGroups returns the groups of a page's records, as the browser
// receives them, in order: each run of records with one key.
func (g Group) RecordGroups(ctx context.Context, records []schema.ResourceRecord) []schema.RecordGroup {
	groups := []schema.RecordGroup{}
	for i, record := range records {
		value := record[g.Column]
		key := g.key(ctx, value)
		if last := len(groups) - 1; last >= 0 && equalKeys(groups[last].Key, key) {
			groups[last].Count++
			continue
		}
		group := schema.RecordGroup{Key: key, Start: int64(i), Count: 1}
		if key != nil {
			group.Title = g.title(record, value, *key)
		}
		groups = append(groups, group)
	}

	return groups
}

// key returns the text that tells value's group apart: the value, or the
// day it falls on in the request's time zone, or nil for no value.
func (g Group) key(ctx context.Context, value jsontext.Value) *string {
	text, ok := jsonText(value)
	if !ok {
		return nil
	}
	if !g.Date {
		return &text
	}
	if at, err := time.Parse(time.RFC3339Nano, text); err == nil {
		day := at.In(i18n.Timezone(ctx)).Format(time.DateOnly)
		return &day
	}
	if day, _, ok := strings.Cut(text, "T"); ok {
		if _, err := time.Parse(time.DateOnly, day); err == nil {
			return &day
		}
	}

	return &text
}

// title returns the title of the group of record, whose value is value and
// key key: its label, the related record's column for a group by a related
// record, or else the key.
func (g Group) title(record schema.ResourceRecord, value jsontext.Value, key string) *string {
	for _, label := range g.Labels {
		if sameJSON(label.JSON, value) {
			return &label.Label
		}
	}
	if g.Related == nil {
		return &key
	}
	var related map[string]jsontext.Value
	if json.Unmarshal(record[g.Related.Relation], &related) != nil {
		return nil
	}
	if text, ok := jsonText(related[g.Related.Column]); ok {
		return &text
	}

	return nil
}

// jsonText returns value as text, a string's own, and false for null or no
// value.
func jsonText(value jsontext.Value) (string, bool) {
	if len(value) == 0 || string(value) == "null" {
		return "", false
	}
	var text string
	if json.Unmarshal(value, &text) == nil {
		return text, true
	}

	return string(value), true
}

// equalKeys reports whether two groups' keys are one.
func equalKeys(a, b *string) bool {
	return (a == nil) == (b == nil) && (a == nil || *a == *b)
}
