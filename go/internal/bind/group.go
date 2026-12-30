package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/wire"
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
	// Dates is whether a group by the day holds a column of dates, which
	// no time zone shifts, rather than of instants.
	Dates bool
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
	// Label is the group's title, which reads in the request's locale.
	Label i18n.Label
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

// RecordGroups returns the groups of a page's records, as the browser
// receives them, in order: each run of records with one key.
func (g Group) RecordGroups(ctx context.Context, writer *wire.Writer, records []any) ([]schema.RecordGroup, error) {
	groups := []schema.RecordGroup{}
	for i, record := range records {
		value, err := writer.Attribute(record, g.Column)
		if err != nil {
			return nil, err
		}
		key := g.key(ctx, value)
		if g.Related != nil {
			relates, err := g.Related.relates(record)
			if err != nil {
				return nil, err
			}
			if !relates {
				key = nil
			}
		}
		if last := len(groups) - 1; last >= 0 && equalKeys(groups[last].Key, key) {
			groups[last].Count++
			continue
		}
		group := schema.RecordGroup{Key: key, Start: int64(i), Count: 1}
		if key != nil {
			if group.Title, err = g.title(ctx, writer, record, value, *key); err != nil {
				return nil, err
			}
		}
		groups = append(groups, group)
	}

	return groups, nil
}

// Blank keeps q's records to those of the group without a key.
func (g Group) Blank(ctx context.Context, q rows.Rows) rows.Rows {
	if g.Related != nil {
		return q.WhereNotExists(g.Related.related(db.From(ctx).Dialect()))
	}

	return q.WhereNull(g.Column)
}

// Whether the relationship loaded a record into record that the list shows.
func (c RelatedColumn) relates(record any) (bool, error) {
	related, err := c.of(record)

	return err == nil && !related.IsZero(), err
}

func (c RelatedColumn) of(record any) (reflect.Value, error) {
	held := reflect.ValueOf(record).Elem()
	relation, err := RelationNamed(held.Type(), c.Relation)
	if err != nil {
		return reflect.Value{}, err
	}

	return held.FieldByIndex(relation.Index), nil
}

// An instant groups by the day it falls on in the request's time zone.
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

// Day returns the first and the last value of the column that the group
// of the day key holds, a group by the day's key: the first and the last
// moment of the day in the request's time zone, or the date itself for a
// column of dates. It returns false for a key that names no day.
func (g Group) Day(ctx context.Context, key string) (first, last any, ok bool) {
	day, err := date.Parse(key)
	if !g.Date || err != nil {
		return nil, nil, false
	}
	if g.Dates {
		return day, day, true
	}
	zone := i18n.Timezone(ctx)

	return day.In(zone).UTC(), day.AddDays(1).In(zone).Add(-time.Microsecond).UTC(), true
}

func (g Group) title(ctx context.Context, writer *wire.Writer, record any, value jsontext.Value, key string) (*string, error) {
	for _, label := range g.Labels {
		if SameJSON(label.JSON, value) {
			return new(label.Label.Message(ctx)), nil
		}
	}
	if g.Related == nil {
		return &key, nil
	}
	if translations, ok := TranslationsOf(ctx); ok && g.Related.Translated {
		related, err := g.Related.of(record)
		if err != nil {
			return nil, err
		}
		if title := translatedTitle(ctx, translations, related.Interface(), g.Related.Column); title != "" {
			return &title, nil
		}
		return nil, nil
	}
	related, err := writer.Related(record, g.Related.Relation, g.Related.Column)
	if err != nil {
		return nil, err
	}
	if text, ok := jsonText(related); ok {
		return &text, nil
	}

	return nil, nil
}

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

func equalKeys(a, b *string) bool {
	return (a == nil) == (b == nil) && (a == nil || *a == *b)
}
