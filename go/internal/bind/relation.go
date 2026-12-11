package bind

import (
	"cmp"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/db"
)

// Relation is a model's relationship that a builder named by a pointer to
// its field of the probe, read from the field's model tag as Laravel for Go
// reads it.
type Relation struct {
	// Name is the relationship's name, which its builders and the wire use,
	// such as author for Author.
	Name string
	// Kind is the tag's kind, such as belongs_to or belongs_to_many.
	Kind string
	// Related is the related model's type.
	Related reflect.Type
	// ForeignKey is a belongs-to relationship's column of the probe's model,
	// which holds the related record's key: the tag's foreign_key, or the
	// relationship's name and _id.
	ForeignKey string
	// FieldName is the relationship's field of the model, such as Author.
	FieldName string
	// Index is the relationship's field's index path in the model.
	Index []int
}

// Relation returns the relationship that ptr, a pointer to a field of the
// probe tagged model:"…", names. It fails on a pointer outside the probe, to
// a field without a model tag, or to an aggregate such as model:"count".
func (p *Probe) Relation(ptr any) (Relation, error) {
	target := reflect.ValueOf(ptr)
	if target.Kind() != reflect.Pointer || target.IsNil() {
		return Relation{}, fmt.Errorf("%T isn't a pointer to a relationship's field of the %s that the function receives", ptr, p.Model())
	}
	model := p.value.Elem().Type()
	for _, field := range reflect.VisibleFields(model) {
		value, err := p.value.Elem().FieldByIndexErr(field.Index)
		if err != nil || !field.IsExported() || field.Anonymous {
			continue
		}
		if value.Type() != target.Type().Elem() || value.Addr().UnsafePointer() != target.UnsafePointer() {
			continue
		}
		tag, ok := field.Tag.Lookup("model")
		kind, options, _ := strings.Cut(tag, ",")
		if !ok || kind == "count" || strings.Contains(kind, "=") {
			return Relation{}, fmt.Errorf("%s.%s isn't a relationship: tag it model:\"belongs_to\" or another relationship's kind", p.Model(), field.Name)
		}
		relation := Relation{Name: db.ColumnName(field.Name), Kind: kind, Related: field.Type, FieldName: field.Name, Index: field.Index}
		for relation.Related.Kind() == reflect.Pointer || relation.Related.Kind() == reflect.Slice {
			relation.Related = relation.Related.Elem()
		}
		if kind == "belongs_to" {
			var foreignKey string
			for option := range strings.SplitSeq(options, ",") {
				if key, value, _ := strings.Cut(option, "="); key == "foreign_key" {
					foreignKey = value
				}
			}
			relation.ForeignKey = cmp.Or(foreignKey, relation.Name+"_id")
		}
		if name := jsonName(model, field.Index); name != relation.Name {
			return Relation{}, fmt.Errorf("%s's %s relationship is %q in JSON: tag it json:\"%s,omitzero\", the name its fields use", p.Model(), relation.Name, name, relation.Name)
		}

		return relation, nil
	}

	return Relation{}, fmt.Errorf("a %s isn't a relationship of %s: pass a pointer to one of its relationships' fields, such as &p.Author", target.Type().Elem(), p.Model())
}

// Count returns the attribute that holds the number of records that
// relation, a relationship of the probe's model, relates to each record: its
// name and _count, such as comments_count, which Laravel for Go's WithCount
// loads into the model's field tagged model:"count" and named for the
// relationship and Count. It fails when the model has no such field, naming
// the field to add.
func (p *Probe) Count(relation Relation) (Field, error) {
	model := p.value.Elem().Type()
	name := relation.Name + "_count"
	for _, field := range reflect.VisibleFields(model) {
		tag, ok := field.Tag.Lookup("model")
		if !ok || tag != "count" || db.ColumnName(field.Name) != name {
			continue
		}
		if json := jsonName(model, field.Index); json != name {
			return Field{}, fmt.Errorf("%s.%s is %q in JSON: tag it json:\"%s,omitzero\", the name its column uses", p.Model(), field.Name, json, name)
		}

		return Field{Column: name, Index: field.Index, Type: field.Type}, nil
	}

	return Field{}, fmt.Errorf("%s has no field for the count of its %s: add %sCount *int64 `json:\"%s,omitzero\" model:\"count\"`", p.Model(), relation.Name, relation.FieldName, name)
}
