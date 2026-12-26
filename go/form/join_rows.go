package form

import (
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The links of a belongs-to-many relationship that a repeater's items edit, each a related record's key and its join
// row.
type joinRows struct {
	relation func(probe *bind.Probe) (bind.Relation, error)
	related  rows.Model
	exists   validation.Rule
	// The related model's key field and its column, under which an item holds its record's key.
	key      reflect.StructField
	column   string
	title    string
	label    string
	labelKey *i18n.Label
}

// NewBelongsToManyRepeater returns a repeater of the links of relation, a
// pointer to the probe's field of a belongs_to_many relationship whose join
// table has columns of its own: each item chooses a related record, shown by
// its column that title returns, in a select that heads it, beside the fields of the join
// row that Schema lays out over a probe of the join row's struct. An item
// holds its record's key under the related model's key column:
//
//	form.NewBelongsToManyRepeater(&u.Categories, func(c *models.Category) *string { return &c.Name }).Schema(func(b *models.Beat) []form.Component {
//		return []form.Component{form.NewToggle(&b.LeadEditor), form.NewDatePicker(&b.Since)}
//	})
//
// The edit page starts with the records that the record links, in the order
// of their keys, each with its join row. A save links the record to exactly
// the chosen records, inside its transaction, writing each item's fields into
// its join row. A record appears once among the items, and each must be one
// that the select offers, from the related model's resource in the panel.
func NewBelongsToManyRepeater[R, V any](relation *[]R, title func(record *R) *V) *Repeater {
	titleColumn, problem := bind.ColumnBy(title)
	r := &Repeater{list: list{listCounts: listCounts{processing: maxItemsForProcessing}, withoutReordering: true}}
	r.field = newField(r, relation)
	links := &joinRows{
		relation: func(probe *bind.Probe) (bind.Relation, error) {
			found, err := probe.Relation(relation)
			if err == nil && found.Kind != "belongs_to_many" {
				err = fmt.Errorf("the %s relationship is a %s: a repeater of join rows takes a belongs_to_many", found.Name, found.Kind)
			}
			return found, err
		},
		related: rows.ModelOf[R](),
		exists:  model.Exists[R](),
		title:   titleColumn,
	}
	key, err := model.KeyField(reflect.TypeFor[R]())
	if err := errors.Join(problem, err); err != nil {
		r.problems = append(r.problems, err)
	}
	links.key = key
	for _, field := range db.Fields(reflect.TypeFor[R]()) {
		if slices.Equal(field.Index, key.Index) {
			links.column = field.Column
		}
	}
	r.joinRows = links
	r.column = func(probe *bind.Probe) (bind.Field, error) {
		found, err := links.relation(probe)
		list := reflect.TypeFor[[]any]()
		if r.items != nil {
			list = reflect.SliceOf(r.items.item)
		}
		return bind.Field{Column: found.Name, Index: found.Index, Type: list}, err
	}

	return r
}

// RelatedLabel labels the select that chooses each item's related record of a
// [NewBelongsToManyRepeater]. The related model's name labels it unless set.
func (r *Repeater) RelatedLabel[T i18n.Words](label T) *Repeater {
	if r.joinRows == nil {
		r.problems = append(r.problems, fmt.Errorf("its RelatedLabel labels the select of a repeater of join rows: drop it, or use NewBelongsToManyRepeater"))
		return r
	}
	r.joinRows.label, r.joinRows.labelKey = messages.WordsOf(label)

	return r
}

// An item is the related record's key beside the join row's columns, which the item's fields point into.
func (j *joinRows) items(row reflect.Type, build func(row any) []Component) itemForm {
	item := reflect.StructOf([]reflect.StructField{
		{Name: "Key", Type: j.key.Type, Tag: reflect.StructTag(`json:"` + j.column + `" db:"` + j.column + `"`)},
		{Name: row.Name(), Type: row, Anonymous: true},
	})

	return itemForm{
		item: item,
		components: func(probe *bind.Probe) []Component {
			value := reflect.ValueOf(probe.Value()).Elem()
			return append([]Component{j.select_(value.Field(0).Addr().Interface())}, build(value.Field(1).Addr().Interface())...)
		},
		columns: grid.Columns(1),
	}
}

// Required, since a join row links one record, and distinct, since the join table links a record once.
func (j *joinRows) select_(key any) *Select {
	s := &Select{processing: maxItemsForProcessing, titleColumn: j.title}
	s.field = newField(s, key)
	s.relationship = func(probe *bind.Probe, _ bind.Field) (selectSource, error) {
		choices, err := s.choices(probe, j.related, j.title)
		if err != nil {
			return selectSource{}, err
		}
		records, err := bind.NewRecords(choices)
		if err != nil {
			return selectSource{}, err
		}

		return selectSource{
			relationship: &schema.Relationship{TitleAttribute: j.title},
			related:      j.related.Type(),
			exists:       j.exists,
			options:      records.Options,
			page:         records.Page,
			labels:       records.Labels,
			holds:        records.Holds,
			records:      &records,
		}, nil
	}
	switch {
	case j.labelKey != nil:
		s.Label(*j.labelKey)
	case j.label != "":
		s.Label(j.label)
	default:
		s.Label(names.Headline(j.related.Type().Name()))
	}

	return s.Required().Distinct()
}
