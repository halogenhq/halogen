package table

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// Group is a way that the user groups a list's records, by a column's
// values, by the day of a column's instants, or by the record that a
// belongs-to relationship relates to each, which ?group=name opens and
// ?group=-name opens in descending order.
type Group struct {
	site          callsite.Site
	ptr           any
	relation      any
	relationship  func(probe *bind.Probe) (bind.Relation, error)
	relatedColumn string
	date          bool
	label         string
	labelKey      *i18n.Label
	// The column whose name labels a group that sets no label, which the
	// panel's attribute map may word, as the group binds it.
	attribute   string
	labels      []i18n.ValueLabel
	collapsible bool
	collapsed   bool
	descending  bool
}

// NewGroup returns a group of the records by the values of field's column,
// a pointer to a field of the probe, in the column's order, each group
// titled by its value, or by its label once Labels gives the values theirs.
func NewGroup[V any](field *V) *Group {
	return &Group{site: callsite.Here(), ptr: field}
}

// NewDateGroup returns a group of the records by the day of field's column,
// a time.Time or a date.Date, in the request's time zone: the comments
// received on one day follow each other.
func NewDateGroup[V any](field *V) *Group {
	return &Group{site: callsite.Here(), ptr: field, date: true}
}

// NewRelationshipGroup returns a group of the records by the record that
// relation, a belongs-to relationship's field of the probe, relates to each,
// in the order of column, the related model's column that titles each
// group, as table.NewRelationshipGroup(&p.Category, "name"). The group is
// named after the relationship and its column, category__name. The records
// without a related record form the last group, and two related records
// with one title are two groups.
func NewRelationshipGroup[R any](relation **R, column string) *Group {
	return &Group{
		site:          callsite.Here(),
		relation:      relation,
		relationship:  func(probe *bind.Probe) (bind.Relation, error) { return probe.Relation(relation) },
		relatedColumn: column,
	}
}

// Label sets the group's text in the list's grouping control, its column's
// name in sentence case without one, or a group by a related record's, its
// relationship's name.
func (g *Group) Label[T i18n.Words](label T) *Group {
	g.label, g.labelKey = messages.WordsOf(label)

	return g
}

// Labels titles each group by its value's label, as table.ValueLabel gives
// it, and orders the groups as the labels are, rather than by the value: the
// stages of the editors' plan in their workflow's order. The
// values without a label follow them.
func (g *Group) Labels(labels ...i18n.ValueLabel) *Group {
	g.labels = append(g.labels, labels...)

	return g
}

// EnumLabels titles each group by the label of its value and orders the
// groups as values are, such as the constants of an enum type, as Labels does.
func (g *Group) EnumLabels[E i18n.Labeled[T], T i18n.Words](values ...E) *Group {
	return g.Labels(bind.EnumLabels(values)...)
}

// Collapsible lets the user fold a group's records away under its title.
func (g *Group) Collapsible() *Group {
	g.collapsible = true

	return g
}

// Collapsed makes the groups collapsible and starts them folded, so that the
// list opens on their titles alone.
func (g *Group) Collapsed() *Group {
	g.collapsible, g.collapsed = true, true

	return g
}

// Descending orders the groups from the highest value down when the user
// opens the group, as the newest day first.
func (g *Group) Descending() *Group {
	g.descending = true

	return g
}

// Groups adds the groups that the user may group the list by, after the
// ones the table already has; a group of the same name replaces the one it
// has.
func (t *Table) Groups(groups ...*Group) *Table {
	for _, group := range groups {
		if at := slices.IndexFunc(t.groups, func(known *Group) bool { return known.same(group) }); at >= 0 {
			t.groups[at] = group
			continue
		}
		t.groups = append(t.groups, group)
	}

	return t
}

// DefaultGroup groups the list by group until the user chooses another
// grouping or none, and offers it first.
func (t *Table) DefaultGroup(group *Group) *Table {
	t.groups = slices.DeleteFunc(t.groups, func(known *Group) bool { return known.same(group) })
	t.groups = slices.Insert(t.groups, 0, group)
	t.defaultGroup = group

	return t
}

func (g *Group) same(other *Group) bool {
	if g.relation != nil {
		return g.relation == other.relation && g.relatedColumn == other.relatedColumn
	}

	return g.ptr == other.ptr
}

func (g *Group) bind(probe *bind.Probe, nullable []string) (schema.TableGroup, bind.Group, error) {
	var bound bind.Group
	var label string
	var held reflect.Type
	if g.relationship != nil {
		relation, err := g.relationship(probe)
		if err != nil {
			return schema.TableGroup{}, bind.Group{}, fmt.Errorf("the table's group: %w", err)
		}
		if relation.Kind != "belongs_to" {
			return schema.TableGroup{}, bind.Group{}, fmt.Errorf("the table's group by the %s relationship needs a belongs_to relationship, not a %s one", relation.Name, relation.Kind)
		}
		related, err := bind.ColumnOf(relation.Related, g.relatedColumn)
		if err != nil {
			return schema.TableGroup{}, bind.Group{}, fmt.Errorf("the table's group by the %s relationship: %w", relation.Name, err)
		}
		bound = bind.Group{
			Name:   relation.Name + "__" + g.relatedColumn,
			Column: relation.ForeignKey,
			Related: &bind.RelatedColumn{
				Relation: relation.Name, Table: bind.TableOf(relation.Related), Key: relation.OwnerKey,
				Owner: probe.Table(), ForeignKey: relation.ForeignKey, Column: g.relatedColumn, Text: isText(related.Type),
			},
		}
		label, g.attribute = bind.Field{Column: relation.Name}.Label(), relation.Name
	} else {
		field, err := probe.Resolve(g.ptr)
		if err != nil {
			return schema.TableGroup{}, bind.Group{}, fmt.Errorf("the table's group: %w", err)
		}
		held = field.Type
		if held.Kind() == reflect.Pointer {
			held = held.Elem()
		}
		if g.date && held != reflect.TypeFor[time.Time]() && held != reflect.TypeFor[date.Date]() {
			return schema.TableGroup{}, bind.Group{}, fmt.Errorf("the table's date group by %s groups a time.Time or a date.Date column, not a %s one", field.Column, field.Type)
		}
		bound = bind.Group{Name: field.Column, Column: field.Column, Date: g.date, Dates: g.date && held == reflect.TypeFor[date.Date](), Nullable: slices.Contains(nullable, field.Column)}
		label, g.attribute = field.Label(), field.Column
	}
	for _, valued := range g.labels {
		value := any(nil)
		if held != nil {
			decoded := reflect.New(held)
			if err := json.Unmarshal(valued.Value, decoded.Interface()); err != nil {
				return schema.TableGroup{}, bind.Group{}, fmt.Errorf("the table's group by %s labels %s, which isn't a value of its column: %w", bound.Name, valued.Value, err)
			}
			value = decoded.Elem().Interface()
		} else if err := json.Unmarshal(valued.Value, &value); err != nil {
			return schema.TableGroup{}, bind.Group{}, err
		}
		bound.Labels = append(bound.Labels, bind.GroupLabel{Value: value, JSON: valued.Value, Label: valued.Label})
	}
	shown := schema.TableGroup{Name: bound.Name, Label: label}
	if g.label != "" {
		shown.Label = g.label
	}
	for flag, set := range map[**bool]bool{&shown.Collapsible: g.collapsible, &shown.Collapsed: g.collapsed, &shown.Date: g.date, &shown.Descending: g.descending} {
		if set {
			*flag = new(true)
		}
	}

	return shown, bound, nil
}

func (t *Table) bindGroups(probe *bind.Probe, table *bind.Table, hidden []string) error {
	var problems []error
	for _, declared := range t.groups {
		group, bound, err := declared.bind(probe, table.Nullable)
		if err != nil {
			problems = append(problems, declared.site.At(err))
			continue
		}
		if slices.Contains(hidden, bound.Name) || slices.Contains(hidden, bound.Column) {
			continue
		}
		if slices.ContainsFunc(table.Groups, func(other bind.Group) bool { return other.Name == bound.Name }) {
			problems = append(problems, declared.site.At(fmt.Errorf("the table has two groups named %s: keep one", bound.Name)))
			continue
		}
		if t.pages == pagingCursor && len(bound.Labels) > 0 {
			problems = append(problems, declared.site.At(fmt.Errorf("the table pages by cursor, which can't order its %s group by labels: drop its Labels or CursorPaginate", bound.Name)))
		}
		table.Groups = append(table.Groups, bound)
		table.Schema.Groups = append(table.Schema.Groups, group)
		label := bind.MessageOf(declared.labelKey)
		if label == nil && declared.label == "" {
			label = i18n.AttributeLabel(declared.attribute).Message
		}
		adjust(table, bind.TableAdjustment{Part: bind.TableGroup, Index: len(table.Schema.Groups) - 1, Label: label})
		if declared == t.defaultGroup {
			table.Schema.DefaultGroup = &schema.DefaultSort{Column: bound.Name, Descending: declared.descending}
		}
	}

	return errors.Join(problems...)
}
